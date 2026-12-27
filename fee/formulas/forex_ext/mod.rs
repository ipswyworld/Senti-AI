//! # Foreign Exchange Extended Formula Suite
//!
//! Contains 25 formulas modeling direct/indirect quotes, cross rates, forward parity,
//! purchasing power parity, hedging payoffs, pip value, margin requirements, covered interest arbitrage,
//! net exposure, and translation gain/loss.

use serde::{Serialize, Deserialize};
use senti_fee_engine::{Formula, FormulaMetadata, ValidationError, ComputeError, Explanation, Jurisdiction};

/// Rounding for outputs declared as a decimal `rate` (0.0667 = 6.67%, or an exchange rate): two decimals would turn
/// 0.0051 into 0.01, so these keep six (queue F-3).
fn round_rate(val: f64) -> f64 {
    (val * 1_000_000.0).round() / 1_000_000.0
}

fn round_2(val: f64) -> f64 {
    (val * 100.0).round() / 100.0
}

fn require_percentage(val: f64, name: &str) -> Result<(), ValidationError> {
    senti_fee_validators::require_range(val, 0.0, 1.0, name)
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ValueOutput {
    pub value: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ForexBasicInput {
    pub rate_or_price: f64,
}

// ────────────────────────────────────────────────────────
// 1. Forex Direct Quote
// ────────────────────────────────────────────────────────

pub struct ForexDirectQuoteFormula;

impl Formula for ForexDirectQuoteFormula {
    type Input = ForexBasicInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "forex_direct_quote",
            category: "forex_ext",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rate"],
            output_unit: "rate",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.rate_or_price, "indirect_quote")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_rate(1.0 / input.rate_or_price) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates direct quote exchange rate (domestic per unit of foreign).",
            "Direct Quote = 1 / Indirect Quote",
            "FX market conventions"
        )
        .with_step("Direct Quote", "1 / Indirect", format!("1 / {}", input.rate_or_price), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 2. Forex Indirect Quote
// ────────────────────────────────────────────────────────

pub struct ForexIndirectQuoteFormula;

impl Formula for ForexIndirectQuoteFormula {
    type Input = ForexBasicInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "forex_indirect_quote",
            category: "forex_ext",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rate"],
            output_unit: "rate",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.rate_or_price, "direct_quote")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_rate(1.0 / input.rate_or_price) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates indirect quote exchange rate (foreign per unit of domestic).",
            "Indirect Quote = 1 / Direct Quote",
            "FX market conventions"
        )
        .with_step("Indirect Quote", "1 / Direct", format!("1 / {}", input.rate_or_price), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 3. Forex Cross Rate
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CrossRateInput {
    pub base_to_currency_a: f64,
    pub base_to_currency_b: f64,
}

pub struct ForexCrossRateFormula;

impl Formula for ForexCrossRateFormula {
    type Input = CrossRateInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "forex_cross_rate",
            category: "forex_ext",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rate", "rate"],
            output_unit: "rate",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.base_to_currency_a, "base_to_currency_a")?;
        senti_fee_validators::require_greater_than_zero(input.base_to_currency_b, "base_to_currency_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_rate(input.base_to_currency_b / input.base_to_currency_a) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates cross exchange rate between currency A and currency B via a third base currency.",
            "Cross Rate (A/B) = Base-to-B / Base-to-A",
            "FX market conventions"
        )
        .with_step("Cross Rate (A/B)", "Rate_B / Rate_A", format!("{} / {}", input.base_to_currency_b, input.base_to_currency_a), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 4. Forex Forward Rate Interest Rate Parity
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IrParityInput {
    pub spot_rate: f64,
    pub interest_rate_domestic: f64, // fraction
    pub interest_rate_foreign: f64, // fraction
    pub days: f64,
}

pub struct ForexForwardRateIrParityFormula;

impl Formula for ForexForwardRateIrParityFormula {
    type Input = IrParityInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "forex_forward_rate_ir_parity",
            category: "forex_ext",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rate", "rate", "rate", "count"],
            output_unit: "rate",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.spot_rate, "spot_rate")?;
        require_percentage(input.interest_rate_domestic, "interest_rate_domestic")?;
        require_percentage(input.interest_rate_foreign, "interest_rate_foreign")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let t = input.days / 360.0;
        let num = 1.0 + input.interest_rate_domestic * t;
        let den = 1.0 + input.interest_rate_foreign * t;
        let fwd = input.spot_rate * (num / den);
        Ok(ValueOutput { value: round_rate(fwd) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the forward exchange rate utilizing covered interest rate parity.",
            "Forward Rate = Spot * (1 + r_d * t) / (1 + r_f * t)",
            "Covered Interest Rate Parity theory"
        )
        .with_step("Forward Rate", "Spot * (1 + r_d*t) / (1 + r_f*t)", format!("{} * (1 + {}*{}) / (1 + {}*{})", input.spot_rate, input.interest_rate_domestic, input.days/360.0, input.interest_rate_foreign, input.days/360.0), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 5. Forex Forward Premium / Discount
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PremiumDiscountInput {
    pub spot_rate: f64,
    pub forward_rate: f64,
    pub days: f64,
}

pub struct ForexForwardPremiumDiscountFormula;

impl Formula for ForexForwardPremiumDiscountFormula {
    type Input = PremiumDiscountInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "forex_forward_premium_discount",
            category: "forex_ext",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rate", "rate", "count"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.spot_rate, "spot_rate")?;
        senti_fee_validators::require_greater_than_zero(input.days, "days")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let pct = ((input.forward_rate - input.spot_rate) / input.spot_rate) * (360.0 / input.days) * 100.0;
        Ok(ValueOutput { value: round_2(pct) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates annualized forward premium or discount percentage.",
            "Premium/Discount % = ((Fwd - Spot) / Spot) * (360 / Days) * 100",
            "FX market metrics"
        )
        .with_step("Annualized Premium/Discount %", "((Fwd - Spot) / Spot) * (360 / Days) * 100", format!("(({} - {}) / {}) * (360 / {}) * 100", input.forward_rate, input.spot_rate, input.spot_rate, input.days), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 6. Forex Bid-Ask Spread %
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BidAskInput {
    pub bid: f64,
    pub ask: f64,
}

pub struct ForexBidAskSpreadPctFormula;

impl Formula for ForexBidAskSpreadPctFormula {
    type Input = BidAskInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "forex_bid_ask_spread_pct",
            category: "forex_ext",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rate", "rate"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.ask, "ask")?;
        senti_fee_validators::require_non_negative(input.bid, "bid")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let spread = ((input.ask - input.bid) / input.ask) * 100.0;
        Ok(ValueOutput { value: round_2(spread) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates transaction cost bid-ask spread percentage.",
            "Bid-Ask Spread % = ((Ask - Bid) / Ask) * 100",
            "FX trading cost standard"
        )
        .with_step("Spread %", "((Ask - Bid) / Ask) * 100", format!("(({} - {}) / {}) * 100", input.ask, input.bid, input.ask), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 7. Forex Cross Rate Bid
// ────────────────────────────────────────────────────────

pub struct ForexCrossRateBidFormula;

impl Formula for ForexCrossRateBidFormula {
    type Input = CrossRateInput; // base_to_currency_a = ask_A, base_to_currency_b = bid_B
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "forex_cross_rate_bid",
            category: "forex_ext",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rate", "rate"],
            output_unit: "rate",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.base_to_currency_a, "ask_rate_currency_a")?;
        senti_fee_validators::require_greater_than_zero(input.base_to_currency_b, "bid_rate_currency_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // Cross bid: Bid_B / Ask_A
        Ok(ValueOutput { value: round_rate(input.base_to_currency_b / input.base_to_currency_a) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates cross rate bid price.",
            "Cross Bid = Bid_B / Ask_A",
            "FX market cross pricing rules"
        )
        .with_step("Cross Bid", "Bid_B / Ask_A", format!("{} / {}", input.base_to_currency_b, input.base_to_currency_a), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 8. Forex Cross Rate Ask
// ────────────────────────────────────────────────────────

pub struct ForexCrossRateAskFormula;

impl Formula for ForexCrossRateAskFormula {
    type Input = CrossRateInput; // base_to_currency_a = bid_A, base_to_currency_b = ask_B
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "forex_cross_rate_ask",
            category: "forex_ext",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rate", "rate"],
            output_unit: "rate",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.base_to_currency_a, "bid_rate_currency_a")?;
        senti_fee_validators::require_greater_than_zero(input.base_to_currency_b, "ask_rate_currency_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // Cross ask: Ask_B / Bid_A
        Ok(ValueOutput { value: round_rate(input.base_to_currency_b / input.base_to_currency_a) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates cross rate ask price.",
            "Cross Ask = Ask_B / Bid_A",
            "FX market cross pricing rules"
        )
        .with_step("Cross Ask", "Ask_B / Bid_A", format!("{} / {}", input.base_to_currency_b, input.base_to_currency_a), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 9. Forex Purchasing Power Parity Absolute
// ────────────────────────────────────────────────────────

pub struct ForexPurchasingPowerParityAbsoluteFormula;

impl Formula for ForexPurchasingPowerParityAbsoluteFormula {
    type Input = CrossRateInput; // base_to_currency_a = price_foreign, base_to_currency_b = price_domestic
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "forex_purchasing_power_parity_absolute",
            category: "forex_ext",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "rate",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.base_to_currency_a, "price_foreign")?;
        senti_fee_validators::require_greater_than_zero(input.base_to_currency_b, "price_domestic")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_rate(input.base_to_currency_b / input.base_to_currency_a) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates absolute purchasing power parity exchange rate equilibrium.",
            "PPP Rate = Price Domestic / Price Foreign",
            "Absolute Purchasing Power Parity theory"
        )
        .with_step("PPP Rate", "Price_Dom / Price_For", format!("{} / {}", input.base_to_currency_b, input.base_to_currency_a), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 10. Forex Purchasing Power Parity Relative
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PppRelativeInput {
    pub spot_rate: f64,
    pub inflation_domestic: f64, // fraction
    pub inflation_foreign: f64, // fraction
}

pub struct ForexPurchasingPowerParityRelativeFormula;

impl Formula for ForexPurchasingPowerParityRelativeFormula {
    type Input = PppRelativeInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "forex_purchasing_power_parity_relative",
            category: "forex_ext",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rate", "rate", "rate"],
            output_unit: "rate",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.spot_rate, "spot_rate")?;
        require_percentage(input.inflation_domestic, "inflation_domestic")?;
        require_percentage(input.inflation_foreign, "inflation_foreign")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let expected = input.spot_rate * ((1.0 + input.inflation_domestic) / (1.0 + input.inflation_foreign));
        Ok(ValueOutput { value: round_rate(expected) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Estimates future spot rate utilizing relative purchasing power parity.",
            "Expected Spot = Spot * (1 + inflation_dom) / (1 + inflation_for)",
            "Relative Purchasing Power Parity theory"
        )
        .with_step("Expected Spot Rate", "Spot * (1 + inf_d) / (1 + inf_f)", format!("{} * (1 + {}) / (1 + {})", input.spot_rate, input.inflation_domestic, input.inflation_foreign), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 11. Forex Real Exchange Rate
// ────────────────────────────────────────────────────────

pub struct ForexRealExchangeRateFormula;

impl Formula for ForexRealExchangeRateFormula {
    type Input = PppRelativeInput; // spot_rate = nominal_rate, inflation_domestic = price_domestic, inflation_foreign = price_foreign
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "forex_real_exchange_rate",
            category: "forex_ext",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rate", "amount", "amount"],
            output_unit: "rate",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.spot_rate, "nominal_rate")?;
        senti_fee_validators::require_greater_than_zero(input.inflation_domestic, "price_domestic")?;
        senti_fee_validators::require_greater_than_zero(input.inflation_foreign, "price_foreign")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let real = input.spot_rate * (input.inflation_foreign / input.inflation_domestic);
        Ok(ValueOutput { value: round_rate(real) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the inflation-adjusted real exchange rate.",
            "Real Exchange Rate = Nominal Rate * (Price Foreign / Price Domestic)",
            "International macroeconomics theory"
        )
        .with_step("Real Exchange Rate", "Nominal * (P_foreign / P_domestic)", format!("{} * ({} / {})", input.spot_rate, input.inflation_foreign, input.inflation_domestic), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 12. Forex Hedging Payoff Forward
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HedgingPayoffInput {
    pub spot_at_expiry: f64,
    pub contract_rate: f64,
    pub size: f64,
    pub option_premium: f64, // unused for forward
}

pub struct ForexHedgingPayoffForwardFormula;

impl Formula for ForexHedgingPayoffForwardFormula {
    type Input = HedgingPayoffInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "forex_hedging_payoff_forward",
            category: "forex_ext",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rate", "rate", "amount", "unused"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.size, "contract_size")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let payoff = (input.spot_at_expiry - input.contract_rate) * input.size;
        Ok(ValueOutput { value: round_2(payoff) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates net payoff from forward contract hedge.",
            "Payoff = (Spot Expiry - Forward Rate) * Contract Size",
            "FX derivatives valuation"
        )
        .with_step("Forward Hedging Payoff", "(Spot - Fwd) * Size", format!("({} - {}) * {}", input.spot_at_expiry, input.contract_rate, input.size), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 13. Forex Hedging Payoff Call Option
// ────────────────────────────────────────────────────────

pub struct ForexHedgingPayoffCallOptionFormula;

impl Formula for ForexHedgingPayoffCallOptionFormula {
    type Input = HedgingPayoffInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "forex_hedging_payoff_call_option",
            category: "forex_ext",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rate", "rate", "amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.size, "contract_size")?;
        senti_fee_validators::require_non_negative(input.option_premium, "option_premium")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let intrinsic = (input.spot_at_expiry - input.contract_rate).max(0.0) * input.size;
        let payoff = intrinsic - input.option_premium;
        Ok(ValueOutput { value: round_2(payoff) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates net payoff from call option hedge.",
            "Payoff = Max(0, Spot Expiry - Strike Price) * Size - Premium",
            "FX derivatives valuation"
        )
        .with_step("Call Option Hedging Payoff", "Intrinsic - Premium", format!("Max(0, {} - {}) * {} - {}", input.spot_at_expiry, input.contract_rate, input.size, input.option_premium), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 14. Forex Hedging Payoff Put Option
// ────────────────────────────────────────────────────────

pub struct ForexHedgingPayoffPutOptionFormula;

impl Formula for ForexHedgingPayoffPutOptionFormula {
    type Input = HedgingPayoffInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "forex_hedging_payoff_put_option",
            category: "forex_ext",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rate", "rate", "amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.size, "contract_size")?;
        senti_fee_validators::require_non_negative(input.option_premium, "option_premium")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let intrinsic = (input.contract_rate - input.spot_at_expiry).max(0.0) * input.size;
        let payoff = intrinsic - input.option_premium;
        Ok(ValueOutput { value: round_2(payoff) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates net payoff from put option hedge.",
            "Payoff = Max(0, Strike Price - Spot Expiry) * Size - Premium",
            "FX derivatives valuation"
        )
        .with_step("Put Option Hedging Payoff", "Intrinsic - Premium", format!("Max(0, {} - {}) * {} - {}", input.contract_rate, input.spot_at_expiry, input.size, input.option_premium), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 15. Forex Value at Risk (VaR)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ForexVarInput {
    pub position_size: f64,
    pub volatility: f64, // fraction
    pub z_score: f64,
    pub days: f64,
}

pub struct ForexValueAtRiskVarFormula;

impl Formula for ForexValueAtRiskVarFormula {
    type Input = ForexVarInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "forex_value_at_risk_var",
            category: "forex_ext",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "rate", "ratio", "count"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.position_size, "position_size")?;
        require_percentage(input.volatility, "volatility")?;
        senti_fee_validators::require_non_negative(input.days, "days")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let var = input.position_size * input.volatility * input.z_score * input.days.sqrt();
        Ok(ValueOutput { value: round_2(var) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates foreign exchange Value at Risk (VaR) utilizing parametric method.",
            "VaR = Position Size * Volatility * Z-Score * Sqrt(Days)",
            "Risk management Basel standards"
        )
        .with_step("Forex VaR", "Parametric calculation", format!("{} * {} * {} * Sqrt({})", input.position_size, input.volatility, input.z_score, input.days), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 16. Forex Pip Value
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PipInput {
    pub exchange_rate: f64,
    pub lot_size: f64,
    pub one_pip: f64, // e.g. 0.0001
}

pub struct ForexPipValueFormula;

impl Formula for ForexPipValueFormula {
    type Input = PipInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "forex_pip_value",
            category: "forex_ext",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rate", "amount", "ratio"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.exchange_rate, "exchange_rate")?;
        senti_fee_validators::require_greater_than_zero(input.one_pip, "one_pip")?;
        senti_fee_validators::require_non_negative(input.lot_size, "lot_size")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let pip_val = (input.one_pip / input.exchange_rate) * input.lot_size;
        Ok(ValueOutput { value: round_2(pip_val) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates pip value of a forex position in the quote currency.",
            "Pip Value = (One Pip / Exchange Rate) * Lot Size",
            "FX trading standards"
        )
        .with_step("Pip Value", "(One_Pip / Exchange_Rate) * Lot_Size", format!("({} / {}) * {}", input.one_pip, input.exchange_rate, input.lot_size), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 17. Forex Pip Value USD
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PipUsdInput {
    pub pip_value_in_quote: f64,
    pub quote_to_usd_rate: f64,
}

pub struct ForexPipValueUsdFormula;

impl Formula for ForexPipValueUsdFormula {
    type Input = PipUsdInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "forex_pip_value_usd",
            category: "forex_ext",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "rate"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.pip_value_in_quote, "pip_value_in_quote")?;
        senti_fee_validators::require_greater_than_zero(input.quote_to_usd_rate, "quote_to_usd_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.pip_value_in_quote * input.quote_to_usd_rate) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Converts a position pip value into USD base currency equivalent.",
            "Pip Value USD = Pip Value Quote * Quote/USD Rate",
            "FX trading standards"
        )
        .with_step("Pip Value USD", "Quote_Pip * Rate", format!("{} * {}", input.pip_value_in_quote, input.quote_to_usd_rate), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 18. Forex Leverage Margin Requirement
// ────────────────────────────────────────────────────────

pub struct ForexLeverageMarginRequirementFormula;

impl Formula for ForexLeverageMarginRequirementFormula {
    type Input = CrossRateInput; // base_to_currency_a = position_size, base_to_currency_b = leverage_ratio
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "forex_leverage_margin_requirement",
            category: "forex_ext",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "ratio"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.base_to_currency_a, "position_size")?;
        senti_fee_validators::require_greater_than_zero(input.base_to_currency_b, "leverage_ratio")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.base_to_currency_a / input.base_to_currency_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates margin deposit required to open a leveraged forex position.",
            "Margin Required = Position Size / Leverage Ratio",
            "FX brokerage guidelines"
        )
        .with_step("Margin Required", "Size / Leverage", format!("{} / {}", input.base_to_currency_a, input.base_to_currency_b), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 19. Forex Hedging Ratio Optimal
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HedgeRatioInput {
    pub correlation: f64,
    pub volatility_domestic: f64, // fraction
    pub volatility_foreign: f64, // fraction
}

pub struct ForexHedgingRatioOptimalFormula;

impl Formula for ForexHedgingRatioOptimalFormula {
    type Input = HedgeRatioInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "forex_hedging_ratio_optimal",
            category: "forex_ext",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["ratio", "rate", "rate"],
            output_unit: "ratio",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_range(input.correlation, -1.0, 1.0, "correlation")?;
        senti_fee_validators::require_greater_than_zero(input.volatility_foreign, "volatility_foreign")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let ratio = input.correlation * (input.volatility_domestic / input.volatility_foreign);
        Ok(ValueOutput { value: round_2(ratio) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the minimum variance optimal hedging ratio.",
            "Optimal Hedge Ratio = Correlation * (Vol Domestic / Vol Foreign)",
            "Modern portfolio hedging theory"
        )
        .with_step("Optimal Hedge Ratio", "Corr * (Vol_Dom / Vol_For)", format!("{} * ({} / {})", input.correlation, input.volatility_domestic, input.volatility_foreign), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 20. Forex Triangular Arbitrage Profit
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TriangularInput {
    pub rate_a_to_b: f64,
    pub rate_b_to_c: f64,
    pub rate_c_to_a: f64,
    pub size: f64,
}

pub struct ForexTriangularArbitrageProfitFormula;

impl Formula for ForexTriangularArbitrageProfitFormula {
    type Input = TriangularInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "forex_triangular_arbitrage_profit",
            category: "forex_ext",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rate", "rate", "rate", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.rate_a_to_b, "rate_a_to_b")?;
        senti_fee_validators::require_greater_than_zero(input.rate_b_to_c, "rate_b_to_c")?;
        senti_fee_validators::require_greater_than_zero(input.rate_c_to_a, "rate_c_to_a")?;
        senti_fee_validators::require_non_negative(input.size, "initial_size_a")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let final_size = input.size * input.rate_a_to_b * input.rate_b_to_c * input.rate_c_to_a;
        let profit = final_size - input.size;
        Ok(ValueOutput { value: round_2(profit) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Triangular arbitrage trade payoff from three currency cycles.",
            "Profit = Size * Rate_AB * Rate_BC * Rate_CA - Size",
            "FX arbitrage theory"
        )
        .with_step("Triangular Profit", "Final_Size - Size", format!("({} * {} * {} * {}) - {}", input.size, input.rate_a_to_b, input.rate_b_to_c, input.rate_c_to_a, input.size), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 21. Forex Implied Volatility Approx
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FxIvInput {
    pub option_price: f64,
    pub spot_rate: f64,
    pub days: f64,
}

pub struct ForexImpliedVolatilityApproxFormula;

impl Formula for ForexImpliedVolatilityApproxFormula {
    type Input = FxIvInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "forex_implied_volatility_approx",
            category: "forex_ext",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "rate", "count"],
            output_unit: "rate",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.spot_rate, "spot_rate")?;
        senti_fee_validators::require_greater_than_zero(input.days, "days")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // Brenner-Subrahmanyam implied volatility approximation formula:
        // Vol = (Option Price / Spot) * Sqrt(2 * pi / T)
        let t = input.days / 365.0;
        let pi = std::f64::consts::PI;
        let vol = (input.option_price / input.spot_rate) * (2.0 * pi / t).sqrt();
        Ok(ValueOutput { value: round_rate(vol) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Approximates exchange rate implied volatility from ATM option pricing.",
            "Approx IV = (Price / Spot) * Sqrt(2 * pi / T)",
            "Brenner-Subrahmanyam approximation"
        )
        .with_step("Approx Implied Volatility", "Brenner-Subrahmanyam formula", format!("Price={}, Spot={}, Term={}", input.option_price, input.spot_rate, input.days/365.0), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 22. Forex Covered Interest Arbitrage Profit
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CoveredArbitrageInput {
    pub principal_domestic: f64,
    pub spot_rate: f64, // domestic / foreign
    pub forward_rate: f64,
    pub interest_rate_domestic: f64,
    pub interest_rate_foreign: f64,
    pub days: f64,
}

pub struct ForexCoveredInterestArbitrageProfitFormula;

impl Formula for ForexCoveredInterestArbitrageProfitFormula {
    type Input = CoveredArbitrageInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "forex_covered_interest_arbitrage_profit",
            category: "forex_ext",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "rate", "rate", "rate", "rate", "count"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.spot_rate, "spot_rate")?;
        senti_fee_validators::require_greater_than_zero(input.forward_rate, "forward_rate")?;
        senti_fee_validators::require_non_negative(input.principal_domestic, "principal_domestic")?;
        senti_fee_validators::require_greater_than_zero(input.days, "days")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let t = input.days / 360.0;
        // Step 1: Convert domestic principal to foreign
        let principal_foreign = input.principal_domestic / input.spot_rate;
        // Step 2: Invest at foreign interest rate
        let final_foreign = principal_foreign * (1.0 + input.interest_rate_foreign * t);
        // Step 3: Sell forward to return to domestic
        let final_domestic_arbitrage = final_foreign * input.forward_rate;
        // Compare with investing domestically
        let final_domestic_local = input.principal_domestic * (1.0 + input.interest_rate_domestic * t);

        Ok(ValueOutput { value: round_2(final_domestic_arbitrage - final_domestic_local) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates potential covered interest arbitrage trade returns spread.",
            "Arbitrage Profit = Principal/Spot * (1 + r_f * t) * Fwd - Principal * (1 + r_d * t)",
            "International parity theory"
        )
        .with_step("Arbitrage Profit", "Foreign invest forward - Domestic invest", format!("{} - {}", round_2(input.principal_domestic/input.spot_rate * (1.0 + input.interest_rate_foreign * (input.days/360.0)) * input.forward_rate), round_2(input.principal_domestic * (1.0 + input.interest_rate_domestic * (input.days/360.0)))), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 23. Forex Uncovered Interest Parity Expected Change
// ────────────────────────────────────────────────────────

pub struct ForexUncoveredInterestParityExpectedChangeFormula;

impl Formula for ForexUncoveredInterestParityExpectedChangeFormula {
    type Input = HedgeRatioInput; // correlation = unused, volatility_domestic = domestic interest rate, volatility_foreign = foreign interest rate
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "forex_uncovered_interest_parity_expected_change",
            category: "forex_ext",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["unused", "rate", "rate"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        require_percentage(input.volatility_domestic, "interest_rate_domestic")?;
        require_percentage(input.volatility_foreign, "interest_rate_foreign")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let diff = input.volatility_domestic - input.volatility_foreign;
        Ok(ValueOutput { value: round_2(diff * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Expected spot rate change percentage under uncovered interest parity.",
            "Expected Change % = (Interest Domestic - Interest Foreign) * 100",
            "Uncovered Interest Rate Parity theory"
        )
        .with_step("Expected FX Change %", "r_d - r_f", format!("{} - {}", input.volatility_domestic, input.volatility_foreign), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 24. Forex Net Exposure
// ────────────────────────────────────────────────────────

pub struct ForexNetExposureFormula;

impl Formula for ForexNetExposureFormula {
    type Input = CrossRateInput; // base_to_currency_a = foreign_assets, base_to_currency_b = foreign_liabilities
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "forex_net_exposure",
            category: "forex_ext",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.base_to_currency_a, "foreign_assets")?;
        senti_fee_validators::require_non_negative(input.base_to_currency_b, "foreign_liabilities")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.base_to_currency_a - input.base_to_currency_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Net foreign currency balance sheet exposure subject to currency fluctuations.",
            "Net Exposure = Foreign Currency Assets - Foreign Currency Liabilities",
            "Corporate treasury exposure guidelines"
        )
        .with_step("Net Exposure", "Assets - Liabilities", format!("{} - {}", input.base_to_currency_a, input.base_to_currency_b), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 25. Forex Translation Gain / Loss
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TranslationInput {
    pub net_exposure: f64,
    pub initial_exchange_rate: f64,
    pub final_exchange_rate: f64,
}

pub struct ForexTranslationGainLossFormula;

impl Formula for ForexTranslationGainLossFormula {
    type Input = TranslationInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "forex_translation_gain_loss",
            category: "forex_ext",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "rate", "rate"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.initial_exchange_rate, "initial_exchange_rate")?;
        senti_fee_validators::require_greater_than_zero(input.final_exchange_rate, "final_exchange_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let change = input.final_exchange_rate - input.initial_exchange_rate;
        let gain_loss = input.net_exposure * change;
        Ok(ValueOutput { value: round_2(gain_loss) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates accounting translation gains/losses on foreign currency exposures.",
            "Translation Gain/Loss = Net Exposure * (Final Rate - Initial Rate)",
            "IFRS / IAS 21 standard guidelines"
        )
        .with_step("Translation Gain/Loss", "Exposure * Delta Rate", format!("{} * ({} - {})", input.net_exposure, input.final_exchange_rate, input.initial_exchange_rate), format!("{}", output.value))
    }
}
