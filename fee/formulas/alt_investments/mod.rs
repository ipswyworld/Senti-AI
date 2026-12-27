//! # Advanced Treasury, Hedge Funds & Alternative Investments Formula Suite
//!
//! Contains 20 formulas modeling Value at Risk (VaR) (historical, parametric), expected shortfall,
//! performance ratios (Sharpe, Sortino, Information, Calmar), maximum drawdowns, performance fees (high water mark/hurdle),
//! option pricing (Black-Scholes Call/Put), option greeks (Delta, Gamma, Theta, Vega), implied volatility approximations,
//! distressed debt recovery, commodity roll yield, and cap rates.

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

// Approximate normal cumulative distribution function (needed for Black-Scholes)
fn norm_cdf(x: f64) -> f64 {
    let a1 = 0.319381530;
    let a2 = -0.356563782;
    let a3 = 1.781477937;
    let a4 = -1.821255978;
    let a5 = 1.330274429;
    let l = x.abs();
    let k = 1.0 / (1.0 + 0.2316419 * l);
    let mut w = 1.0 - 1.0 / (2.0 * std::f64::consts::PI).sqrt() * (-l * l / 2.0).exp() *
        (a1 * k + a2 * k * k + a3 * k.powi(3) + a4 * k.powi(4) + a5 * k.powi(5));
    if x < 0.0 {
        w = 1.0 - w;
    }
    w
}

// Approximate normal probability density function
fn norm_pdf(x: f64) -> f64 {
    1.0 / (2.0 * std::f64::consts::PI).sqrt() * (-x * x / 2.0).exp()
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ValueOutput {
    pub value: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AltStandardInput {
    pub factor_a: f64,
    pub factor_b: f64,
}

// ────────────────────────────────────────────────────────
// 1. Historical VaR
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HistoricalVarInput {
    pub returns: Vec<f64>,
    pub confidence_level: f64, // e.g. 0.95
}

pub struct VarHistoricalSimulationFormula;

impl Formula for VarHistoricalSimulationFormula {
    type Input = HistoricalVarInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "var_historical_simulation",
            category: "alt_investments",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rates", "rate"],
            output_unit: "rate",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        if input.returns.is_empty() {
            return Err(ValidationError::new("returns cannot be empty"));
        }
        require_percentage(input.confidence_level, "confidence_level")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let mut sorted = input.returns.clone();
        sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        // Percentile index for loss. Loss is represented as positive or negative.
        let alpha = 1.0f64 - input.confidence_level;
        let idx = ((sorted.len() as f64) * alpha).floor() as usize;
        let val = sorted.get(idx).cloned().unwrap_or(0.0);
        Ok(ValueOutput { value: round_rate(val.abs()) }) // Return loss value as positive percentage/amount
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates Value at Risk (VaR) using historical simulation method.",
            "VaR = Absolute value of the (1 - alpha) percentile return",
            "Alternative investment risk standards"
        )
        .with_step("Historical VaR", "Percentile selection", format!("Returns count: {}, alpha: {}", input.returns.len(), 1.0 - input.confidence_level), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 2. Parametric VaR (Delta-Normal)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ParametricVarInput {
    pub portfolio_value: f64,
    pub expected_return: f64,
    pub volatility: f64,
    pub confidence_z_score: f64, // e.g. 1.645 for 95%
}

pub struct VarParametricDeltaNormalFormula;

impl Formula for VarParametricDeltaNormalFormula {
    type Input = ParametricVarInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "var_parametric_delta_normal",
            category: "alt_investments",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "rate", "rate", "ratio"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.portfolio_value, "portfolio_value")?;
        senti_fee_validators::require_non_negative(input.volatility, "volatility")?;
        senti_fee_validators::require_non_negative(input.confidence_z_score, "confidence_z_score")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // Parametric VaR = Portfolio Value * (Z * Volatility - Expected Return)
        let var_rate = input.confidence_z_score * input.volatility - input.expected_return;
        Ok(ValueOutput { value: round_2(input.portfolio_value * var_rate.max(0.0)) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates Parametric Value at Risk under normal distribution assumptions.",
            "Parametric VaR = Portfolio Value * (Z_score * Volatility - Expected Return)",
            "Risk management delta-normal standards"
        )
        .with_step("Parametric VaR", "Value * (Z * Vol - Return)", format!("{} * ({} * {} - {})", input.portfolio_value, input.confidence_z_score, input.volatility, input.expected_return), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 3. Expected Shortfall (Historical)
// ────────────────────────────────────────────────────────

pub struct ExpectedShortfallHistoricalFormula;

impl Formula for ExpectedShortfallHistoricalFormula {
    type Input = HistoricalVarInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "expected_shortfall_historical",
            category: "alt_investments",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["returns", "rate"],
            output_unit: "rate",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        if input.returns.is_empty() {
            return Err(ValidationError::new("returns cannot be empty"));
        }
        require_percentage(input.confidence_level, "confidence_level")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let mut sorted = input.returns.clone();
        sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let alpha = 1.0f64 - input.confidence_level;
        let cutoff_idx = ((sorted.len() as f64) * alpha).floor() as usize;
        if cutoff_idx == 0 {
            return Ok(ValueOutput { value: round_rate(sorted[0].abs()) });
        }
        let worst_returns = &sorted[0..cutoff_idx];
        let sum: f64 = worst_returns.iter().cloned().sum();
        let es = sum / (worst_returns.len() as f64);
        Ok(ValueOutput { value: round_rate(es.abs()) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the expected shortfall (Conditional VaR) representing average loss beyond VaR cutoff.",
            "Expected Shortfall = Average(Losses exceeding VaR threshold)",
            "Basel Committee on Banking Supervision risk guidelines"
        )
        .with_step("Expected Shortfall", "Average of tail losses", format!("Tail sample size: {}", ((input.returns.len() as f64) * (1.0 - input.confidence_level)).floor()), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 4. Sharpe Ratio (Annualized)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SharpeInput {
    pub portfolio_return: f64, // fraction
    pub risk_free_rate: f64, // fraction
    pub volatility: f64,
}

pub struct SharpeRatioAnnualizedFormula;

impl Formula for SharpeRatioAnnualizedFormula {
    type Input = SharpeInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "sharpe_ratio_annualized",
            category: "alt_investments",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rate", "rate", "rate"],
            output_unit: "ratio",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.volatility, "volatility")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.portfolio_return - input.risk_free_rate) / input.volatility) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates annualized Sharpe Ratio representing excess return per unit of volatility.",
            "Sharpe Ratio = (Portfolio Return - Risk-Free Rate) / Volatility",
            "Sharpe (1966) performance standards"
        )
        .with_step("Sharpe Ratio", "Excess Return / Vol", format!("({} - {}) / {}", input.portfolio_return, input.risk_free_rate, input.volatility), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 5. Sortino Ratio (Annualized)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SortinoInput {
    pub portfolio_return: f64,
    pub risk_free_rate: f64,
    pub downside_deviation: f64,
}

pub struct SortinoRatioAnnualizedFormula;

impl Formula for SortinoRatioAnnualizedFormula {
    type Input = SortinoInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "sortino_ratio_annualized",
            category: "alt_investments",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rate", "rate", "rate"],
            output_unit: "ratio",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.downside_deviation, "downside_deviation")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.portfolio_return - input.risk_free_rate) / input.downside_deviation) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates Sortino Ratio utilizing downside deviation as the risk denominator.",
            "Sortino Ratio = (Portfolio Return - Risk-Free Rate) / Downside Deviation",
            "Performance measurement standards"
        )
        .with_step("Sortino Ratio", "Excess Return / Downside Vol", format!("({} - {}) / {}", input.portfolio_return, input.risk_free_rate, input.downside_deviation), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 6. Information Ratio (Annualized)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InfoRatioInput {
    pub active_return: f64,
    pub tracking_error: f64,
}

pub struct InformationRatioAnnualizedFormula;

impl Formula for InformationRatioAnnualizedFormula {
    type Input = InfoRatioInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "information_ratio_annualized",
            category: "alt_investments",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rate", "rate"],
            output_unit: "ratio",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.tracking_error, "tracking_error")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.active_return / input.tracking_error) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates active return over tracking error representing active manager efficiency.",
            "Information Ratio = Active Return / Tracking Error",
            "Performance measurement standards"
        )
        .with_step("Information Ratio", "Active Return / Tracking Error", format!("{} / {}", input.active_return, input.tracking_error), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 7. Maximum Drawdown
// ────────────────────────────────────────────────────────

pub struct MaximumDrawdownFormula;

impl Formula for MaximumDrawdownFormula {
    type Input = AltStandardInput; // factor_a = peak_value, factor_b = trough_value
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "maximum_drawdown",
            category: "alt_investments",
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
        senti_fee_validators::require_greater_than_zero(input.factor_a, "peak_value")?;
        senti_fee_validators::require_non_negative(input.factor_b, "trough_value")?;
        if input.factor_b > input.factor_a {
            return Err(ValidationError::new("trough_value cannot exceed peak_value"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let dd = ((input.factor_a - input.factor_b) / input.factor_a) * 100.0;
        Ok(ValueOutput { value: round_2(dd) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates peak-to-trough maximum drawdown loss percentage.",
            "Max Drawdown % = (Peak Value - Trough Value) / Peak Value * 100",
            "Investment risk metrics standards"
        )
        .with_step("Maximum Drawdown %", "(Peak - Trough) / Peak * 100", format!("({} - {}) / {} * 100", input.factor_a, input.factor_b, input.factor_a), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 8. Calmar Ratio
// ────────────────────────────────────────────────────────

pub struct CalmarRatioFormula;

impl Formula for CalmarRatioFormula {
    type Input = AltStandardInput; // factor_a = annualised_return_pct (e.g. 15.0 for 15%), factor_b = max_drawdown_pct (e.g. 20.0 for 20%)
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "alt_investment_calmar_ratio",
            category: "alt_investments",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["percent", "percent"],
            output_unit: "ratio",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.factor_b, "max_drawdown_pct")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.factor_a / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates Calmar Ratio (annualised return divided by maximum drawdown).",
            "Calmar Ratio = Annualised Return % / Maximum Drawdown %",
            "Alternative investment performance standard metrics"
        )
        .with_step("Calmar Ratio", "Return % / Max Drawdown %", format!("{} / {}", input.factor_a, input.factor_b), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 9. Hedge Fund Hurdle Check
// ────────────────────────────────────────────────────────

pub struct HedgeFundHurdleCheckFormula;

impl Formula for HedgeFundHurdleCheckFormula {
    type Input = AltStandardInput; // factor_a = fund_return_pct, factor_b = hurdle_rate_pct
    type Output = ValueOutput; // 1.0 if hurdle exceeded, 0.0 otherwise

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "hedge_fund_hurdle_check",
            category: "alt_investments",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["percent", "percent"],
            output_unit: "indicator",
            requires: &[],
        }
    }

    fn validate(&self, _input: &Self::Input) -> Result<(), ValidationError> {
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let flag = if input.factor_a > input.factor_b { 1.0 } else { 0.0 };
        Ok(ValueOutput { value: flag })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Verifies whether hedge fund returns exceed target hurdle rates required for performance fees.",
            "Hurdle Passed = 1.0 if Return > Hurdle Rate else 0.0",
            "Hedge fund advisory agreement standards"
        )
        .with_step("Hurdle Check", "Return > Hurdle", format!("{} > {}", input.factor_a, input.factor_b), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 10. Performance Fee (High Water Mark)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PerformanceFeeInput {
    pub current_nav: f64,
    pub high_water_mark_nav: f64,
    pub performance_fee_rate: f64, // fraction, e.g. 0.20
}

pub struct PerformanceFeeHighWaterMarkFormula;

impl Formula for PerformanceFeeHighWaterMarkFormula {
    type Input = PerformanceFeeInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "performance_fee_high_water_mark",
            category: "alt_investments",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "rate"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.current_nav, "current_nav")?;
        senti_fee_validators::require_non_negative(input.high_water_mark_nav, "high_water_mark_nav")?;
        require_percentage(input.performance_fee_rate, "performance_fee_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let gain = (input.current_nav - input.high_water_mark_nav).max(0.0);
        Ok(ValueOutput { value: round_2(gain * input.performance_fee_rate) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates performance fee payout using High Water Mark rules.",
            "Performance Fee = Max(0, Current NAV - High Water Mark NAV) * Performance Fee Rate",
            "Alternative investment fee standards (e.g. 2/20 rule)"
        )
        .with_step("Performance Fee", "Max(0, Nav - HWM) * Fee %", format!("Max(0, {} - {}) * {}", input.current_nav, input.high_water_mark_nav, input.performance_fee_rate), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 11. Black-Scholes Call Price
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BlackScholesInput {
    pub stock_price: f64,
    pub strike_price: f64,
    pub risk_free_rate: f64, // fraction
    pub time_to_expiry_years: f64,
    pub volatility: f64, // fraction
}

pub struct BlackScholesCallPriceFormula;

impl Formula for BlackScholesCallPriceFormula {
    type Input = BlackScholesInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "black_scholes_call_price",
            category: "alt_investments",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "rate", "years", "rate"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.stock_price, "stock_price")?;
        senti_fee_validators::require_greater_than_zero(input.strike_price, "strike_price")?;
        senti_fee_validators::require_greater_than_zero(input.time_to_expiry_years, "time_to_expiry")?;
        senti_fee_validators::require_greater_than_zero(input.volatility, "volatility")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let s = input.stock_price;
        let k = input.strike_price;
        let r = input.risk_free_rate;
        let t = input.time_to_expiry_years;
        let v = input.volatility;

        let d1 = ( (s / k).ln() + (r + v * v / 2.0) * t ) / ( v * t.sqrt() );
        let d2 = d1 - v * t.sqrt();

        let call = s * norm_cdf(d1) - k * (-r * t).exp() * norm_cdf(d2);
        Ok(ValueOutput { value: round_2(call) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the Black-Scholes-Merton option price for a European call option.",
            "Call = S * N(d1) - K * e^(-rT) * N(d2)",
            "Black-Scholes (1973) option pricing standard"
        )
        .with_step("Black-Scholes Call", "BS Pricing Equation", format!("Stock: {}, Strike: {}, Time: {}", input.stock_price, input.strike_price, input.time_to_expiry_years), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 12. Black-Scholes Put Price
// ────────────────────────────────────────────────────────

pub struct BlackScholesPutPriceFormula;

impl Formula for BlackScholesPutPriceFormula {
    type Input = BlackScholesInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "black_scholes_put_price",
            category: "alt_investments",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "rate", "years", "rate"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.stock_price, "stock_price")?;
        senti_fee_validators::require_greater_than_zero(input.strike_price, "strike_price")?;
        senti_fee_validators::require_greater_than_zero(input.time_to_expiry_years, "time_to_expiry")?;
        senti_fee_validators::require_greater_than_zero(input.volatility, "volatility")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let s = input.stock_price;
        let k = input.strike_price;
        let r = input.risk_free_rate;
        let t = input.time_to_expiry_years;
        let v = input.volatility;

        let d1 = ( (s / k).ln() + (r + v * v / 2.0) * t ) / ( v * t.sqrt() );
        let d2 = d1 - v * t.sqrt();

        let put = k * (-r * t).exp() * norm_cdf(-d2) - s * norm_cdf(-d1);
        Ok(ValueOutput { value: round_2(put) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the Black-Scholes-Merton option price for a European put option.",
            "Put = K * e^(-rT) * N(-d2) - S * N(-d1)",
            "Black-Scholes (1973) option pricing standard"
        )
        .with_step("Black-Scholes Put", "BS Pricing Equation", format!("Stock: {}, Strike: {}, Time: {}", input.stock_price, input.strike_price, input.time_to_expiry_years), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 13. Delta Option Hedging
// ────────────────────────────────────────────────────────

pub struct DeltaOptionHedgingFormula;

impl Formula for DeltaOptionHedgingFormula {
    type Input = BlackScholesInput;
    type Output = ValueOutput; // Delta score (sensitivity of option price to stock price)

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "delta_option_hedging",
            category: "alt_investments",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "rate", "years", "rate"],
            output_unit: "ratio",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.stock_price, "stock_price")?;
        senti_fee_validators::require_greater_than_zero(input.strike_price, "strike_price")?;
        senti_fee_validators::require_greater_than_zero(input.time_to_expiry_years, "time_to_expiry")?;
        senti_fee_validators::require_greater_than_zero(input.volatility, "volatility")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let s = input.stock_price;
        let k = input.strike_price;
        let r = input.risk_free_rate;
        let t = input.time_to_expiry_years;
        let v = input.volatility;

        let d1 = ( (s / k).ln() + (r + v * v / 2.0) * t ) / ( v * t.sqrt() );
        let delta = norm_cdf(d1); // Delta for Call Option
        Ok(ValueOutput { value: round_2(delta) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates Option Delta (hedge ratio) representing option sensitivity to underlying stock changes.",
            "Delta (Call) = N(d1)",
            "Black-Scholes option greeks standards"
        )
        .with_step("Option Delta", "N(d1)", format!("Stock: {}, Strike: {}, Vol: {}", input.stock_price, input.strike_price, input.volatility), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 14. Gamma Option
// ────────────────────────────────────────────────────────

pub struct GammaOptionFormula;

impl Formula for GammaOptionFormula {
    type Input = BlackScholesInput;
    type Output = ValueOutput; // Gamma value

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "gamma_option",
            category: "alt_investments",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "rate", "years", "rate"],
            output_unit: "ratio",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.stock_price, "stock_price")?;
        senti_fee_validators::require_greater_than_zero(input.strike_price, "strike_price")?;
        senti_fee_validators::require_greater_than_zero(input.time_to_expiry_years, "time_to_expiry")?;
        senti_fee_validators::require_greater_than_zero(input.volatility, "volatility")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let s = input.stock_price;
        let k = input.strike_price;
        let r = input.risk_free_rate;
        let t = input.time_to_expiry_years;
        let v = input.volatility;

        let d1 = ( (s / k).ln() + (r + v * v / 2.0) * t ) / ( v * t.sqrt() );
        let gamma = norm_pdf(d1) / (s * v * t.sqrt());
        Ok(ValueOutput { value: round_2(gamma) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates Option Gamma representing the acceleration rate of change of Delta.",
            "Gamma = n(d1) / (S * Vol * sqrt(T))",
            "Black-Scholes option greeks standards"
        )
        .with_step("Option Gamma", "pdf(d1) / (S * Vol * sqrt(T))", format!("Stock: {}, Strike: {}, Vol: {}", input.stock_price, input.strike_price, input.volatility), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 15. Theta Option Decay
// ────────────────────────────────────────────────────────

pub struct ThetaOptionDecayFormula;

impl Formula for ThetaOptionDecayFormula {
    type Input = BlackScholesInput;
    type Output = ValueOutput; // Annual Theta / 365 (daily theta decay)

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "theta_option_decay",
            category: "alt_investments",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "rate", "years", "rate"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.stock_price, "stock_price")?;
        senti_fee_validators::require_greater_than_zero(input.strike_price, "strike_price")?;
        senti_fee_validators::require_greater_than_zero(input.time_to_expiry_years, "time_to_expiry")?;
        senti_fee_validators::require_greater_than_zero(input.volatility, "volatility")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let s = input.stock_price;
        let k = input.strike_price;
        let r = input.risk_free_rate;
        let t = input.time_to_expiry_years;
        let v = input.volatility;

        let d1 = ( (s / k).ln() + (r + v * v / 2.0) * t ) / ( v * t.sqrt() );
        let d2 = d1 - v * t.sqrt();

        // Theta for European call option
        let term1 = -(s * norm_pdf(d1) * v) / (2.0 * t.sqrt());
        let term2 = -r * k * (-r * t).exp() * norm_cdf(d2);
        let annual_theta = term1 + term2;
        let daily_theta = annual_theta / 365.0;
        Ok(ValueOutput { value: round_2(daily_theta) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates Option Theta representing daily time decay of option price.",
            "Theta Daily = (Annual Theta) / 365",
            "Black-Scholes option greeks standards"
        )
        .with_step("Option Theta Daily", "Annual Theta / 365", format!("Stock: {}, Strike: {}, Vol: {}", input.stock_price, input.strike_price, input.volatility), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 16. Vega Option
// ────────────────────────────────────────────────────────

pub struct VegaOptionFormula;

impl Formula for VegaOptionFormula {
    type Input = BlackScholesInput;
    type Output = ValueOutput; // Vega per 1% change in volatility

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "vega_option",
            category: "alt_investments",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "rate", "years", "rate"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.stock_price, "stock_price")?;
        senti_fee_validators::require_greater_than_zero(input.strike_price, "strike_price")?;
        senti_fee_validators::require_greater_than_zero(input.time_to_expiry_years, "time_to_expiry")?;
        senti_fee_validators::require_greater_than_zero(input.volatility, "volatility")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let s = input.stock_price;
        let k = input.strike_price;
        let r = input.risk_free_rate;
        let t = input.time_to_expiry_years;
        let v = input.volatility;

        let d1 = ( (s / k).ln() + (r + v * v / 2.0) * t ) / ( v * t.sqrt() );
        // Vega = S * sqrt(T) * n(d1) / 100 (for 1 percentage point volatility change)
        let vega = s * t.sqrt() * norm_pdf(d1) / 100.0;
        Ok(ValueOutput { value: round_2(vega) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates Option Vega representing sensitivity of option price to 1% change in volatility.",
            "Vega = S * sqrt(T) * n(d1) / 100",
            "Black-Scholes option greeks standards"
        )
        .with_step("Option Vega", "S * sqrt(T) * pdf(d1) / 100", format!("Stock: {}, Strike: {}, Vol: {}", input.stock_price, input.strike_price, input.volatility), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 17. Implied Volatility Approximation
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ImpliedVolInput {
    pub call_price: f64,
    pub stock_price: f64,
    pub strike_price: f64,
    pub risk_free_rate: f64,
    pub time_to_expiry_years: f64,
}

pub struct ImpliedVolatilityApproximationFormula;

impl Formula for ImpliedVolatilityApproximationFormula {
    type Input = ImpliedVolInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "implied_volatility_approximation",
            category: "alt_investments",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "amount", "rate", "years"],
            output_unit: "rate",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.call_price, "call_price")?;
        senti_fee_validators::require_greater_than_zero(input.stock_price, "stock_price")?;
        senti_fee_validators::require_greater_than_zero(input.strike_price, "strike_price")?;
        senti_fee_validators::require_greater_than_zero(input.time_to_expiry_years, "time_to_expiry")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // Brenner-Subrahmanyam implied volatility approximation formula:
        // Volatility ≈ (Call_Price * sqrt(2*pi)) / (Stock_Price * sqrt(T))
        let numerator = input.call_price * (2.0 * std::f64::consts::PI).sqrt();
        let denominator = input.stock_price * input.time_to_expiry_years.sqrt();
        let vol = numerator / denominator;
        Ok(ValueOutput { value: round_rate(vol) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Approximates implied volatility using Brenner-Subrahmanyam formula for at-the-money options.",
            "Volatility ≈ (Call Price * sqrt(2*pi)) / (Stock Price * sqrt(T))",
            "Brenner-Subrahmanyam implied volatility guidelines"
        )
        .with_step("Implied Volatility", "Approximation calculation", format!("Call Price: {}, Stock: {}, T: {}", input.call_price, input.stock_price, input.time_to_expiry_years), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 18. Distressed Debt Recovery Rate
// ────────────────────────────────────────────────────────

pub struct DistressedDebtRecoveryRateFormula;

impl Formula for DistressedDebtRecoveryRateFormula {
    type Input = AltStandardInput; // factor_a = recovered_liquidation_value, factor_b = nominal_debt_principal
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "distressed_debt_recovery_rate",
            category: "alt_investments",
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
        senti_fee_validators::require_greater_than_zero(input.factor_b, "nominal_debt_principal")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.factor_a / input.factor_b) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates bankruptcy recovery rate percentage on defaulted/distressed debt pools.",
            "Recovery Rate % = (Recovered Value / Nominal Debt Value) * 100",
            "Distressed debt restructuring standards"
        )
        .with_step("Recovery Rate %", "Recovered / Nominal * 100", format!("{} / {} * 100", input.factor_a, input.factor_b), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 19. Commodity Roll Yield
// ────────────────────────────────────────────────────────

pub struct CommodityRollYieldFormula;

impl Formula for CommodityRollYieldFormula {
    type Input = AltStandardInput; // factor_a = near_month_futures_price, factor_b = far_month_futures_price
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "commodity_roll_yield",
            category: "alt_investments",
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
        senti_fee_validators::require_greater_than_zero(input.factor_a, "near_month_futures_price")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "far_month_futures_price")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // Roll Yield % = (Near Month Price - Far Month Price) / Near Month Price * 100
        // Positive in backwardation, negative in contango
        let yield_val = ((input.factor_a - input.factor_b) / input.factor_a) * 100.0;
        Ok(ValueOutput { value: round_2(yield_val) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates commodity roll yield return arising from rolling futures contracts.",
            "Roll Yield % = (Near Month - Far Month) / Near Month * 100",
            "Commodity investing index rules"
        )
        .with_step("Roll Yield %", "(Near - Far) / Near * 100", format!("({} - {}) / {} * 100", input.factor_a, input.factor_b, input.factor_a), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 20. Real Estate Cap Rate (Alternative Asset class)
// ────────────────────────────────────────────────────────

pub struct RealEstateCapRateAltFormula;

impl Formula for RealEstateCapRateAltFormula {
    type Input = AltStandardInput; // factor_a = net_operating_income, factor_b = purchase_price
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "real_estate_cap_rate_alt",
            category: "alt_investments",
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
        senti_fee_validators::require_greater_than_zero(input.factor_b, "purchase_price")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.factor_a / input.factor_b) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates capitalization rate (Cap Rate) for property investments.",
            "Cap Rate % = (Net Operating Income / Purchase Price) * 100",
            "Real estate asset valuation standard"
        )
        .with_step("Cap Rate %", "NOI / Purchase Price * 100", format!("{} / {} * 100", input.factor_a, input.factor_b), format!("{}%", output.value))
    }
}
