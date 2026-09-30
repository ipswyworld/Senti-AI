//! # Formula: Progressive PAYE (Kenya)
//!
//! ## Mathematical Specification
//! For taxable income bands $B_i = [L_i, U_i]$ with tax rates $R_i$:
//! $$T = \sum \max(0, \min(I, U_i) - L_i) \times R_i - \text{Relief}$$
//!
//! ## Source / Regulatory Basis
//! Kenya Revenue Authority (KRA) Income Tax Act, Section 5, as amended by the Finance Act 2023.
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
//! KES-centric. Currency conversion must happen upstream if gross salary is provided in non-KES currency.
//!
//! ## Edge Cases
//! - Gross <= 0: Rejected by validation.
//! - Gross within first band: Tax is calculated, relief is applied, final PAYE is bounded to minimum 0.
//!
//! ## Why This Implementation Is Correct
//! Replicates progressive band-rate matching exactly, applies statutory personal relief (KES 2,400/month),
//! and integrates standard NSSF, SHA, and Housing Levy calculations dynamically.

use serde::{Serialize, Deserialize};
use chrono::NaiveDate;
use senti_fee_engine::{Formula, FormulaMetadata, ValidationError, ComputeError, Explanation, Jurisdiction};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PayeInput {
    pub gross_salary: f64,
    pub effective_date: Option<NaiveDate>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BandLine {
    pub label: String,
    pub taxable: f64,
    pub rate_pct: f64,
    pub tax: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PayeOutput {
    pub gross_salary: f64,
    pub paye: f64,
    pub nssf: f64,
    pub sha: f64,
    pub housing_levy: f64,
    pub total_deductions: f64,
    pub take_home: f64,
    pub band_breakdown: Vec<BandLine>,
}

pub struct PayeFormula;

impl Formula for PayeFormula {
    type Input = PayeInput;
    type Output = PayeOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "paye_kenya",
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
        senti_fee_validators::require_greater_than_zero(input.gross_salary, "gross_salary")
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // Safe: 2025-01-01 is a hardcoded, always-valid calendar date.
        let date = input.effective_date.unwrap_or_else(|| {
            NaiveDate::from_ymd_opt(2025, 1, 1).expect("2025-01-01 is a valid calendar date")
        });
        let rules = senti_fee_jurisdiction::get_rules(Jurisdiction::Kenya, date)
            .map_err(|e| ComputeError::Internal(e))?;

        let mut income_tax = 0.0;
        let mut remaining = input.gross_salary;
        let mut breakdown = Vec::new();

        for (i, band) in rules.paye_bands.iter().enumerate() {
            if remaining <= 0.0 { break; }
            let to_val = band.to.unwrap_or(f64::MAX);
            let band_size = if to_val == f64::MAX {
                remaining
            } else {
                (to_val - band.from).round().min(remaining)
            };

            let taxable = remaining.min(band_size);
            let tax = (taxable * band.rate * 100.0).round() / 100.0;
            income_tax += tax;
            remaining -= taxable;

            breakdown.push(BandLine {
                label: format!("Band {} ({:.1}%)", i + 1, band.rate * 100.0),
                taxable: (taxable * 100.0).round() / 100.0,
                rate_pct: band.rate * 100.0,
                tax,
            });
        }

        let paye = (income_tax - rules.personal_relief).max(0.0);
        let paye = (paye * 100.0).round() / 100.0;

        // Calculate NSSF
        let mut nssf = 0.0;
        let mut nssf_rem = input.gross_salary;
        for tier in &rules.nssf_tiers {
            if nssf_rem <= 0.0 { break; }
            let tier_size = tier.to - tier.from;
            let taxable = nssf_rem.min(tier_size);
            nssf += taxable * tier.employee_rate;
            nssf_rem -= taxable;
        }
        let nssf = (nssf * 100.0).round() / 100.0;

        // SHA
        let sha = ((input.gross_salary * rules.sha_rate).max(rules.sha_minimum) * 100.0).round() / 100.0;

        // Housing Levy
        let housing_levy = (input.gross_salary * rules.housing_levy_rate * 100.0).round() / 100.0;

        let total_deductions = ((paye + nssf + sha + housing_levy) * 100.0).round() / 100.0;
        let take_home = ((input.gross_salary - total_deductions) * 100.0).round() / 100.0;

        Ok(PayeOutput {
            gross_salary: input.gross_salary,
            paye,
            nssf,
            sha,
            housing_levy,
            total_deductions,
            take_home,
            band_breakdown: breakdown,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "KRA progressive tax computation including relief and statutory deductions.",
            "Progressive rates: [10%, 25%, 30%, 32.5%, 35%]",
            "KRA Finance Act 2023"
        )
        .with_step(
            "Progressive PAYE",
            "Sum(taxable_in_band * rate) - personal_relief",
            format!("gross = {}, relief = 2400", input.gross_salary),
            format!("{}", output.paye)
        )
        .with_step(
            "NSSF contribution",
            "Tier 1 (6% up to 7k) + Tier 2 (6% up to 36k)",
            format!("gross = {}", input.gross_salary),
            format!("{}", output.nssf)
        )
        .with_step(
            "SHIF (SHA) contribution",
            "max(Gross * 2.75%, 300)",
            format!("gross = {}", input.gross_salary),
            format!("{}", output.sha)
        )
        .with_step(
            "Housing Levy",
            "Gross * 1.5%",
            format!("gross = {}", input.gross_salary),
            format!("{}", output.housing_levy)
        )
    }
}

#[cfg(test)]
mod tests {
    // Test code - .unwrap() on a known-good fixture is standard and acceptable here.
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn test_paye_calculation() {
        let formula = PayeFormula;
        let input = PayeInput {
            gross_salary: 50000.0,
            effective_date: None,
        };
        let out = formula.compute(&input).unwrap();
        assert_eq!(out.gross_salary, 50000.0);
        assert_eq!(out.paye, 7383.35); // matching standard KRA paye
        // Real fix: NSSF max employee cap is now KES 36,000 base (Feb 2024
        // phase) x 6% = 2,160.00 - was 1,080.00 against a stale pre-Feb-2024
        // 18,000 base. take_home/total_deductions recomputed accordingly.
        assert_eq!(out.nssf, 2160.0);
        assert_eq!(out.sha, 1375.0);
        assert_eq!(out.housing_levy, 750.0);
        assert_eq!(out.take_home, 38331.65);
    }

    #[test]
    fn test_paye_applies_the_sha_minimum_for_low_earners() {
        // Gross 1,000: PAYE 0 (relief covers the 10% band), NSSF 60, housing levy 15, and SHIF at its
        // KES 300 minimum (2.75% would be only 27.50). Deductions 375, take-home 625.
        let formula = PayeFormula;
        let out = formula.compute(&PayeInput { gross_salary: 1000.0, effective_date: None }).unwrap();
        assert_eq!(out.paye, 0.0);
        assert_eq!(out.nssf, 60.0);
        assert_eq!(out.sha, 300.0);
        assert_eq!(out.housing_levy, 15.0);
        assert_eq!(out.total_deductions, 375.0);
        assert_eq!(out.take_home, 625.0);
    }
}
