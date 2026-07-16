//! # Payroll Engine Orchestrator
//!
//! Orchestrates gross-to-net salary calculations including statutory deductions
//! (PAYE, NSSF, SHA, Housing Levy) and custom allowances and deductions.

use serde::{Serialize, Deserialize};
use chrono::NaiveDate;
use senti_fee_engine::Formula;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PayrollInput {
    pub gross_salary: f64,
    pub allowances: f64,
    pub benefits: f64,
    pub other_deductions: f64,
    pub effective_date: Option<NaiveDate>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PayrollOutput {
    pub gross_pay: f64,
    pub paye: f64,
    pub nssf: f64,
    pub sha: f64,
    pub housing_levy: f64,
    pub total_deductions: f64,
    pub net_pay: f64,
}

pub fn calculate_net_pay(input: &PayrollInput) -> Result<PayrollOutput, String> {
    // Safe: 2025-01-01 is a hardcoded, always-valid calendar date.
    let date = input.effective_date.unwrap_or_else(|| {
        NaiveDate::from_ymd_opt(2025, 1, 1).expect("2025-01-01 is a valid calendar date")
    });
    
    // Total gross pay = gross base salary + allowances
    let gross_pay = input.gross_salary + input.allowances;

    // Call PAYE formula which handles KRA bands, NSSF, SHA, and Housing Levy
    let paye_formula = crate::formulas::taxation::paye::PayeFormula;
    let paye_input = crate::formulas::taxation::paye::PayeInput {
        gross_salary: gross_pay,
        effective_date: Some(date),
    };
    
    let paye_out = paye_formula.compute(&paye_input)
        .map_err(|e| format!("PAYE calculation failed: {:?}", e))?;

    let total_deductions = paye_out.total_deductions + input.other_deductions;
    let net_pay = ((gross_pay - total_deductions) * 100.0).round() / 100.0;

    Ok(PayrollOutput {
        gross_pay,
        paye: paye_out.paye,
        nssf: paye_out.nssf,
        sha: paye_out.sha,
        housing_levy: paye_out.housing_levy,
        total_deductions,
        net_pay: net_pay.max(0.0),
    })
}

#[cfg(test)]
mod tests {
    // Test code - .unwrap() on a known-good fixture is standard and acceptable here.
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn test_payroll_net_pay() {
        let input = PayrollInput {
            gross_salary: 50000.0,
            allowances: 5000.0, // 55k total gross
            benefits: 0.0,
            other_deductions: 1000.0,
            effective_date: None,
        };
        let out = calculate_net_pay(&input).unwrap();
        assert_eq!(out.gross_pay, 55000.0);
        assert!(out.paye > 0.0);
        assert!(out.nssf > 0.0);
        assert!(out.net_pay < 55000.0);
    }
}
