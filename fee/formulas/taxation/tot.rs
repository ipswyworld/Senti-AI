//! # Formula: Turnover Tax (TOT)
//!
//! ## Mathematical Specification
//! For taxable monthly gross turnover $R$:
//! $$T = R \times \text{TOT Rate}$$
//!
//! ## Source / Regulatory Basis
//! Kenya Revenue Authority (KRA) Income Tax Act, Section 12C. Amended to 3% in Finance Act 2023.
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
//! - Turnover <= 0: Rejected by validation.
//!
//! ## Why This Implementation Is Correct
//! Replicates Turnover Tax flat-rate calculation exactly using the KRA statutory 3% tax rate.

use serde::{Serialize, Deserialize};
use chrono::NaiveDate;
use senti_fee_engine::{Formula, FormulaMetadata, ValidationError, ComputeError, Explanation, Jurisdiction};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TotInput {
    pub revenue: f64,
    pub effective_date: Option<NaiveDate>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TotOutput {
    pub revenue: f64,
    pub tot: f64,
}

pub struct TotFormula;

impl Formula for TotFormula {
    type Input = TotInput;
    type Output = TotOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "tot_kenya",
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
        senti_fee_validators::require_greater_than_zero(input.revenue, "revenue")
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // Safe: 2025-01-01 is a hardcoded, always-valid calendar date.
        let date = input.effective_date.unwrap_or_else(|| {
            NaiveDate::from_ymd_opt(2025, 1, 1).expect("2025-01-01 is a valid calendar date")
        });
        let rules = senti_fee_jurisdiction::get_rules(Jurisdiction::Kenya, date)
            .map_err(|e| ComputeError::Internal(e))?;

        let tot = (input.revenue * rules.tot_rate * 100.0).round() / 100.0;

        Ok(TotOutput {
            revenue: input.revenue,
            tot,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Turnover Tax computed as a flat rate on gross monthly sales/revenue.",
            "T = R * 3%",
            "KRA Finance Act 2023 Section 12C"
        )
        .with_step(
            "Turnover Tax",
            "Revenue * 3%",
            format!("revenue = {}", input.revenue),
            format!("{}", output.tot)
        )
    }
}

#[cfg(test)]
mod tests {
    // Test code - .unwrap() on a known-good fixture is standard and acceptable here.
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn test_tot_calculation() {
        let formula = TotFormula;
        let input = TotInput {
            revenue: 100000.0,
            effective_date: None,
        };
        let out = formula.compute(&input).unwrap();
        assert_eq!(out.revenue, 100000.0);
        assert_eq!(out.tot, 3000.0);
    }
}
