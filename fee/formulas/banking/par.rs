//! # Formula: Portfolio at Risk (PAR)
//!
//! ## Mathematical Specification
//! For outstanding balance of loans with overdue payments $B_{\text{overdue}}$ and total outstanding portfolio $P_{\text{total}}$:
//! $$\text{PAR} = \frac{B_{\text{overdue}}}{P_{\text{total}}} \times 100$$
//!
//! ## Source / Regulatory Basis
//! SASRA (Sacco Societies Regulatory Authority) Regulations 2020 (Kenya), standard microfinance reporting guidelines.
//!
//! ## Category
//! fee/formulas/banking/
//!
//! ## Jurisdiction
//! Kenya / Global
//!
//! ## Precision & Rounding
//! Computed in f64. Output rounded to 2 decimal places using standard half-up rounding.
//!
//! ## Currency Handling
//! Currency-agnostic. Caller is responsible for matching currencies.
//!
//! ## Edge Cases
//! - Overdue < 0, Total <= 0: Rejected by validation.
//! - Overdue > Total: Capped or error. Let's validate that overdue <= total.
//!
//! ## Why This Implementation Is Correct
//! Solves standard PAR calculation, matches SASRA limit (default 5.0%), and sets severity states.

use serde::{Serialize, Deserialize};
use chrono::NaiveDate;
use senti_fee_engine::{Formula, FormulaMetadata, ValidationError, ComputeError, Explanation, Jurisdiction};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ParInput {
    pub overdue_balance: f64,
    pub total_portfolio: f64,
    pub effective_date: Option<NaiveDate>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum ParSeverity {
    Healthy,
    Warning,
    Breach,
    Critical,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ParOutput {
    pub par_pct: f64,
    pub total_portfolio: f64,
    pub overdue_balance: f64,
    pub sasra_limit: f64,
    pub is_breach: bool,
    pub severity: ParSeverity,
    pub message: String,
}

pub struct ParFormula;

impl Formula for ParFormula {
    type Input = ParInput;
    type Output = ParOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "par_ratio",
            category: "banking",
            jurisdiction: Jurisdiction::Kenya,
            version: "2025",
            // Safe: 2025-01-01 is a hardcoded, always-valid calendar date.
            effective_date: Some(
                NaiveDate::from_ymd_opt(2025, 1, 1).expect("2025-01-01 is a valid calendar date"),
            ),
            deterministic: true,
            input_units: &["KES", "KES"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.overdue_balance, "overdue_balance")?;
        senti_fee_validators::require_greater_than_zero(input.total_portfolio, "total_portfolio")?;
        if input.overdue_balance > input.total_portfolio {
            return Err(ValidationError::new("overdue_balance cannot be greater than total_portfolio")
                .with_field("overdue_balance", "Cannot exceed total portfolio"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // Safe: 2025-01-01 is a hardcoded, always-valid calendar date.
        let date = input.effective_date.unwrap_or_else(|| {
            NaiveDate::from_ymd_opt(2025, 1, 1).expect("2025-01-01 is a valid calendar date")
        });
        let rules = senti_fee_jurisdiction::get_rules(Jurisdiction::Kenya, date)
            .map_err(|e| ComputeError::Internal(e))?;

        let total = input.total_portfolio;
        let overdue = input.overdue_balance;
        
        let par = (overdue / total * 10000.0).round() / 100.0;
        let sasra_limit_pct = rules.par_30_limit * 100.0;
        let is_breach = par > sasra_limit_pct;

        let severity = match par {
            p if p <= sasra_limit_pct * 0.7 => ParSeverity::Healthy,
            p if p <= sasra_limit_pct => ParSeverity::Warning,
            p if p <= sasra_limit_pct * 1.5 => ParSeverity::Breach,
            _ => ParSeverity::Critical,
        };

        let message = if is_breach {
            format!(
                "SASRA BREACH: PAR is {:.2}% — exceeds {:.0}% limit. Immediate remediation required.",
                par, sasra_limit_pct
            )
        } else {
            format!(
                "PAR is {:.2}% — within SASRA {:.0}% limit.",
                par, sasra_limit_pct
            )
        };

        Ok(ParOutput {
            par_pct: par,
            total_portfolio: total,
            overdue_balance: overdue,
            sasra_limit: sasra_limit_pct,
            is_breach,
            severity,
            message,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Portfolio at Risk ratio measures microfinance loan portfolio asset quality.",
            "PAR = (Overdue Balance / Total Outstanding Portfolio) * 100",
            "SASRA Regulations 2020"
        )
        .with_step(
            "PAR calculation",
            "(Overdue / Total) * 100",
            format!("overdue = {}, total = {}", input.overdue_balance, input.total_portfolio),
            format!("{:.2}%", output.par_pct)
        )
    }
}

#[cfg(test)]
mod tests {
    // Test code - .unwrap() on a known-good fixture is standard and acceptable here.
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn test_par_calculation() {
        let formula = ParFormula;
        let input = ParInput {
            overdue_balance: 10000.0,
            total_portfolio: 200000.0,
            effective_date: None,
        };
        let out = formula.compute(&input).unwrap();
        assert_eq!(out.par_pct, 5.0);
        assert!(!out.is_breach);
        assert!(matches!(out.severity, ParSeverity::Warning));
    }
}
