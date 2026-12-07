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
    /// Gross pay less the contributions the rule version makes deductible (NSSF; plus SHIF and Housing Levy from
    /// 27 Dec 2024). The PAYE bands apply to this, not to gross pay.
    #[serde(default)]
    pub taxable_pay: f64,
    /// Affordable housing relief credited against PAYE (15% of the levy, capped) before 27 Dec 2024; 0 after.
    #[serde(default)]
    pub housing_relief: f64,
    /// The rule version used, e.g. "KE-2024-12-27".
    #[serde(default)]
    pub rule_version: String,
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
        // No date given: the rules in force today (this used to default to 2025-01-01).
        let date = input.effective_date.unwrap_or_else(senti_fee_jurisdiction::today);
        let pack = senti_fee_jurisdiction::select_pack(Jurisdiction::Kenya, date)
            .map_err(|e| ComputeError::Internal(e.to_string()))?;
        let rules = &pack.rules;
        let r2 = |x: f64| (x * 100.0).round() / 100.0;

        // Statutory contributions first: some of them are deductible before PAYE.
        let mut nssf = 0.0;
        let mut nssf_rem = input.gross_salary;
        for tier in &rules.nssf_tiers {
            if nssf_rem <= 0.0 { break; }
            let tier_size = tier.to - tier.from;
            let taxable = nssf_rem.min(tier_size);
            nssf += taxable * tier.employee_rate;
            nssf_rem -= taxable;
        }
        let nssf = r2(nssf);
        // SHIF (2.75%, KES 300 minimum) only exists from 1 Oct 2024; earlier versions carry sha_rate 0.
        let sha = if rules.sha_rate > 0.0 { r2((input.gross_salary * rules.sha_rate).max(rules.sha_minimum)) } else { 0.0 };
        let housing_levy = r2(input.gross_salary * rules.housing_levy_rate);

        let deductible: f64 = rules.paye_deductions.iter().map(|d| match d.as_str() {
            "nssf" => nssf,
            "shif" => sha,
            "housing_levy" => housing_levy,
            _ => 0.0,
        }).sum();
        let taxable_pay = r2((input.gross_salary - deductible).max(0.0));

        let mut income_tax = 0.0;
        let mut remaining = taxable_pay;
        let mut breakdown = Vec::new();
        for (i, band) in rules.paye_bands.iter().enumerate() {
            if remaining <= 0.0 { break; }
            let band_size = match band.to {
                None => remaining,
                Some(to) => (to - band.from).round().min(remaining),
            };
            let taxable = remaining.min(band_size);
            let tax = r2(taxable * band.rate);
            income_tax += tax;
            remaining -= taxable;
            breakdown.push(BandLine {
                label: format!("Band {} ({:.1}%)", i + 1, band.rate * 100.0),
                taxable: r2(taxable),
                rate_pct: band.rate * 100.0,
                tax,
            });
        }

        let housing_relief = if rules.housing_levy_relief_rate > 0.0 {
            r2((housing_levy * rules.housing_levy_relief_rate).min(rules.housing_levy_relief_cap))
        } else { 0.0 };
        let paye = r2((income_tax - rules.personal_relief - housing_relief).max(0.0));

        let total_deductions = r2(paye + nssf + sha + housing_levy);
        let take_home = r2(input.gross_salary - total_deductions);

        Ok(PayeOutput {
            gross_salary: input.gross_salary,
            paye,
            nssf,
            sha,
            housing_levy,
            total_deductions,
            take_home,
            band_breakdown: breakdown,
            taxable_pay,
            housing_relief,
            rule_version: pack.version.clone(),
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

    fn on(gross: f64, date: &str) -> PayeOutput {
        let d = NaiveDate::parse_from_str(date, "%Y-%m-%d").unwrap();
        PayeFormula.compute(&PayeInput { gross_salary: gross, effective_date: Some(d) }).unwrap()
    }

    // Gross 50,000. Worked by hand; band 2 is 8,333 wide (24,000-32,333).
    #[test]
    fn paye_before_27_dec_2024_deducts_nssf_only_and_credits_housing_relief() {
        // NSSF 7,000 x 6% + 29,000 x 6% = 2,160 ; taxable 47,840
        // tax 2,400 + 2,083.25 + 15,507 x 30% (4,652.10) = 9,135.35 ; less relief 2,400 and
        // housing relief 15% x 750 = 112.50 -> 6,622.85
        let out = on(50000.0, "2024-12-26");
        assert_eq!((out.nssf, out.sha, out.housing_levy), (2160.0, 1375.0, 750.0));
        assert_eq!((out.taxable_pay, out.housing_relief, out.paye), (47840.0, 112.5, 6622.85));
        assert_eq!(out.rule_version, "KE-2024-10-01");
    }

    #[test]
    fn paye_from_27_dec_2024_deducts_nssf_shif_and_housing_levy() {
        // taxable 50,000 - 2,160 - 1,375 - 750 = 45,715 ; tax 2,400 + 2,083.25 + 13,382 x 30% (4,014.60)
        // = 8,497.85 ; less 2,400 -> 6,097.85 ; no housing relief any more
        let out = on(50000.0, "2024-12-27");
        assert_eq!((out.taxable_pay, out.housing_relief, out.paye), (45715.0, 0.0, 6097.85));
        assert_eq!(out.take_home, 50000.0 - 6097.85 - 2160.0 - 1375.0 - 750.0);
    }

    #[test]
    fn paye_with_nssf_year_4_limits() {
        // NSSF 9,000 x 6% + 41,000 x 6% = 3,000 ; taxable 50,000 - 3,000 - 1,375 - 750 = 44,875
        // tax 2,400 + 2,083.25 + 12,542 x 30% (3,762.60) = 8,245.85 ; less 2,400 -> 5,845.85
        let out = on(50000.0, "2026-02-01");
        assert_eq!((out.nssf, out.taxable_pay, out.paye), (3000.0, 44875.0, 5845.85));
        assert_eq!(out.rule_version, "KE-2026-02-01");
    }

    #[test]
    fn paye_for_a_date_with_no_rule_version_is_refused() {
        let d = NaiveDate::parse_from_str("2023-06-30", "%Y-%m-%d").unwrap();
        let err = PayeFormula.compute(&PayeInput { gross_salary: 50000.0, effective_date: Some(d) }).unwrap_err();
        assert!(format!("{err:?}").contains("NO_RULE"));
    }

    #[test]
    fn test_paye_applies_the_sha_minimum_for_low_earners() {
        // Gross 1,000: PAYE 0 (relief covers the 10% band), NSSF 60, housing levy 15, and SHIF at its
        // KES 300 minimum (2.75% would be only 27.50). Deductions 375, take-home 625.
        let formula = PayeFormula;
        let _ = formula;
        let out = on(1000.0, "2026-02-01");
        assert_eq!(out.paye, 0.0);
        assert_eq!(out.nssf, 60.0);
        assert_eq!(out.sha, 300.0);
        assert_eq!(out.housing_levy, 15.0);
        assert_eq!(out.total_deductions, 375.0);
        assert_eq!(out.take_home, 625.0);
    }
}
