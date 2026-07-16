//! # Formula: Value Added Tax (VAT)
//!
//! ## Mathematical Specification
//! For standard taxable value of supply $A$:
//! $$V = A \times \text{VAT Rate}$$
//! $$\text{Total} = A + V$$
//!
//! ## Source / Regulatory Basis
//! Kenya Revenue Authority (KRA) Value Added Tax Act 2013. Standard rate is 16%.
//!
//! ## Category
//! fee/formulas/taxation/
//!
//! ## Jurisdiction
//! Kenya
//!
//! ## Precision & Rounding
//! Computed in f64. Output rounded to 2 decimal places using standard half-up rounding.
//!
//! ## Currency Handling
//! Currency-agnostic. Caller is responsible for matching currencies.
//!
//! ## Edge Cases
//! - Amount <= 0: Rejected by validation.
//!
//! ## Why This Implementation Is Correct
//! Replicates Value Added Tax standard rate calculation exactly using KRA statutory 16% VAT.

use serde::{Serialize, Deserialize};
use chrono::NaiveDate;
use senti_fee_engine::{Formula, FormulaMetadata, ValidationError, ComputeError, Explanation, Jurisdiction};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct VatInput {
    pub amount: f64,
    pub effective_date: Option<NaiveDate>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct VatOutput {
    pub amount: f64,
    pub vat: f64,
    pub total: f64,
}

pub struct VatFormula;

impl Formula for VatFormula {
    type Input = VatInput;
    type Output = VatOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "vat_kenya",
            category: "taxation",
            jurisdiction: Jurisdiction::Kenya,
            version: "2025",
            // Safe: 2025-01-01 is a hardcoded, always-valid calendar date.
            effective_date: Some(
                NaiveDate::from_ymd_opt(2025, 1, 1).expect("2025-01-01 is a valid calendar date"),
            ),
            deterministic: true,
            input_units: &["KES"],
            output_unit: "KES",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.amount, "amount")
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // Safe: 2025-01-01 is a hardcoded, always-valid calendar date.
        let date = input.effective_date.unwrap_or_else(|| {
            NaiveDate::from_ymd_opt(2025, 1, 1).expect("2025-01-01 is a valid calendar date")
        });
        let rules = senti_fee_jurisdiction::get_rules(Jurisdiction::Kenya, date)
            .map_err(|e| ComputeError::Internal(e))?;

        let vat = (input.amount * rules.vat_standard_rate * 100.0).round() / 100.0;
        let total = ((input.amount + vat) * 100.0).round() / 100.0;

        Ok(VatOutput {
            amount: input.amount,
            vat,
            total,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Value Added Tax calculated at KRA standard rate of 16% on goods/services value.",
            "VAT = Amount * 16%",
            "VAT Act 2013 Standard Rate"
        )
        .with_step(
            "VAT amount",
            "Amount * 16%",
            format!("amount = {}", input.amount),
            format!("{}", output.vat)
        )
        .with_step(
            "Gross total including VAT",
            "Amount + VAT",
            format!("amount = {}, vat = {}", input.amount, output.vat),
            format!("{}", output.total)
        )
    }
}

#[cfg(test)]
mod tests {
    // Test code - .unwrap() on a known-good fixture is standard and acceptable here.
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn test_vat_calculation() {
        let formula = VatFormula;
        let input = VatInput {
            amount: 50000.0,
            effective_date: None,
        };
        let out = formula.compute(&input).unwrap();
        assert_eq!(out.amount, 50000.0);
        assert_eq!(out.vat, 8000.0);
        assert_eq!(out.total, 58000.0);
    }
}
