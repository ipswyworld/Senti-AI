//! # Formula: National Social Security Fund (NSSF)
//!
//! ## Mathematical Specification
//! For taxable gross salary $I$ and NSSF Tier limits $T_j = [L_j, U_j]$ with employee rate $R_j$:
//! $$T_j^{\text{taxable}} = \max(0, \min(I, U_j) - L_j)$$
//! $$\text{NSSF} = \sum T_j^{\text{taxable}} \times R_j$$
//!
//! ## Source / Regulatory Basis
//! Kenya National Social Security Fund Act 2013 (implemented 2023/2024).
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
//! Matches Tier 1 and Tier 2 band deductions exactly using the 6% rate for employee contribution up to the upper earnings limit of the NSSF phase in force on the date (fee/jurisdictions/kenya/rules_*.json: Year 2 36,000; Year 3 72,000 from 1 Feb 2025; Year 4 108,000 from 1 Feb 2026; each pack lists what is unverified).

use serde::{Serialize, Deserialize};
use chrono::NaiveDate;
use senti_fee_engine::{Formula, FormulaMetadata, ValidationError, ComputeError, Explanation, Jurisdiction};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NssfInput {
    pub gross_salary: f64,
    pub effective_date: Option<NaiveDate>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NssfOutput {
    pub gross_salary: f64,
    pub nssf: f64,
}

pub struct NssfFormula;

impl Formula for NssfFormula {
    type Input = NssfInput;
    type Output = NssfOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "nssf_kenya",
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

        let mut total = 0.0_f64;
        let mut remaining = input.gross_salary;

        for tier in &rules.nssf_tiers {
            if remaining <= 0.0 { break; }
            let tier_size = tier.to - tier.from;
            let taxable = remaining.min(tier_size);
            total += taxable * tier.employee_rate;
            remaining -= taxable;
        }

        let nssf = (total * 100.0).round() / 100.0;

        Ok(NssfOutput {
            gross_salary: input.gross_salary,
            nssf,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "NSSF deduction computed progressive tier limits (6% rate).",
            "Tier 1 (up to 7,000 KES) + Tier 2 (from 7,000.01 to 36,000 KES)",
            "NSSF Act 2013"
        )
        .with_step(
            "NSSF Contribution",
            "Sum(Tier taxable * 6%)",
            format!("gross = {}", input.gross_salary),
            format!("{}", output.nssf)
        )
    }
}

#[cfg(test)]
mod tests {
    // Test code - .unwrap() on a known-good fixture is standard and acceptable here.
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn test_nssf_calculation() {
        let formula = NssfFormula;
        let input = NssfInput {
            gross_salary: 50000.0,
            effective_date: chrono::NaiveDate::from_ymd_opt(2025, 1, 31),
        };
        let out = formula.compute(&input).unwrap();
        assert_eq!(out.gross_salary, 50000.0);
        // Real fix: max employee NSSF cap is now KES 36,000 base (Feb 2024
        // phase) x 6% = 2,160.00 - was 1,080.00 against a stale pre-Feb-2024
        // 18,000 base. Pinned to the last day of the Year 2 phase (fee/jurisdictions/kenya/rules_2024-*.json).
        assert_eq!(out.nssf, 2160.0);
        // Year 3 (1 Feb 2025, UEL 72,000) and Year 4 (1 Feb 2026, LEL 9,000 / UEL 108,000)
        let at = |y, m, d| formula.compute(&NssfInput { gross_salary: 50000.0, effective_date: chrono::NaiveDate::from_ymd_opt(y, m, d) }).unwrap().nssf;
        assert_eq!(at(2025, 2, 1), 3000.0);
        assert_eq!(at(2026, 2, 1), 3000.0);
        assert_eq!(formula.compute(&NssfInput { gross_salary: 200000.0, effective_date: chrono::NaiveDate::from_ymd_opt(2026, 2, 1) }).unwrap().nssf, 6480.0);
    }
}
