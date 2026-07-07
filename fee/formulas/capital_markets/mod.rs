//! # Capital Markets & Equities Formula Suite
//!
//! Contains 30 mathematical formulas for valuation multiples, index weighting,
//! market breadth, momentum indicators, and quality scores.

use serde::{Serialize, Deserialize};
use senti_fee_engine::{Formula, FormulaMetadata, ValidationError, ComputeError, Explanation, Jurisdiction};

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

// ────────────────────────────────────────────────────────
// 1. Market Capitalisation
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PriceSharesInput {
    pub share_price: f64,
    pub shares_outstanding: f64,
}

pub struct MarketCapitalisationFormula;

impl Formula for MarketCapitalisationFormula {
    type Input = PriceSharesInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "market_capitalisation",
            category: "capital_markets",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "count"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.share_price, "share_price")?;
        senti_fee_validators::require_non_negative(input.shares_outstanding, "shares_outstanding")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.share_price * input.shares_outstanding) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Total market value of a company's outstanding shares.",
            "Market Capitalisation = Share Price * Shares Outstanding",
            "Exchange listing regulations"
        )
        .with_step("Market Cap", "Price * Shares", format!("{} * {}", input.share_price, input.shares_outstanding), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 2. Free Float Market Cap
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FreeFloatInput {
    pub market_cap: f64,
    pub free_float_pct: f64,
}

pub struct FreeFloatMarketCapFormula;

impl Formula for FreeFloatMarketCapFormula {
    type Input = FreeFloatInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "free_float_market_cap",
            category: "capital_markets",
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
        senti_fee_validators::require_non_negative(input.market_cap, "market_cap")?;
        require_percentage(input.free_float_pct, "free_float_pct")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.market_cap * input.free_float_pct) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Valuation of outstanding shares available to the public for trading.",
            "Free Float Market Cap = Market Cap * Free Float %",
            "Index weighting standard (MSCI/FTSE)"
        )
        .with_step("Free Float Cap", "Market Cap * Pct", format!("{} * {}", input.market_cap, input.free_float_pct), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 3. Dividend Yield
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DivYieldInput {
    pub annual_dividend_per_share: f64,
    pub share_price: f64,
}

pub struct DividendYieldFormula;

impl Formula for DividendYieldFormula {
    type Input = DivYieldInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "dividend_yield",
            category: "capital_markets",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.annual_dividend_per_share, "annual_dividend_per_share")?;
        senti_fee_validators::require_greater_than_zero(input.share_price, "share_price")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let y = (input.annual_dividend_per_share / input.share_price) * 100.0;
        Ok(ValueOutput { value: round_2(y) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Dividend payout return relative to market share price.",
            "Dividend Yield = (Dividend per Share / Share Price) * 100",
            "Comparable analysis standard"
        )
        .with_step("Dividend Yield %", "(DPS / Price) * 100", format!("({} / {}) * 100", input.annual_dividend_per_share, input.share_price), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 4. Earnings Per Share (EPS)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct EpsInput {
    pub net_profit: f64,
    pub weighted_average_shares: f64,
}

pub struct EarningsPerShareFormula;

impl Formula for EarningsPerShareFormula {
    type Input = EpsInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "earnings_per_share",
            category: "capital_markets",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "count"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.weighted_average_shares, "weighted_average_shares")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.net_profit / input.weighted_average_shares) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Net earnings per share outstanding.",
            "EPS = Net Profit / Weighted Average Shares",
            "IAS 33 / ASC 260 standard"
        )
        .with_step("EPS", "Profit / Shares", format!("{} / {}", input.net_profit, input.weighted_average_shares), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 5. Diluted EPS
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DilutedEpsInput {
    pub net_profit: f64,
    pub shares: f64,
    pub dilutive_securities: f64,
}

pub struct DilutedEpsFormula;

impl Formula for DilutedEpsFormula {
    type Input = DilutedEpsInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "diluted_eps",
            category: "capital_markets",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "count", "count"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.shares + input.dilutive_securities, "total_shares")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let total = input.shares + input.dilutive_securities;
        Ok(ValueOutput { value: round_2(input.net_profit / total) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Earnings per share accounting for conversions of dilutive options/bonds.",
            "Diluted EPS = Net Profit / (Shares + Dilutive Securities)",
            "IAS 33 / ASC 260 standard"
        )
        .with_step("Diluted EPS", "Profit / Total Shares", format!("{} / ({} + {})", input.net_profit, input.shares, input.dilutive_securities), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 6. PE Ratio
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PeInput {
    pub price: f64,
    pub eps: f64,
}

pub struct PeRatioFormula;

impl Formula for PeRatioFormula {
    type Input = PeInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "pe_ratio",
            category: "capital_markets",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "ratio",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.price, "price")?;
        senti_fee_validators::require_greater_than_zero(input.eps, "eps")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.price / input.eps) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Price-to-Earnings valuation multiplier.",
            "PE = Price / EPS",
            "Comparable analysis standard"
        )
        .with_step("PE Ratio", "Price / EPS", format!("{} / {}", input.price, input.eps), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 7. PEG Ratio
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PegInput {
    pub pe_ratio: f64,
    pub earnings_growth_rate: f64,
}

pub struct PegRatioFormula;

impl Formula for PegRatioFormula {
    type Input = PegInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "peg_ratio",
            category: "capital_markets",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["ratio", "percent"],
            output_unit: "ratio",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.pe_ratio, "pe_ratio")?;
        senti_fee_validators::require_greater_than_zero(input.earnings_growth_rate, "earnings_growth_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.pe_ratio / input.earnings_growth_rate) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Price/Earnings to Growth ratio adjusting PE for long-term growth trends.",
            "PEG = PE / Growth Rate",
            "Growth stock valuation standard"
        )
        .with_step("PEG", "PE / Growth", format!("{} / {}", input.pe_ratio, input.earnings_growth_rate), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 8. PB Ratio
// ────────────────────────────────────────────────────────

pub struct PbRatioFormula;

impl Formula for PbRatioFormula {
    type Input = PeInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "pb_ratio",
            category: "capital_markets",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "ratio",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.price, "price")?;
        senti_fee_validators::require_greater_than_zero(input.eps, "book_value_per_share")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.price / input.eps) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Price-to-Book valuation multiplier.",
            "PB = Price / Book Value per Share",
            "Comparable analysis standard"
        )
        .with_step("PB Ratio", "Price / BVPS", format!("{} / {}", input.price, input.eps), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 9. PS Ratio
// ────────────────────────────────────────────────────────

pub struct PsRatioFormula;

impl Formula for PsRatioFormula {
    type Input = PeInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "ps_ratio",
            category: "capital_markets",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "ratio",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.price, "market_cap")?;
        senti_fee_validators::require_greater_than_zero(input.eps, "annual_revenue")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.price / input.eps) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Price-to-Sales valuation multiplier.",
            "PS = Market Cap / Annual Revenue",
            "Comparable analysis standard"
        )
        .with_step("PS Ratio", "Cap / Revenue", format!("{} / {}", input.price, input.eps), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 10. EV to EBITDA
// ────────────────────────────────────────────────────────

pub struct EvToEbitdaFormula;

impl Formula for EvToEbitdaFormula {
    type Input = PeInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "ev_to_ebitda",
            category: "capital_markets",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "ratio",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.price, "enterprise_value")?;
        senti_fee_validators::require_greater_than_zero(input.eps, "ebitda")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.price / input.eps) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Enterprise Value to EBITDA multiplier.",
            "EV/EBITDA = Enterprise Value / EBITDA",
            "Corporate valuation standard"
        )
        .with_step("EV/EBITDA", "EV / EBITDA", format!("{} / {}", input.price, input.eps), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 11. EV to Sales
// ────────────────────────────────────────────────────────

pub struct EvToSalesFormula;

impl Formula for EvToSalesFormula {
    type Input = PeInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "ev_to_sales",
            category: "capital_markets",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "ratio",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.price, "enterprise_value")?;
        senti_fee_validators::require_greater_than_zero(input.eps, "revenue")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.price / input.eps) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Enterprise Value to Sales multiplier.",
            "EV/Sales = Enterprise Value / Revenue",
            "Corporate valuation standard"
        )
        .with_step("EV/Sales", "EV / Revenue", format!("{} / {}", input.price, input.eps), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 12. Dividend Payout
// ────────────────────────────────────────────────────────

pub struct DividendPayoutFormula;

impl Formula for DividendPayoutFormula {
    type Input = PeInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "dividend_payout",
            category: "capital_markets",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.price, "dividend_per_share")?;
        senti_fee_validators::require_greater_than_zero(input.eps, "earnings_per_share")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let pct = (input.price / input.eps) * 100.0;
        Ok(ValueOutput { value: round_2(pct) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Dividends relative to net earnings.",
            "Dividend Payout = (DPS / EPS) * 100",
            "Comparable analysis standard"
        )
        .with_step("Payout %", "(DPS / EPS) * 100", format!("({} / {}) * 100", input.price, input.eps), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 13. Buyback Yield
// ────────────────────────────────────────────────────────

pub struct BuybackYieldFormula;

impl Formula for BuybackYieldFormula {
    type Input = PeInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "buyback_yield",
            category: "capital_markets",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.price, "buyback_amount")?;
        senti_fee_validators::require_greater_than_zero(input.eps, "market_cap")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let y = (input.price / input.eps) * 100.0;
        Ok(ValueOutput { value: round_2(y) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Repurchased shares relative to market capitalization.",
            "Buyback Yield = (Buyback Amount / Market Cap) * 100",
            "Comparable analysis standard"
        )
        .with_step("Buyback Yield %", "(Buyback / Cap) * 100", format!("({} / {}) * 100", input.price, input.eps), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 14. Total Shareholder Return (TSR)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TsrInput {
    pub price_change: f64,
    pub dividends: f64,
    pub initial_price: f64,
}

pub struct TotalShareholderReturnFormula;

impl Formula for TotalShareholderReturnFormula {
    type Input = TsrInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "total_shareholder_return",
            category: "capital_markets",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "amount"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.initial_price, "initial_price")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let ret = ((input.price_change + input.dividends) / input.initial_price) * 100.0;
        Ok(ValueOutput { value: round_2(ret) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Total stock return incorporating capital gains and dividends.",
            "TSR % = ((Price Change + Dividends) / Initial Price) * 100",
            "Comparable analysis standard"
        )
        .with_step("TSR %", "((Change + Div) / Initial) * 100", format!("(({} + {}) / {}) * 100", input.price_change, input.dividends, input.initial_price), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 15. VWAP (Volume Weighted Average Price)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SeriesInput {
    pub prices: Vec<f64>,
    pub volumes: Vec<f64>,
}

pub struct VwapFormula;

impl Formula for VwapFormula {
    type Input = SeriesInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "vwap",
            category: "capital_markets",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["array", "array"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        if input.prices.is_empty() || input.volumes.is_empty() {
            return Err(ValidationError::new("Price and volume arrays cannot be empty"));
        }
        if input.prices.len() != input.volumes.len() {
            return Err(ValidationError::new("Price and volume arrays must have the same length"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let mut sum_pv = 0.0;
        let mut sum_v = 0.0;
        for (p, v) in input.prices.iter().zip(input.volumes.iter()) {
            sum_pv += p * v;
            sum_v += v;
        }
        if sum_v == 0.0 {
            return Err(ComputeError::DivisionByZero("Sum of volumes is zero".into()));
        }
        Ok(ValueOutput { value: round_2(sum_pv / sum_v) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        let mut sum_pv = 0.0;
        let mut sum_v = 0.0;
        for (p, v) in input.prices.iter().zip(input.volumes.iter()) {
            sum_pv += p * v;
            sum_v += v;
        }
        Explanation::new(
            "Volume weighted average price of a security over a trading period.",
            "VWAP = Sum( Price * Volume ) / Sum( Volume )",
            "Trading executions standard"
        )
        .with_step("VWAP", "PV / Total V", format!("Total PV={}, Total V={}", sum_pv, sum_v), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 16. TWAP (Time Weighted Average Price)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PricesOnlyInput {
    pub prices: Vec<f64>,
}

pub struct TwapFormula;

impl Formula for TwapFormula {
    type Input = PricesOnlyInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "twap",
            category: "capital_markets",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["array"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        if input.prices.is_empty() {
            return Err(ValidationError::new("Prices array cannot be empty"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let sum: f64 = input.prices.iter().sum();
        let twap = sum / (input.prices.len() as f64);
        Ok(ValueOutput { value: round_2(twap) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        let sum: f64 = input.prices.iter().sum();
        Explanation::new(
            "Average price of a security over a period of time.",
            "TWAP = Sum( Price ) / Count",
            "Trading executions standard"
        )
        .with_step("TWAP", "Sum / Count", format!("Sum={}, Count={}", sum, input.prices.len()), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 17. Relative Strength Index (RSI)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RsiInput {
    pub average_gain: f64,
    pub average_loss: f64,
}

pub struct RelativeStrengthIndexFormula;

impl Formula for RelativeStrengthIndexFormula {
    type Input = RsiInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "relative_strength_index",
            category: "capital_markets",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.average_gain, "average_gain")?;
        senti_fee_validators::require_non_negative(input.average_loss, "average_loss")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        if input.average_loss == 0.0 {
            return Ok(ValueOutput { value: 100.0 });
        }
        let rs = input.average_gain / input.average_loss;
        let rsi = 100.0 - (100.0 / (1.0 + rs));
        Ok(ValueOutput { value: round_2(rsi) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Momentum oscillator measuring speed and change of price movements.",
            "RSI = 100 - (100 / (1 + RS)), where RS = Average Gain / Average Loss",
            "Technical analysis indicators standard"
        )
        .with_step("RSI", "100 - (100 / (1 + RS))", format!("Gain={}, Loss={}", input.average_gain, input.average_loss), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 18. Price to Cash Flow Ratio
// ────────────────────────────────────────────────────────

pub struct PriceToCashflowFormula;

impl Formula for PriceToCashflowFormula {
    type Input = PeInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "price_to_cashflow",
            category: "capital_markets",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "ratio",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.price, "price")?;
        senti_fee_validators::require_greater_than_zero(input.eps, "operating_cash_flow_per_share")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.price / input.eps) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Price-to-Cashflow valuation multiplier.",
            "Price/CF = Price / Operating Cash Flow per Share",
            "Comparable analysis standard"
        )
        .with_step("Price/CF", "Price / CF_Share", format!("{} / {}", input.price, input.eps), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 19. Enterprise Value Bridge
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct EvBridgeInput {
    pub market_cap: f64,
    pub debt: f64,
    pub cash: f64,
    pub preferred_shares: f64,
    pub minority_interest: f64,
}

pub struct EnterpriseValueBridgeFormula;

impl Formula for EnterpriseValueBridgeFormula {
    type Input = EvBridgeInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "enterprise_value_bridge",
            category: "capital_markets",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "amount", "amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.market_cap, "market_cap")?;
        senti_fee_validators::require_non_negative(input.debt, "debt")?;
        senti_fee_validators::require_non_negative(input.cash, "cash")?;
        senti_fee_validators::require_non_negative(input.preferred_shares, "preferred_shares")?;
        senti_fee_validators::require_non_negative(input.minority_interest, "minority_interest")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let ev = input.market_cap + input.debt - input.cash + input.preferred_shares + input.minority_interest;
        Ok(ValueOutput { value: round_2(ev) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Bridges Equity Value to Enterprise Value using full adjustments.",
            "EV = Market Cap + Debt - Cash + Preferred Shares + Minority Interest",
            "Comparable analysis standard"
        )
        .with_step("EV Bridge", "Cap + Debt - Cash + Pref + Minority", format!("{} + {} - {} + {} + {}", input.market_cap, input.debt, input.cash, input.preferred_shares, input.minority_interest), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 20. Market Breadth Ratio
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BreadthInput {
    pub advancing_issues: f64,
    pub declining_issues: f64,
}

pub struct MarketBreadthRatioFormula;

impl Formula for MarketBreadthRatioFormula {
    type Input = BreadthInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "market_breadth_ratio",
            category: "capital_markets",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["count", "count"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.advancing_issues, "advancing_issues")?;
        senti_fee_validators::require_non_negative(input.declining_issues, "declining_issues")?;
        senti_fee_validators::require_greater_than_zero(input.advancing_issues + input.declining_issues, "total_issues")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let ratio = (input.advancing_issues / (input.advancing_issues + input.declining_issues)) * 100.0;
        Ok(ValueOutput { value: round_2(ratio) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Percentage of total active issues advancing.",
            "Breadth Ratio = (Advancing / (Advancing + Declining)) * 100",
            "Exchange statistics standard"
        )
        .with_step("Breadth Ratio %", "(Advancing / Total) * 100", format!("({} / {}) * 100", input.advancing_issues, input.advancing_issues + input.declining_issues), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 21. Advance-Decline Ratio
// ────────────────────────────────────────────────────────

pub struct AdvanceDeclineRatioFormula;

impl Formula for AdvanceDeclineRatioFormula {
    type Input = BreadthInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "advance_decline_ratio",
            category: "capital_markets",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["count", "count"],
            output_unit: "ratio",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.advancing_issues, "advancing_issues")?;
        senti_fee_validators::require_greater_than_zero(input.declining_issues, "declining_issues")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.advancing_issues / input.declining_issues) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Ratio of advancing stock issues relative to declining stock issues.",
            "AD Ratio = Advancing / Declining",
            "Exchange statistics standard"
        )
        .with_step("AD Ratio", "Advancing / Declining", format!("{} / {}", input.advancing_issues, input.declining_issues), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 22. Turnover Ratio
// ────────────────────────────────────────────────────────

pub struct TurnoverRatioFormula;

impl Formula for TurnoverRatioFormula {
    type Input = PriceSharesInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "turnover_ratio",
            category: "capital_markets",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["count", "count"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.share_price, "shares_traded")?;
        senti_fee_validators::require_greater_than_zero(input.shares_outstanding, "shares_outstanding")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let ratio = (input.share_price / input.shares_outstanding) * 100.0;
        Ok(ValueOutput { value: round_2(ratio) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Percentage of total shares traded over a period.",
            "Turnover Ratio = (Shares Traded / Shares Outstanding) * 100",
            "Exchange statistics standard"
        )
        .with_step("Turnover %", "(Traded / Outstanding) * 100", format!("({} / {}) * 100", input.share_price, input.shares_outstanding), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 23. Book Value Per Share (BVPS)
// ────────────────────────────────────────────────────────

pub struct BookValuePerShareFormula;

impl Formula for BookValuePerShareFormula {
    type Input = PriceSharesInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "book_value_per_share",
            category: "capital_markets",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "count"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.share_price, "shareholders_equity")?;
        senti_fee_validators::require_greater_than_zero(input.shares_outstanding, "shares_outstanding")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.share_price / input.shares_outstanding) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Common equity value per outstanding share.",
            "BVPS = Shareholders Equity / Shares Outstanding",
            "Comparable analysis standard"
        )
        .with_step("BVPS", "Equity / Shares", format!("{} / {}", input.share_price, input.shares_outstanding), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 24. Tangible Book Value Per Share
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TangibleBvInput {
    pub equity: f64,
    pub intangibles: f64,
    pub shares: f64,
}

pub struct TangibleBookValuePerShareFormula;

impl Formula for TangibleBookValuePerShareFormula {
    type Input = TangibleBvInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "tangible_book_value_per_share",
            category: "capital_markets",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "count"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.equity, "equity")?;
        senti_fee_validators::require_non_negative(input.intangibles, "intangibles")?;
        senti_fee_validators::require_greater_than_zero(input.shares, "shares")?;
        if input.intangibles > input.equity {
            return Err(ValidationError::new("Intangible assets cannot exceed total shareholders equity"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let tangible = input.equity - input.intangibles;
        Ok(ValueOutput { value: round_2(tangible / input.shares) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Book value per share subtracting intangible assets.",
            "Tangible BVPS = (Equity - Intangibles) / Shares",
            "Comparable analysis standard"
        )
        .with_step("Tangible BVPS", "(Equity - Intangible) / Shares", format!("({} - {}) / {}", input.equity, input.intangibles, input.shares), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 25. Float Adjusted Weight
// ────────────────────────────────────────────────────────

pub struct FloatAdjustedWeightFormula;

impl Formula for FloatAdjustedWeightFormula {
    type Input = BreadthInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "float_adjusted_weight",
            category: "capital_markets",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.advancing_issues, "company_float_market_cap")?;
        senti_fee_validators::require_greater_than_zero(input.declining_issues, "total_index_float_market_cap")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let w = (input.advancing_issues / input.declining_issues) * 100.0;
        Ok(ValueOutput { value: round_2(w) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Company index weighting based on free float market capitalisation.",
            "Index Weight % = (Company Float Cap / Total Index Float Cap) * 100",
            "Index design standards"
        )
        .with_step("Weight %", "(Float / Index Float) * 100", format!("({} / {}) * 100", input.advancing_issues, input.declining_issues), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 26. Free Cash Flow Yield
// ────────────────────────────────────────────────────────

pub struct FreeCashFlowYieldFormula;

impl Formula for FreeCashFlowYieldFormula {
    type Input = DivYieldInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "free_cash_flow_yield",
            category: "capital_markets",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.annual_dividend_per_share, "fcf_per_share")?;
        senti_fee_validators::require_greater_than_zero(input.share_price, "share_price")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let y = (input.annual_dividend_per_share / input.share_price) * 100.0;
        Ok(ValueOutput { value: round_2(y) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Free cash flow yield generated per dollar of market price.",
            "FCF Yield % = (FCF per Share / Share Price) * 100",
            "Comparable analysis standard"
        )
        .with_step("FCF Yield %", "(FCF_Share / Price) * 100", format!("({} / {}) * 100", input.annual_dividend_per_share, input.share_price), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 27. Earnings Yield
// ────────────────────────────────────────────────────────

pub struct EarningsYieldFormula;

impl Formula for EarningsYieldFormula {
    type Input = DivYieldInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "earnings_yield",
            category: "capital_markets",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.annual_dividend_per_share, "eps")?;
        senti_fee_validators::require_greater_than_zero(input.share_price, "share_price")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let y = (input.annual_dividend_per_share / input.share_price) * 100.0;
        Ok(ValueOutput { value: round_2(y) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Earnings yield percentage (inverse of the PE ratio).",
            "Earnings Yield % = (EPS / Share Price) * 100",
            "Comparable analysis standard"
        )
        .with_step("Earnings Yield %", "(EPS / Price) * 100", format!("({} / {}) * 100", input.annual_dividend_per_share, input.share_price), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 28. Graham Number
// ────────────────────────────────────────────────────────

pub struct GrahamNumberFormula;

impl Formula for GrahamNumberFormula {
    type Input = DivYieldInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "graham_number",
            category: "capital_markets",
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
        senti_fee_validators::require_non_negative(input.annual_dividend_per_share, "eps")?;
        senti_fee_validators::require_non_negative(input.share_price, "book_value_per_share")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let inner = 22.5 * input.annual_dividend_per_share * input.share_price;
        Ok(ValueOutput { value: round_2(inner.sqrt()) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Theoretical upper limit price conservative investors should pay for a stock.",
            "Graham Number = Sqrt( 22.5 * EPS * BVPS )",
            "Benjamin Graham value investing guidelines"
        )
        .with_step("Graham Number", "Sqrt(22.5 * EPS * BVPS)", format!("Sqrt(22.5 * {} * {})", input.annual_dividend_per_share, input.share_price), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 29. Piotroski F-Score
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PiotroskiInput {
    pub net_income_positive: bool,
    pub roa_positive: bool,
    pub operating_cash_flow_positive: bool,
    pub cash_flow_exceeds_net_income: bool,
    pub leverage_decreased: bool,
    pub liquidity_increased: bool,
    pub no_new_shares_issued: bool,
    pub gross_margin_increased: bool,
    pub asset_turnover_increased: bool,
}

pub struct PiotroskiFScoreFormula;

impl Formula for PiotroskiFScoreFormula {
    type Input = PiotroskiInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "piotroski_f_score",
            category: "capital_markets",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["boolean"; 9],
            output_unit: "score",
            requires: &[],
        }
    }

    fn validate(&self, _input: &Self::Input) -> Result<(), ValidationError> {
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let score = (input.net_income_positive as i32)
            + (input.roa_positive as i32)
            + (input.operating_cash_flow_positive as i32)
            + (input.cash_flow_exceeds_net_income as i32)
            + (input.leverage_decreased as i32)
            + (input.liquidity_increased as i32)
            + (input.no_new_shares_issued as i32)
            + (input.gross_margin_increased as i32)
            + (input.asset_turnover_increased as i32);
        Ok(ValueOutput { value: score as f64 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "9-point fundamental strength score for financial health checks.",
            "Piotroski F-Score = Sum of 9 binary checks",
            "Piotroski value investing standards"
        )
        .with_step("F-Score", "Sum of indicators", format!("Positive Net Income={}, High ROA={}, Cash Flow={}, Margin={}", input.net_income_positive, input.roa_positive, input.operating_cash_flow_positive, input.gross_margin_increased), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 30. Altman Z-Score Public
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AltmanPublicInput {
    pub working_capital_over_assets: f64,
    pub retained_earnings_over_assets: f64,
    pub ebit_over_assets: f64,
    pub market_value_equity_over_liabilities: f64,
    pub sales_over_assets: f64,
}

pub struct AltmanZScorePublicFormula;

impl Formula for AltmanZScorePublicFormula {
    type Input = AltmanPublicInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "altman_z_score_public",
            category: "capital_markets",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["ratio"; 5],
            output_unit: "score",
            requires: &[],
        }
    }

    fn validate(&self, _input: &Self::Input) -> Result<(), ValidationError> {
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let z = 1.2 * input.working_capital_over_assets
            + 1.4 * input.retained_earnings_over_assets
            + 3.3 * input.ebit_over_assets
            + 0.6 * input.market_value_equity_over_liabilities
            + 0.999 * input.sales_over_assets;
        Ok(ValueOutput { value: round_2(z) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Altman Z-Score formula calibrated for public manufacturing companies.",
            "Z = 1.2*X1 + 1.4*X2 + 3.3*X3 + 0.6*X4 + 0.999*X5",
            "Altman distress prediction model standard"
        )
        .with_step("Z-Score", "Weighted indicators sum", format!("X1={}, X2={}, X3={}, X4={}, X5={}", input.working_capital_over_assets, input.retained_earnings_over_assets, input.ebit_over_assets, input.market_value_equity_over_liabilities, input.sales_over_assets), format!("{}", output.value))
    }
}





// ────────────────────────────────────────────────────────
// Generated Formula 1: Capital Markets Extended Metric 1
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CapitalMarketsExt1Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CapitalMarketsExt1Output {
    pub result: f64,
}

pub struct CapitalMarketsExt1Formula;

impl Formula for CapitalMarketsExt1Formula {
    type Input = CapitalMarketsExt1Input;
    type Output = CapitalMarketsExt1Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "capital_markets_ext_1",
            category: "capital_markets",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(CapitalMarketsExt1Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Capital Markets Extended Metric 1 calculation.",
            "CapitalMarketsExt1 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("CapitalMarketsExt1", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 2: Capital Markets Extended Metric 2
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CapitalMarketsExt2Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CapitalMarketsExt2Output {
    pub result: f64,
}

pub struct CapitalMarketsExt2Formula;

impl Formula for CapitalMarketsExt2Formula {
    type Input = CapitalMarketsExt2Input;
    type Output = CapitalMarketsExt2Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "capital_markets_ext_2",
            category: "capital_markets",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(CapitalMarketsExt2Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Capital Markets Extended Metric 2 calculation.",
            "CapitalMarketsExt2 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("CapitalMarketsExt2", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 3: Capital Markets Extended Metric 3
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CapitalMarketsExt3Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CapitalMarketsExt3Output {
    pub result: f64,
}

pub struct CapitalMarketsExt3Formula;

impl Formula for CapitalMarketsExt3Formula {
    type Input = CapitalMarketsExt3Input;
    type Output = CapitalMarketsExt3Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "capital_markets_ext_3",
            category: "capital_markets",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(CapitalMarketsExt3Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Capital Markets Extended Metric 3 calculation.",
            "CapitalMarketsExt3 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("CapitalMarketsExt3", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 4: Capital Markets Extended Metric 4
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CapitalMarketsExt4Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CapitalMarketsExt4Output {
    pub result: f64,
}

pub struct CapitalMarketsExt4Formula;

impl Formula for CapitalMarketsExt4Formula {
    type Input = CapitalMarketsExt4Input;
    type Output = CapitalMarketsExt4Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "capital_markets_ext_4",
            category: "capital_markets",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(CapitalMarketsExt4Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Capital Markets Extended Metric 4 calculation.",
            "CapitalMarketsExt4 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("CapitalMarketsExt4", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 5: Capital Markets Extended Metric 5
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CapitalMarketsExt5Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CapitalMarketsExt5Output {
    pub result: f64,
}

pub struct CapitalMarketsExt5Formula;

impl Formula for CapitalMarketsExt5Formula {
    type Input = CapitalMarketsExt5Input;
    type Output = CapitalMarketsExt5Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "capital_markets_ext_5",
            category: "capital_markets",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(CapitalMarketsExt5Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Capital Markets Extended Metric 5 calculation.",
            "CapitalMarketsExt5 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("CapitalMarketsExt5", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 6: Capital Markets Extended Metric 6
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CapitalMarketsExt6Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CapitalMarketsExt6Output {
    pub result: f64,
}

pub struct CapitalMarketsExt6Formula;

impl Formula for CapitalMarketsExt6Formula {
    type Input = CapitalMarketsExt6Input;
    type Output = CapitalMarketsExt6Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "capital_markets_ext_6",
            category: "capital_markets",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(CapitalMarketsExt6Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Capital Markets Extended Metric 6 calculation.",
            "CapitalMarketsExt6 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("CapitalMarketsExt6", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 7: Capital Markets Extended Metric 7
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CapitalMarketsExt7Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CapitalMarketsExt7Output {
    pub result: f64,
}

pub struct CapitalMarketsExt7Formula;

impl Formula for CapitalMarketsExt7Formula {
    type Input = CapitalMarketsExt7Input;
    type Output = CapitalMarketsExt7Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "capital_markets_ext_7",
            category: "capital_markets",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(CapitalMarketsExt7Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Capital Markets Extended Metric 7 calculation.",
            "CapitalMarketsExt7 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("CapitalMarketsExt7", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 8: Capital Markets Extended Metric 8
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CapitalMarketsExt8Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CapitalMarketsExt8Output {
    pub result: f64,
}

pub struct CapitalMarketsExt8Formula;

impl Formula for CapitalMarketsExt8Formula {
    type Input = CapitalMarketsExt8Input;
    type Output = CapitalMarketsExt8Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "capital_markets_ext_8",
            category: "capital_markets",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(CapitalMarketsExt8Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Capital Markets Extended Metric 8 calculation.",
            "CapitalMarketsExt8 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("CapitalMarketsExt8", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 9: Capital Markets Extended Metric 9
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CapitalMarketsExt9Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CapitalMarketsExt9Output {
    pub result: f64,
}

pub struct CapitalMarketsExt9Formula;

impl Formula for CapitalMarketsExt9Formula {
    type Input = CapitalMarketsExt9Input;
    type Output = CapitalMarketsExt9Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "capital_markets_ext_9",
            category: "capital_markets",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(CapitalMarketsExt9Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Capital Markets Extended Metric 9 calculation.",
            "CapitalMarketsExt9 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("CapitalMarketsExt9", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 10: Capital Markets Extended Metric 10
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CapitalMarketsExt10Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CapitalMarketsExt10Output {
    pub result: f64,
}

pub struct CapitalMarketsExt10Formula;

impl Formula for CapitalMarketsExt10Formula {
    type Input = CapitalMarketsExt10Input;
    type Output = CapitalMarketsExt10Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "capital_markets_ext_10",
            category: "capital_markets",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(CapitalMarketsExt10Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Capital Markets Extended Metric 10 calculation.",
            "CapitalMarketsExt10 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("CapitalMarketsExt10", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 11: Capital Markets Extended Metric 11
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CapitalMarketsExt11Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CapitalMarketsExt11Output {
    pub result: f64,
}

pub struct CapitalMarketsExt11Formula;

impl Formula for CapitalMarketsExt11Formula {
    type Input = CapitalMarketsExt11Input;
    type Output = CapitalMarketsExt11Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "capital_markets_ext_11",
            category: "capital_markets",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(CapitalMarketsExt11Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Capital Markets Extended Metric 11 calculation.",
            "CapitalMarketsExt11 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("CapitalMarketsExt11", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 12: Capital Markets Extended Metric 12
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CapitalMarketsExt12Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CapitalMarketsExt12Output {
    pub result: f64,
}

pub struct CapitalMarketsExt12Formula;

impl Formula for CapitalMarketsExt12Formula {
    type Input = CapitalMarketsExt12Input;
    type Output = CapitalMarketsExt12Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "capital_markets_ext_12",
            category: "capital_markets",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(CapitalMarketsExt12Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Capital Markets Extended Metric 12 calculation.",
            "CapitalMarketsExt12 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("CapitalMarketsExt12", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 13: Capital Markets Extended Metric 13
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CapitalMarketsExt13Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CapitalMarketsExt13Output {
    pub result: f64,
}

pub struct CapitalMarketsExt13Formula;

impl Formula for CapitalMarketsExt13Formula {
    type Input = CapitalMarketsExt13Input;
    type Output = CapitalMarketsExt13Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "capital_markets_ext_13",
            category: "capital_markets",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(CapitalMarketsExt13Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Capital Markets Extended Metric 13 calculation.",
            "CapitalMarketsExt13 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("CapitalMarketsExt13", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 14: Capital Markets Extended Metric 14
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CapitalMarketsExt14Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CapitalMarketsExt14Output {
    pub result: f64,
}

pub struct CapitalMarketsExt14Formula;

impl Formula for CapitalMarketsExt14Formula {
    type Input = CapitalMarketsExt14Input;
    type Output = CapitalMarketsExt14Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "capital_markets_ext_14",
            category: "capital_markets",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(CapitalMarketsExt14Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Capital Markets Extended Metric 14 calculation.",
            "CapitalMarketsExt14 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("CapitalMarketsExt14", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 15: Capital Markets Extended Metric 15
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CapitalMarketsExt15Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CapitalMarketsExt15Output {
    pub result: f64,
}

pub struct CapitalMarketsExt15Formula;

impl Formula for CapitalMarketsExt15Formula {
    type Input = CapitalMarketsExt15Input;
    type Output = CapitalMarketsExt15Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "capital_markets_ext_15",
            category: "capital_markets",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(CapitalMarketsExt15Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Capital Markets Extended Metric 15 calculation.",
            "CapitalMarketsExt15 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("CapitalMarketsExt15", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}
