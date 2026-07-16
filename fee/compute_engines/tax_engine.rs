//! # Tax Engine Orchestrator
//!
//! Orchestrates progressive PAYE income tax, standard VAT, and Turnover Tax (TOT)
//! calculations across different jurisdictions using dynamic rule packs.

use serde::{Serialize, Deserialize};
use chrono::NaiveDate;
use senti_fee_engine::Jurisdiction;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TaxEngineInput {
    pub jurisdiction: Jurisdiction,
    pub gross_salary: Option<f64>,
    pub sales_revenue: Option<f64>,
    pub vat_exclusive_amount: Option<f64>,
    pub effective_date: Option<NaiveDate>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TaxEngineOutput {
    pub paye_tax: Option<f64>,
    pub tot_tax: Option<f64>,
    pub vat_amount: Option<f64>,
    pub currency: String,
}

pub fn compute_taxes(input: &TaxEngineInput) -> Result<TaxEngineOutput, String> {
    // Safe: 2025-01-01 is a hardcoded, always-valid calendar date.
    let date = input.effective_date.unwrap_or_else(|| {
        NaiveDate::from_ymd_opt(2025, 1, 1).expect("2025-01-01 is a valid calendar date")
    });
    
    // In this engine, we load the rules to verify they exist
    let _rules = senti_fee_jurisdiction::get_rules(input.jurisdiction, date)?;
    let currency = senti_fee_jurisdiction::get_currency(input.jurisdiction, date);
    
    let mut output = TaxEngineOutput {
        paye_tax: None,
        tot_tax: None,
        vat_amount: None,
        currency,
    };

    // Calculate progressive PAYE
    if let Some(gross) = input.gross_salary {
        let formula = ArcFormula::new(crate::formulas::taxation::paye::PayeFormula);
        let input_val = serde_json::json!({
            "gross_salary": gross,
            "effective_date": date
        });
        let res = formula.compute_json(&input_val)
            .map_err(|e| format!("PAYE calculation failed: {:?}", e))?;
        output.paye_tax = Some(res["paye"].as_f64().unwrap_or(0.0));
    }

    // Calculate TOT
    if let Some(rev) = input.sales_revenue {
        let formula = ArcFormula::new(crate::formulas::taxation::tot::TotFormula);
        let input_val = serde_json::json!({
            "revenue": rev,
            "effective_date": date
        });
        let res = formula.compute_json(&input_val)
            .map_err(|e| format!("TOT calculation failed: {:?}", e))?;
        output.tot_tax = Some(res["tot"].as_f64().unwrap_or(0.0));
    }

    // Calculate VAT
    if let Some(exclusive) = input.vat_exclusive_amount {
        let formula = ArcFormula::new(crate::formulas::taxation::vat::VatFormula);
        let input_val = serde_json::json!({
            "amount": exclusive,
            "effective_date": date
        });
        let res = formula.compute_json(&input_val)
            .map_err(|e| format!("VAT calculation failed: {:?}", e))?;
        output.vat_amount = Some(res["vat"].as_f64().unwrap_or(0.0));
    }

    Ok(output)
}

struct ArcFormula<F>(F);
impl<F> ArcFormula<F>
where
    F: senti_fee_engine::Formula,
    F::Input: serde::de::DeserializeOwned,
    F::Output: serde::Serialize,
{
    fn new(f: F) -> Self { ArcFormula(f) }
    fn compute_json(&self, val: &serde_json::Value) -> Result<serde_json::Value, String> {
        let input: F::Input = serde_json::from_value(val.clone())
            .map_err(|e| e.to_string())?;
        self.0.validate(&input)
            .map_err(|e| format!("Validation error: {:?}", e))?;
        let output = self.0.compute(&input)
            .map_err(|e| format!("Compute error: {:?}", e))?;
        serde_json::to_value(output)
            .map_err(|e| e.to_string())
    }
}
