//! # Formula: Social Health Authority (SHA / SHIF)
//!
//! ## Mathematical Specification
//! For monthly gross salary $I$:
//! $$S = I \times 2.75\%$$
//!
//! ## Source / Regulatory Basis
//! Kenya Social Health Insurance Act 2023. Flat rate deduction of 2.75%.
//!
//! ## Category
//! fee/formulas/payroll/
//!
//! ## Jurisdiction
//! Kenya
//!
//! ## Precision & Rounding
//! Computed in f64. Output rounded to 2 decimal places using standard half-up rounding.
//!
//! ## Currency Handling
//! KES-centric.
//!
//! ## Edge Cases
//! - Gross <= 0: Rejected by validation.
//!
//! ## Why This Implementation Is Correct
//! Replicates Social Health Insurance Fund flat-rate deduction of 2.75% of gross monthly salary.

use serde::{Serialize, Deserialize};
use chrono::NaiveDate;
use senti_fee_engine::{Formula, FormulaMetadata, ValidationError, ComputeError, Explanation, Jurisdiction};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ShaInput {
    pub gross_salary: f64,
    pub effective_date: Option<NaiveDate>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ShaOutput {
    pub gross_salary: f64,
    pub sha: f64,
}

pub struct ShaFormula;

impl Formula for ShaFormula {
    type Input = ShaInput;
    type Output = ShaOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "sha_kenya",
            category: "payroll",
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
        senti_fee_validators::require_greater_than_zero(input.gross_salary, "gross_salary")
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // Safe: 2025-01-01 is a hardcoded, always-valid calendar date.
        let date = input.effective_date.unwrap_or_else(|| {
            NaiveDate::from_ymd_opt(2025, 1, 1).expect("2025-01-01 is a valid calendar date")
        });
        let rules = senti_fee_jurisdiction::get_rules(Jurisdiction::Kenya, date)
            .map_err(|e| ComputeError::Internal(e))?;

        let sha = (input.gross_salary * rules.sha_rate * 100.0).round() / 100.0;

        Ok(ShaOutput {
            gross_salary: input.gross_salary,
            sha,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Social Health Authority deduction computed as flat rate on gross salary.",
            "SHA = Gross * 2.75%",
            "Social Health Insurance Act 2023"
        )
        .with_step(
            "SHA deduction",
            "Gross * 2.75%",
            format!("gross = {}", input.gross_salary),
            format!("{}", output.sha)
        )
    }
}

#[cfg(test)]
mod tests {
    // Test code - .unwrap() on a known-good fixture is standard and acceptable here.
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn test_sha_calculation() {
        let formula = ShaFormula;
        let input = ShaInput {
            gross_salary: 50000.0,
            effective_date: None,
        };
        let out = formula.compute(&input).unwrap();
        assert_eq!(out.gross_salary, 50000.0);
        assert_eq!(out.sha, 1375.0);
    }
}
