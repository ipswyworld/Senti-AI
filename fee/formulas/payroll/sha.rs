//! # Formula: Social Health Authority (SHA / SHIF)
//!
//! ## Mathematical Specification
//! For monthly gross salary $I$:
//! $$S = \max(I \times 2.75\%, 300)$$
//!
//! ## Source / Regulatory Basis
//! Kenya Social Health Insurance Act 2023. 2.75% of gross with a statutory minimum of KES 300 per month
//! (the minimum is `sha_minimum` in the Kenya rule version in force, fee/jurisdictions/kenya/rules_*.json; confirm it against the current
//! notice before production).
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
//! Replicates the Social Health Insurance Fund (SHIF) deduction: 2.75% of gross monthly salary, never less than
//! the KES 300 statutory minimum. Before this floor a KES 1,000 salary was deducted KES 27.50.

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
        // No date given: the rules in force today (this used to default to 2025-01-01).
        let date = input.effective_date.unwrap_or_else(senti_fee_jurisdiction::today);
        let rules = senti_fee_jurisdiction::get_rules(Jurisdiction::Kenya, date)
            .map_err(|e| ComputeError::Internal(e))?;
        // Before 1 Oct 2024 NHIF's banded table applied; it is not modelled, so refuse rather than answer 0.
        if rules.sha_rate <= 0.0 {
            return Err(ComputeError::Internal(format!(
                "NO_RULE: SHIF did not apply on {date} (NHIF's banded contributions applied until 2024-09-30 and are not modelled)"
            )));
        }

        let sha = ((input.gross_salary * rules.sha_rate).max(rules.sha_minimum) * 100.0).round() / 100.0;

        Ok(ShaOutput {
            gross_salary: input.gross_salary,
            sha,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "SHIF contribution (paid to the Social Health Authority): 2.75% of gross, with a KES 300 monthly minimum.",
            "SHA = max(Gross * 2.75%, 300)",
            "Social Health Insurance Act 2023"
        )
        .with_step(
            "SHA deduction",
            "max(Gross * 2.75%, 300)",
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

    #[test]
    fn test_sha_minimum_floor_applies_to_low_earners() {
        // 2.75% of 1,000 is 27.50, below the KES 300 statutory minimum.
        let formula = ShaFormula;
        let low = formula.compute(&ShaInput { gross_salary: 1000.0, effective_date: None }).unwrap();
        assert_eq!(low.sha, 300.0);
        // Crossover: 300 / 0.0275 = 10,909.09. Just below it the floor still applies, just above it the rate takes over.
        let below = formula.compute(&ShaInput { gross_salary: 10900.0, effective_date: None }).unwrap();
        assert_eq!(below.sha, 300.0);
        let above = formula.compute(&ShaInput { gross_salary: 11000.0, effective_date: None }).unwrap();
        assert_eq!(above.sha, 302.5);
    }
}
