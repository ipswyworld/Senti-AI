//! # Formula: Turnover Tax (TOT)
//!
//! ## Mathematical Specification
//! For taxable monthly gross turnover $R$:
//! $$T = R \times \text{TOT Rate}$$
//!
//! ## Source / Regulatory Basis
//! Kenya Revenue Authority (KRA) Income Tax Act, Section 12C. The rate and the annual turnover window come from the
//! rule version in force on the date (fee/jurisdictions/kenya): 3% from 1 Jul 2023, 1.5% from 19 Mar 2024 (KRA ToT
//! guide, Oct 2024); window KES 1M-25M a year.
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
//! - `annual_turnover` outside the window: not liable (eligible = false, tot = 0) with the reason.
//!
//! ## Why This Implementation Is Correct
//! Flat rate on the period's gross turnover, at the rate of the rule version in force on the date.

use serde::{Serialize, Deserialize};
use chrono::NaiveDate;
use senti_fee_engine::{Formula, FormulaMetadata, ValidationError, ComputeError, Explanation, Jurisdiction};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TotInput {
    /// Gross turnover for the period being taxed (ToT is filed monthly).
    pub revenue: f64,
    pub effective_date: Option<NaiveDate>,
    /// The business's annual gross turnover, if known: checked against the ToT window (KES 1M-25M).
    #[serde(default)]
    pub annual_turnover: Option<f64>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TotOutput {
    pub revenue: f64,
    pub tot: f64,
    #[serde(default)]
    pub rate: f64,
    /// False when `annual_turnover` falls outside the ToT window; `tot` is then 0 and `reason` says why.
    #[serde(default = "default_true")]
    pub eligible: bool,
    #[serde(default)]
    pub reason: Option<String>,
    #[serde(default)]
    pub rule_version: String,
}

fn default_true() -> bool {
    true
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
        // No date given: the rules in force today (this used to default to 2025-01-01).
        let date = input.effective_date.unwrap_or_else(senti_fee_jurisdiction::today);
        let pack = senti_fee_jurisdiction::select_pack(Jurisdiction::Kenya, date)
            .map_err(|e| ComputeError::Internal(e.to_string()))?;
        let rules = &pack.rules;

        if let Some(annual) = input.annual_turnover {
            let below = annual < rules.tot_band_min;
            let above = rules.tot_band_max.map_or(false, |max| annual > max);
            if below || above {
                let reason = if below {
                    format!("annual turnover {annual:.2} is below the KES {:.0} turnover tax threshold", rules.tot_band_min)
                } else {
                    format!("annual turnover {annual:.2} is above the KES {:.0} turnover tax ceiling: income tax applies instead",
                        rules.tot_band_max.unwrap_or_default())
                };
                return Ok(TotOutput { revenue: input.revenue, tot: 0.0, rate: rules.tot_rate, eligible: false,
                    reason: Some(reason), rule_version: pack.version.clone() });
            }
        }

        let tot = (input.revenue * rules.tot_rate * 100.0).round() / 100.0;

        Ok(TotOutput {
            revenue: input.revenue,
            tot,
            rate: rules.tot_rate,
            eligible: true,
            reason: None,
            rule_version: pack.version.clone(),
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Turnover Tax computed as a flat rate on gross monthly sales/revenue.",
            "T = R * ToT rate in force on the date",
            "Income Tax Act s.12C (rule version recorded in the output)"
        )
        .with_step(
            "Turnover Tax",
            format!("Revenue * {}%", output.rate * 100.0),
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
        let d = |s| NaiveDate::parse_from_str(s, "%Y-%m-%d").ok();
        let at = |date, annual| formula.compute(&TotInput { revenue: 100000.0, effective_date: d(date), annual_turnover: annual }).unwrap();
        // 3% until 18 Mar 2024, 1.5% from 19 Mar 2024
        assert_eq!(at("2024-03-18", None).tot, 3000.0);
        let out = at("2024-03-19", None);
        assert_eq!((out.tot, out.rule_version.as_str()), (1500.0, "KE-2024-03-19"));
        assert_eq!(at("2026-12-07", Some(1_200_000.0)).tot, 1500.0);
        // outside the annual window: not liable, with the reason
        let small = at("2026-12-07", Some(900_000.0));
        assert!(!small.eligible && small.tot == 0.0 && small.reason.unwrap().contains("below"));
        let big = at("2026-12-07", Some(30_000_000.0));
        assert!(!big.eligible && big.reason.unwrap().contains("above"));
        // a date with no rule version is refused, not computed with another year's rate
        let err = formula.compute(&TotInput { revenue: 1.0, effective_date: d("2023-01-01"), annual_turnover: None }).unwrap_err();
        assert!(format!("{err:?}").contains("NO_RULE"));
    }
}
