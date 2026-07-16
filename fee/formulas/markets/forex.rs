//! # Formula: Forex Conversion
//!
//! ## Mathematical Specification
//! For original amount $A$ and exchange rate $R$:
//! $$A_{\text{converted}} = A \times R$$
//!
//! ## Source / Regulatory Basis
//! Standard foreign exchange accounting and conversion practice (e.g. IAS 21 - The Effects of Changes in Foreign Exchange Rates).
//!
//! ## Category
//! fee/formulas/markets/
//!
//! ## Jurisdiction
//! Jurisdiction-independent
//!
//! ## Precision & Rounding
//! Computed in f64. Output rounded to 2 decimal places using standard half-up rounding.
//!
//! ## Currency Handling
//! Multi-currency. Caller is responsible for passing the correct exchange rate.
//!
//! ## Edge Cases
//! - Amount < 0: Allowed for negative balances.
//! - Rate <= 0: Rejected by validation.
//!
//! ## Why This Implementation Is Correct
//! Solves standard multiplication-based foreign currency conversion, returning rounded value and rate used.

use serde::{Serialize, Deserialize};
use senti_fee_engine::{Formula, FormulaMetadata, ValidationError, ComputeError, Explanation, Jurisdiction};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ForexInput {
    pub amount: f64,
    pub rate: f64,
    pub from_currency: String,
    pub to_currency: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ForexOutput {
    pub original_amount: f64,
    pub converted_amount: f64,
    pub rate_used: f64,
    pub from_currency: String,
    pub to_currency: String,
}

pub struct ForexFormula;

impl Formula for ForexFormula {
    type Input = ForexInput;
    type Output = ForexOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "forex_conversion",
            category: "markets",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "rate", "currency", "currency"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.rate, "rate")?;
        senti_fee_validators::require_valid_currency(&input.from_currency, "from_currency")?;
        senti_fee_validators::require_valid_currency(&input.to_currency, "to_currency")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let converted = (input.amount * input.rate * 100.0).round() / 100.0;
        Ok(ForexOutput {
            original_amount: input.amount,
            converted_amount: converted,
            rate_used: input.rate,
            from_currency: input.from_currency.to_uppercase(),
            to_currency: input.to_currency.to_uppercase(),
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Forex conversion converts an amount from one currency to another using the specified exchange rate.",
            "Converted = Amount * Rate",
            "IAS 21 Accounting Convention"
        )
        .with_step(
            "Currency conversion",
            "Amount * Rate",
            format!("amount = {}, rate = {}", input.amount, input.rate),
            format!("{} {}", output.converted_amount, output.to_currency)
        )
    }
}

#[cfg(test)]
mod tests {
    // Test code - .unwrap() on a known-good fixture is standard and acceptable here.
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn test_forex_calculation() {
        let formula = ForexFormula;
        let input = ForexInput {
            amount: 100.0,
            rate: 130.0,
            from_currency: "USD".to_string(),
            to_currency: "KES".to_string(),
        };
        let out = formula.compute(&input).unwrap();
        assert_eq!(out.original_amount, 100.0);
        assert_eq!(out.converted_amount, 13000.0);
    }
}
