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
    /// True when `amount` already includes VAT (1,160 -> VAT 160, net 1,000). Default false: `amount` is
    /// VAT-exclusive (1,000 -> VAT 160, total 1,160). Owner decisions A-31 (2026-12-07) and 2026-12-18; the Python
    /// engine's `vat_kenya(vat_inclusive=...)` takes the same flag, so `vat_inclusive` is accepted too.
    #[serde(default, alias = "vat_inclusive")]
    pub inclusive: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct VatOutput {
    /// The amount as given.
    pub amount: f64,
    pub vat: f64,
    /// VAT-inclusive total (equal to `amount` when the input was inclusive).
    pub total: f64,
    /// VAT-exclusive value (equal to `amount` when the input was exclusive).
    #[serde(default)]
    pub net: f64,
    /// Which reading of `amount` was used.
    #[serde(default)]
    pub inclusive: bool,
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
        // No date given: the rules in force today (this used to default to 2025-01-01).
        let date = input.effective_date.unwrap_or_else(senti_fee_jurisdiction::today);
        let rules = senti_fee_jurisdiction::get_rules(Jurisdiction::Kenya, date)
            .map_err(|e| ComputeError::Internal(e))?;

        let rate = rules.vat_standard_rate;
        let round2 = |x: f64| (x * 100.0).round() / 100.0;
        let (net, vat, total) = if input.inclusive {
            // Net and VAT are each rounded from the unrounded net, exactly as Python's vat_kenya does, so both
            // engines agree to the cent (tests/regression/kra_cross_engine_check.py checks it).
            let net_raw = input.amount / (1.0 + rate);
            (round2(net_raw), round2(input.amount - net_raw), input.amount)
        } else {
            let vat = round2(input.amount * rate);
            (input.amount, vat, round2(input.amount + vat))
        };

        Ok(VatOutput {
            amount: input.amount,
            vat,
            total,
            net,
            inclusive: input.inclusive,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        if output.inclusive {
            return Explanation::new(
                "VAT extracted from a VAT-inclusive amount at the KRA standard rate of 16%.",
                "Net = Amount / 1.16; VAT = Amount - Net",
                "VAT Act 2013 Standard Rate",
            )
            .with_step(
                "Net (VAT-exclusive) value",
                "Amount / 1.16",
                format!("amount = {}", input.amount),
                format!("{}", output.net),
            )
            .with_step(
                "VAT contained in the amount",
                "Amount - Net",
                format!("amount = {}, net = {}", input.amount, output.net),
                format!("{}", output.vat),
            );
        }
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
            inclusive: false,
        };
        let out = formula.compute(&input).unwrap();
        assert_eq!(out.amount, 50000.0);
        assert_eq!(out.vat, 8000.0);
        assert_eq!(out.total, 58000.0);
        assert_eq!(out.net, 50000.0);
        assert!(!out.inclusive);
    }

    #[test]
    fn inclusive_amount_has_its_vat_extracted() {
        let out = VatFormula
            .compute(&VatInput { amount: 1160.0, effective_date: None, inclusive: true })
            .unwrap();
        assert_eq!(out.net, 1000.0);
        assert_eq!(out.vat, 160.0);
        assert_eq!(out.total, 1160.0);
        assert!(out.inclusive);
    }

    #[test]
    fn unflagged_amount_is_exclusive_and_python_flag_name_is_accepted() {
        // Same input, two engines, one answer: 1,160 unflagged is exclusive (VAT 185.60) on both surfaces now.
        let plain: VatInput = serde_json::from_value(serde_json::json!({"amount": 1160.0, "effective_date": null})).unwrap();
        assert!(!plain.inclusive);
        assert_eq!(VatFormula.compute(&plain).unwrap().vat, 185.6);
        let py: VatInput = serde_json::from_value(serde_json::json!({"amount": 1160.0, "vat_inclusive": true})).unwrap();
        assert!(py.inclusive);
    }
}
