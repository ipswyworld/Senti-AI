//! # Formula: Reducing-Balance Loan Equated Monthly Installment (EMI)
//!
//! ## Mathematical Specification
//! For principal $P$, monthly interest rate $r$ (annual rate / 12 / 100), and term in months $n$:
//! $$M = P \cdot \frac{r(1+r)^n}{(1+r)^n - 1}$$
//! For zero interest ($r = 0$):
//! $$M = \frac{P}{n}$$
//!
//! ## Source / Regulatory Basis
//! Standard financial mathematics convention.
//!
//! ## Category
//! fee/formulas/lending/
//!
//! ## Jurisdiction
//! Jurisdiction-independent
//!
//! ## Precision & Rounding
//! Computed in f64. Output rounded to 2 decimal places using standard half-up rounding.
//!
//! ## Currency Handling
//! Currency-agnostic. Caller is responsible for matching currencies.
//!
//! ## Edge Cases
//! - Principal <= 0, Term == 0, Rate < 0: Rejected by validation.
//! - Rate == 0: Simple division by term.
//!
//! ## Why This Implementation Is Correct
//! Correctly solves standard reducing balance amortizing payment formula, handling the zero interest rate edge case.

use serde::{Serialize, Deserialize};
use senti_fee_engine::{Formula, FormulaMetadata, ValidationError, ComputeError, Explanation, Jurisdiction};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct EmiInput {
    pub principal: f64,
    pub annual_rate_pct: f64,
    pub term_months: u32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct EmiOutput {
    pub monthly_payment: f64,
    pub total_interest: f64,
    pub total_repayment: f64,
}

pub struct EmiFormula;

impl Formula for EmiFormula {
    type Input = EmiInput;
    type Output = EmiOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "loan_emi",
            category: "lending",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["KES", "percent", "months"],
            output_unit: "KES",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.principal, "principal")?;
        senti_fee_validators::require_non_negative(input.annual_rate_pct, "annual_rate_pct")?;
        if input.term_months == 0 {
            return Err(ValidationError::new("term_months must be greater than zero")
                .with_field("term_months", "Must be > 0"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let p = input.principal;
        let n = input.term_months as f64;

        let (monthly_payment, total_repayment, total_interest) = if input.annual_rate_pct == 0.0 {
            (p / n, p, 0.0)
        } else {
            let r = input.annual_rate_pct / 12.0 / 100.0;
            let factor = (1.0 + r).powf(n);
            if factor == 1.0 {
                return Err(ComputeError::DivisionByZero("Interest rate calculation underflow".to_string()));
            }
            let m = p * r * factor / (factor - 1.0);
            let total_rep = m * n;
            let total_int = total_rep - p;
            (m, total_rep, total_int)
        };

        Ok(EmiOutput {
            monthly_payment: (monthly_payment * 100.0).round() / 100.0,
            total_interest: (total_interest * 100.0).round() / 100.0,
            total_repayment: (total_repayment * 100.0).round() / 100.0,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Loan Monthly Installment (EMI) reducing-balance calculation.",
            "M = P * r * (1+r)^n / ((1+r)^n - 1)",
            "Standard financial accounting textbooks"
        )
        .with_step(
            "Calculate Monthly Interest Rate",
            "r = annual_rate / 12 / 100",
            format!("annual_rate = {}", input.annual_rate_pct),
            format!("{:.6}", input.annual_rate_pct / 12.0 / 100.0)
        )
        .with_step(
            "Compute Monthly Payment",
            "M = P * r * (1+r)^n / ((1+r)^n - 1)",
            format!("P = {}, n = {}", input.principal, input.term_months),
            format!("{:.2}", output.monthly_payment)
        )
    }
}

#[cfg(test)]
mod tests {
    // Test code - .unwrap() on a known-good fixture is standard and acceptable here.
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn test_emi_calculation() {
        let formula = EmiFormula;
        let input = EmiInput {
            principal: 500000.0,
            annual_rate_pct: 13.5,
            term_months: 36,
        };
        let out = formula.compute(&input).unwrap();
        assert_eq!(out.monthly_payment, 16967.64);
        assert_eq!(out.total_repayment, 610835.17);
        assert_eq!(out.total_interest, 110835.17);
    }
}
