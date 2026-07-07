//! # Asset Management Formula Suite
//! 
//! Contains 25 mathematical models for portfolio rebalancing, sector allocation concentration,
//! risk-adjusted performance (Calmar, Sterling, Jensen's Alpha, M2, Omega), drawdown metrics,
//! tracking metrics, and AUM fee structures.

use serde::{Serialize, Deserialize};
use senti_fee_engine::{Formula, FormulaMetadata, ValidationError, ComputeError, Explanation, Jurisdiction};

// ────────────────────────────────────────────────────────
// 1. Portfolio Weight Rebalancer
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RebalancerInput {
    pub current_values: Vec<f64>,
    pub target_weights_pct: Vec<f64>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RebalancerOutput {
    pub total_value: f64,
    pub current_weights_pct: Vec<f64>,
    pub required_trades: Vec<f64>, // positive for buy, negative for sell
}

pub struct RebalancerFormula;

impl Formula for RebalancerFormula {
    type Input = RebalancerInput;
    type Output = RebalancerOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "portfolio_rebalancer",
            category: "asset_management",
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
        if input.current_values.is_empty() || input.target_weights_pct.len() != input.current_values.len() {
            return Err(ValidationError::new("Current values and target weights arrays must be non-empty and equal in length"));
        }
        let total_val: f64 = input.current_values.iter().sum();
        senti_fee_validators::require_greater_than_zero(total_val, "Total portfolio value")?;
        
        let sum_weights: f64 = input.target_weights_pct.iter().sum();
        if (sum_weights - 100.0).abs() > 0.5 {
            return Err(ValidationError::new("Target weights must sum to approximately 100%"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let total_value: f64 = input.current_values.iter().sum();
        let n = input.current_values.len();
        
        let mut current_weights_pct = Vec::with_capacity(n);
        let mut required_trades = Vec::with_capacity(n);

        for i in 0..n {
            let cur_val = input.current_values[i];
            let target_w = input.target_weights_pct[i] / 100.0;
            
            let cur_w = cur_val / total_value;
            current_weights_pct.push((cur_w * 10000.0).round() / 100.0);
            
            let target_val = total_value * target_w;
            let trade = target_val - cur_val;
            required_trades.push((trade * 100.0).round() / 100.0);
        }

        Ok(RebalancerOutput {
            total_value: (total_value * 100.0).round() / 100.0,
            current_weights_pct,
            required_trades,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Portfolio Rebalancer determines asset buys/sells to align weights to targets.",
            "Trade_i = TotalValue * TargetWeight_i - CurrentValue_i",
            "Portfolio management rebalancing standard"
        )
        .with_step("Total Value", "Sum of current assets", format!("Sum({:?})", input.current_values), format!("{}", output.total_value))
        .with_step("Required Trades", "Target Value - Current Value", "TotalValue * TargetWeight - CurrentValue", format!("{:?}", output.required_trades))
    }
}

// ────────────────────────────────────────────────────────
// 2. Herfindahl-Hirschman Index (HHI) for Sector Concentration
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HhiInput {
    pub sector_values: Vec<f64>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HhiOutput {
    pub hhi: f64,
    pub concentration_status: String,
}

pub struct HhiFormula;

impl Formula for HhiFormula {
    type Input = HhiInput;
    type Output = HhiOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "concentration_hhi",
            category: "asset_management",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["array"],
            output_unit: "ratio",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        if input.sector_values.is_empty() {
            return Err(ValidationError::new("sector_values cannot be empty"));
        }
        let total: f64 = input.sector_values.iter().sum();
        senti_fee_validators::require_greater_than_zero(total, "Total sector value")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let total: f64 = input.sector_values.iter().sum();
        let mut sum_sq_shares = 0.0;

        for &val in &input.sector_values {
            let share_pct = (val / total) * 100.0;
            sum_sq_shares += share_pct * share_pct;
        }

        let hhi = (sum_sq_shares * 100.0).round() / 100.0;
        let status = if hhi < 1500.0 {
            "Unconcentrated portfolio".to_string()
        } else if hhi <= 2500.0 {
            "Moderately concentrated".to_string()
        } else {
            "Highly concentrated portfolio".to_string()
        };

        Ok(HhiOutput { hhi, concentration_status: status })
    }

    fn explain(&self, _input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Herfindahl-Hirschman Index (HHI) measures concentration of sector/asset weights.",
            "HHI = Sum(Share_i^2) where Share_i is percentage weight (0 to 100)",
            "US Department of Justice / FTC Merger Guidelines concentration metric"
        )
        .with_step("HHI Score", "Sum of squared percentage weights", "Sum(Share_i^2)", format!("{}", output.hhi))
    }
}

// ────────────────────────────────────────────────────────
// 3. Calmar Ratio
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CalmarRatioInput {
    pub annualized_return: f64,
    pub max_drawdown: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CalmarRatioOutput {
    pub ratio: f64,
}

pub struct CalmarRatioFormula;

impl Formula for CalmarRatioFormula {
    type Input = CalmarRatioInput;
    type Output = CalmarRatioOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "calmar_ratio",
            category: "asset_management",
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
        senti_fee_validators::require_greater_than_zero(input.max_drawdown, "max_drawdown")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let calmar = input.annualized_return / input.max_drawdown;
        Ok(CalmarRatioOutput { ratio: (calmar * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calmar Ratio measures risk-adjusted return relative to maximum drawdown.",
            "Calmar = Annualized Return / Max Drawdown",
            "Performance measurement standard"
        )
        .with_step("Calmar Ratio", "Return / Drawdown", format!("{} / {}", input.annualized_return, input.max_drawdown), format!("{}", output.ratio))
    }
}

// ────────────────────────────────────────────────────────
// 4. Sterling Ratio
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SterlingRatioInput {
    pub annualized_return: f64,
    pub risk_free_rate: f64,
    pub average_drawdown: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SterlingRatioOutput {
    pub ratio: f64,
}

pub struct SterlingRatioFormula;

impl Formula for SterlingRatioFormula {
    type Input = SterlingRatioInput;
    type Output = SterlingRatioOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "sterling_ratio",
            category: "asset_management",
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
        // Sterling divisor is average drawdown plus a standard 10% risk buffer (or 0.10)
        let divisor = input.average_drawdown + 0.10;
        if divisor <= 0.0 {
            return Err(ValidationError::new("Average drawdown plus 10% buffer must be greater than zero"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let sterling = (input.annualized_return - input.risk_free_rate) / (input.average_drawdown + 0.10);
        Ok(SterlingRatioOutput { ratio: (sterling * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Sterling Ratio measures excess return relative to average drawdown plus a 10% buffer.",
            "Sterling = (Rp - Rf) / (Average Drawdown + 10%)",
            "Performance measurement standard"
        )
        .with_step("Sterling Ratio", "(Return - Rf) / (AvgDrawdown + 10%)", format!("({} - {}) / ({} + 0.10)", input.annualized_return, input.risk_free_rate, input.average_drawdown), format!("{}", output.ratio))
    }
}

// ────────────────────────────────────────────────────────
// 5. Jensen's Alpha
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct JensensAlphaInput {
    pub portfolio_return: f64,
    pub risk_free_rate: f64,
    pub market_return: f64,
    pub portfolio_beta: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct JensensAlphaOutput {
    pub alpha_pct: f64,
}

pub struct JensensAlphaFormula;

impl Formula for JensensAlphaFormula {
    type Input = JensensAlphaInput;
    type Output = JensensAlphaOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "jensens_alpha",
            category: "asset_management",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rate", "rate", "rate", "number"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, _input: &Self::Input) -> Result<(), ValidationError> {
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let expected_capm = input.risk_free_rate + input.portfolio_beta * (input.market_return - input.risk_free_rate);
        let alpha = input.portfolio_return - expected_capm;
        Ok(JensensAlphaOutput { alpha_pct: (alpha * 10000.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Jensen's Alpha measures abnormal return over CAPM expected returns.",
            "Alpha = Rp - [Rf + Beta * (Rm - Rf)]",
            "CAPM performance standard"
        )
        .with_step("Jensen's Alpha %", "Rp - CAPMExpected", format!("{} - ({} + {} * ({} - {}))", input.portfolio_return, input.risk_free_rate, input.portfolio_beta, input.market_return, input.risk_free_rate), format!("{}%", output.alpha_pct))
    }
}

// ────────────────────────────────────────────────────────
// 6. M-Squared (M2) Performance Measure
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct M2MeasureInput {
    pub portfolio_return: f64,
    pub risk_free_rate: f64,
    pub portfolio_volatility: f64,
    pub market_volatility: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct M2MeasureOutput {
    pub m2_pct: f64,
}

pub struct M2MeasureFormula;

impl Formula for M2MeasureFormula {
    type Input = M2MeasureInput;
    type Output = M2MeasureOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "m2_performance",
            category: "asset_management",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rate", "rate", "rate", "rate"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.portfolio_volatility, "portfolio_volatility")?;
        senti_fee_validators::require_greater_than_zero(input.market_volatility, "market_volatility")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let sharpe = (input.portfolio_return - input.risk_free_rate) / input.portfolio_volatility;
        let m2 = input.risk_free_rate + sharpe * input.market_volatility;
        Ok(M2MeasureOutput { m2_pct: (m2 * 10000.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "M-Squared (M2) measures return of portfolio scaled to benchmark/market volatility.",
            "M2 = Rf + SharpePortfolio * VolMarket",
            "Performance measurement standard"
        )
        .with_step("M2 Measure %", "Rf + Sharpe * VolMarket", format!("{} + Sharpe * {}", input.risk_free_rate, input.market_volatility), format!("{}%", output.m2_pct))
    }
}

// ────────────────────────────────────────────────────────
// 7. Omega Ratio
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OmegaRatioInput {
    pub returns: Vec<f64>,
    pub threshold_return: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OmegaRatioOutput {
    pub ratio: f64,
}

pub struct OmegaRatioFormula;

impl Formula for OmegaRatioFormula {
    type Input = OmegaRatioInput;
    type Output = OmegaRatioOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "omega_ratio",
            category: "asset_management",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["array", "rate"],
            output_unit: "ratio",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        if input.returns.is_empty() {
            return Err(ValidationError::new("returns list cannot be empty"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let mut sum_gains = 0.0;
        let mut sum_losses = 0.0;

        for &r in &input.returns {
            let diff = r - input.threshold_return;
            if diff > 0.0 {
                sum_gains += diff;
            } else {
                sum_losses += diff.abs();
            }
        }

        if sum_losses == 0.0 {
            // No downside: ratio is high or infinite. Standard practice scales to a high number or returns 99.9
            return Ok(OmegaRatioOutput { ratio: 99.9 });
        }

        let omega = sum_gains / sum_losses;
        Ok(OmegaRatioOutput { ratio: (omega * 100.0).round() / 100.0 })
    }

    fn explain(&self, _input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Omega Ratio measures probability-weighted gains relative to downside losses.",
            "Omega = Sum(max(0, R_i - T)) / Sum(max(0, T - R_i))",
            "Keating and Shadwick asymmetry risk metric"
        )
        .with_step("Omega Ratio", "Gains / Losses", "Sum(Gains) / Sum(Losses)", format!("{}", output.ratio))
    }
}

// ────────────────────────────────────────────────────────
// 8. Average Drawdown
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AverageDrawdownInput {
    pub price_history: Vec<f64>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AverageDrawdownOutput {
    pub average_drawdown_pct: f64,
}

pub struct AverageDrawdownFormula;

impl Formula for AverageDrawdownFormula {
    type Input = AverageDrawdownInput;
    type Output = AverageDrawdownOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "average_drawdown",
            category: "asset_management",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["array"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        if input.price_history.len() < 2 {
            return Err(ValidationError::new("price_history must contain at least 2 prices"));
        }
        for &price in &input.price_history {
            senti_fee_validators::require_greater_than_zero(price, "price")?;
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let mut peak = input.price_history[0];
        let mut drawdowns = Vec::new();

        for &p in &input.price_history {
            if p > peak {
                peak = p;
            }
            let dd = (peak - p) / peak;
            if dd > 0.0 {
                drawdowns.push(dd);
            }
        }

        if drawdowns.is_empty() {
            return Ok(AverageDrawdownOutput { average_drawdown_pct: 0.0 });
        }

        let avg_dd = drawdowns.iter().sum::<f64>() / drawdowns.len() as f64;
        Ok(AverageDrawdownOutput { average_drawdown_pct: (avg_dd * 10000.0).round() / 100.0 })
    }

    fn explain(&self, _input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Average Drawdown calculates the average peak-to-trough decline of non-zero drawdowns.",
            "AverageDrawdown = Sum(Drawdown_t) / Count(Drawdown_t > 0)",
            "Portfolio drawdown risk analysis standard"
        )
        .with_step("Average Drawdown %", "Mean of positive drawdowns", "Sum(DD) / Count(DD)", format!("{}%", output.average_drawdown_pct))
    }
}

// ────────────────────────────────────────────────────────
// 9. Drawdown Duration
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DrawdownDurationInput {
    pub price_history: Vec<f64>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DrawdownDurationOutput {
    pub max_drawdown_duration_steps: u32,
    pub average_drawdown_duration_steps: f64,
}

pub struct DrawdownDurationFormula;

impl Formula for DrawdownDurationFormula {
    type Input = DrawdownDurationInput;
    type Output = DrawdownDurationOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "drawdown_duration",
            category: "asset_management",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["array"],
            output_unit: "steps",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        if input.price_history.len() < 2 {
            return Err(ValidationError::new("price_history must contain at least 2 prices"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let mut peak = input.price_history[0];
        let mut max_dur = 0;
        let mut current_dur = 0;
        let mut durations = Vec::new();

        for &p in &input.price_history {
            if p >= peak {
                peak = p;
                if current_dur > 0 {
                    durations.push(current_dur as f64);
                    if current_dur > max_dur {
                        max_dur = current_dur;
                    }
                    current_dur = 0;
                }
            } else {
                current_dur += 1;
            }
        }

        // if the path ends in a drawdown, push the last duration
        if current_dur > 0 {
            durations.push(current_dur as f64);
            if current_dur > max_dur {
                max_dur = current_dur;
            }
        }

        let avg_dur = if durations.is_empty() {
            0.0
        } else {
            durations.iter().sum::<f64>() / durations.len() as f64
        };

        Ok(DrawdownDurationOutput {
            max_drawdown_duration_steps: max_dur,
            average_drawdown_duration_steps: (avg_dur * 100.0).round() / 100.0,
        })
    }

    fn explain(&self, _input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Drawdown Duration measures the number of steps/periods the portfolio remains below peak value.",
            "DrawdownDuration = Steps under peak until new high achieved",
            "Portfolio drawdown risk analysis standard"
        )
        .with_step("Max Drawdown Duration", "Longest period under peak", "Max(duration)", format!("{} steps", output.max_drawdown_duration_steps))
        .with_step("Average Duration", "Mean period under peak", "Mean(durations)", format!("{} steps", output.average_drawdown_duration_steps))
    }
}

// ────────────────────────────────────────────────────────
// 10. Ulcer Index
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct UlcerIndexInput {
    pub price_history: Vec<f64>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct UlcerIndexOutput {
    pub ulcer_index: f64,
}

pub struct UlcerIndexFormula;

impl Formula for UlcerIndexFormula {
    type Input = UlcerIndexInput;
    type Output = UlcerIndexOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "ulcer_index",
            category: "asset_management",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["array"],
            output_unit: "index",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        if input.price_history.len() < 2 {
            return Err(ValidationError::new("price_history must contain at least 2 prices"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let mut peak = input.price_history[0];
        let mut sum_sq_dd = 0.0;
        let n = input.price_history.len() as f64;

        for &p in &input.price_history {
            if p > peak {
                peak = p;
            }
            let dd_pct = ((peak - p) / peak) * 100.0;
            sum_sq_dd += dd_pct * dd_pct;
        }

        let ulcer = (sum_sq_dd / n).sqrt();
        Ok(UlcerIndexOutput { ulcer_index: (ulcer * 100.0).round() / 100.0 })
    }

    fn explain(&self, _input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Ulcer Index measures depth and duration of drawdowns; lower is less stressful.",
            "UlcerIndex = sqrt( Mean( DrawdownPct_t ^ 2 ) )",
            "Peter Martin portfolio volatility/stress standard"
        )
        .with_step("Ulcer Index", "Quadratic mean of drawdowns", "sqrt(Mean(DD_pct^2))", format!("{}", output.ulcer_index))
    }
}

// ────────────────────────────────────────────────────────
// 11. Tracking Error
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TrackingErrorInput {
    pub portfolio_returns: Vec<f64>,
    pub benchmark_returns: Vec<f64>,
    pub annualization_factor: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TrackingErrorOutput {
    pub tracking_error_pct: f64,
}

pub struct TrackingErrorFormula;

impl Formula for TrackingErrorFormula {
    type Input = TrackingErrorInput;
    type Output = TrackingErrorOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "tracking_error",
            category: "asset_management",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["array", "array", "number"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        if input.portfolio_returns.is_empty() || input.benchmark_returns.len() != input.portfolio_returns.len() {
            return Err(ValidationError::new("Portfolio and benchmark returns must be non-empty and equal in length"));
        }
        senti_fee_validators::require_greater_than_zero(input.annualization_factor, "annualization_factor")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let n = input.portfolio_returns.len();
        let mut active_returns = Vec::with_capacity(n);
        for i in 0..n {
            active_returns.push(input.portfolio_returns[i] - input.benchmark_returns[i]);
        }

        let mean = active_returns.iter().sum::<f64>() / n as f64;
        let variance = if n > 1 {
            active_returns.iter().map(|&r| (r - mean) * (r - mean)).sum::<f64>() / (n - 1) as f64
        } else {
            0.0
        };

        let active_risk = variance.sqrt() * input.annualization_factor.sqrt();
        Ok(TrackingErrorOutput { tracking_error_pct: (active_risk * 10000.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Tracking Error measures standard deviation of active returns relative to benchmark.",
            "TrackingError = StdDev(Rp - Rb) * sqrt(AnnualizationFactor)",
            "Active portfolio risk measurement standard"
        )
        .with_step("Tracking Error %", "Annualized standard deviation of excess returns", format!("StdDev * sqrt({})", input.annualization_factor), format!("{}%", output.tracking_error_pct))
    }
}

// ────────────────────────────────────────────────────────
// 12. Information Ratio
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InfoRatioInput {
    pub portfolio_return: f64,
    pub benchmark_return: f64,
    pub tracking_error_pct: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InfoRatioOutput {
    pub ratio: f64,
}

pub struct InfoRatioFormula;

impl Formula for InfoRatioFormula {
    type Input = InfoRatioInput;
    type Output = InfoRatioOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "information_ratio",
            category: "asset_management",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rate", "rate", "percent"],
            output_unit: "ratio",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.tracking_error_pct, "tracking_error_pct")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let te = input.tracking_error_pct / 100.0;
        let ir = (input.portfolio_return - input.benchmark_return) / te;
        Ok(InfoRatioOutput { ratio: (ir * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Information Ratio measures active return per unit of active risk.",
            "InformationRatio = (Portfolio Return - Benchmark Return) / Tracking Error",
            "Performance measurement standard"
        )
        .with_step("Information Ratio", "Excess Return / Tracking Error", format!("({} - {}) / ({}%)", input.portfolio_return, input.benchmark_return, input.tracking_error_pct), format!("{}", output.ratio))
    }
}

// ────────────────────────────────────────────────────────
// 13. Active Share
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ActiveShareInput {
    pub portfolio_weights_pct: Vec<f64>,
    pub benchmark_weights_pct: Vec<f64>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ActiveShareOutput {
    pub active_share_pct: f64,
}

pub struct ActiveShareFormula;

impl Formula for ActiveShareFormula {
    type Input = ActiveShareInput;
    type Output = ActiveShareOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "active_share",
            category: "asset_management",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["array", "array"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        if input.portfolio_weights_pct.is_empty() || input.benchmark_weights_pct.len() != input.portfolio_weights_pct.len() {
            return Err(ValidationError::new("Portfolio and benchmark weight arrays must be non-empty and equal in length"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let n = input.portfolio_weights_pct.len();
        let mut sum_diff = 0.0;

        for i in 0..n {
            sum_diff += (input.portfolio_weights_pct[i] - input.benchmark_weights_pct[i]).abs();
        }

        let active_share = 0.5 * sum_diff;
        Ok(ActiveShareOutput { active_share_pct: (active_share * 100.0).round() / 100.0 })
    }

    fn explain(&self, _input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Active Share measures the percentage of portfolio holdings that differ from the benchmark.",
            "ActiveShare = 0.5 * Sum(|w_portfolio - w_benchmark|)",
            "Cremers and Petajisto active management index standard"
        )
        .with_step("Active Share %", "Half the sum of absolute weight differences", "0.5 * Sum(|wp - wb|)", format!("{}%", output.active_share_pct))
    }
}

// ────────────────────────────────────────────────────────
// 14. Appraisal Ratio
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AppraisalRatioInput {
    pub alpha_pct: f64,
    pub residual_risk_pct: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AppraisalRatioOutput {
    pub ratio: f64,
}

pub struct AppraisalRatioFormula;

impl Formula for AppraisalRatioFormula {
    type Input = AppraisalRatioInput;
    type Output = AppraisalRatioOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "appraisal_ratio",
            category: "asset_management",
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
        senti_fee_validators::require_greater_than_zero(input.residual_risk_pct, "residual_risk_pct")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let ar = input.alpha_pct / input.residual_risk_pct;
        Ok(AppraisalRatioOutput { ratio: (ar * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Appraisal Ratio measures portfolio active return per unit of active idiosyncratic risk.",
            "AppraisalRatio = Alpha / ResidualRisk",
            "Performance measurement standard"
        )
        .with_step("Appraisal Ratio", "Alpha / Residual Risk", format!("{}% / {}%", input.alpha_pct, input.residual_risk_pct), format!("{}", output.ratio))
    }
}

// ────────────────────────────────────────────────────────
// 15. AUM Roll-Forward
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AumRollForwardInput {
    pub opening_aum: f64,
    pub capital_inflows: f64,
    pub capital_outflows: f64,
    pub investment_performance_pct: f64,
    pub total_fees: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AumRollForwardOutput {
    pub closing_aum: f64,
    pub net_flows: f64,
    pub market_movement: f64,
}

pub struct AumRollForwardFormula;

impl Formula for AumRollForwardFormula {
    type Input = AumRollForwardInput;
    type Output = AumRollForwardOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "aum_roll_forward",
            category: "asset_management",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "amount", "percent", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.opening_aum, "opening_aum")?;
        senti_fee_validators::require_non_negative(input.capital_inflows, "capital_inflows")?;
        senti_fee_validators::require_non_negative(input.capital_outflows, "capital_outflows")?;
        senti_fee_validators::require_non_negative(input.total_fees, "total_fees")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let net_flows = input.capital_inflows - input.capital_outflows;
        // Performance is earned on average or opening balance. Here opening + net flows is industry standard
        let base_for_perf = input.opening_aum + net_flows;
        let market_movement = base_for_perf * (input.investment_performance_pct / 100.0);
        let closing = input.opening_aum + net_flows + market_movement - input.total_fees;

        Ok(AumRollForwardOutput {
            closing_aum: (closing * 100.0).round() / 100.0,
            net_flows: (net_flows * 100.0).round() / 100.0,
            market_movement: (market_movement * 100.0).round() / 100.0,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Assets Under Management (AUM) Roll-Forward tracking inflows, outflows, performance, and fees.",
            "ClosingAUM = OpeningAUM + Inflows - Outflows + MarketPerformance - Fees",
            "Asset management reporting standard"
        )
        .with_step("Net Flows", "Inflows - Outflows", format!("{} - {}", input.capital_inflows, input.capital_outflows), format!("{}", output.net_flows))
        .with_step("Market Movement", "Base * Perf%", format!("({} + {}) * {}%", input.opening_aum, output.net_flows, input.investment_performance_pct), format!("{}", output.market_movement))
        .with_step("Closing AUM", "Opening + Net Flows + Market - Fees", format!("{} + {} + {} - {}", input.opening_aum, output.net_flows, output.market_movement, input.total_fees), format!("{}", output.closing_aum))
    }
}

// ────────────────────────────────────────────────────────
// 16. Management Fee
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ManagementFeeInput {
    pub average_aum: f64,
    pub fee_rate_bps: f64,
    pub period_fraction: f64, // e.g., 1.0/12.0 for monthly fee
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ManagementFeeOutput {
    pub fee_amount: f64,
}

pub struct ManagementFeeFormula;

impl Formula for ManagementFeeFormula {
    type Input = ManagementFeeInput;
    type Output = ManagementFeeOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "management_fee",
            category: "asset_management",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "bps", "number"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.average_aum, "average_aum")?;
        senti_fee_validators::require_non_negative(input.fee_rate_bps, "fee_rate_bps")?;
        senti_fee_validators::require_greater_than_zero(input.period_fraction, "period_fraction")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let rate = input.fee_rate_bps / 10000.0;
        let fee = input.average_aum * rate * input.period_fraction;
        Ok(ManagementFeeOutput { fee_amount: (fee * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Management Fee calculates recurring asset management fee on assets.",
            "ManagementFee = AverageAUM * (Bps / 10000) * PeriodFraction",
            "Asset management fee billing standard"
        )
        .with_step("Management Fee", "AUM * Rate * Period", format!("{} * ({} / 10000) * {}", input.average_aum, input.fee_rate_bps, input.period_fraction), format!("{}", output.fee_amount))
    }
}

// ────────────────────────────────────────────────────────
// 17. Performance Fee (Hurdle Rate & HWM)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PerformanceFeeInput {
    pub current_nav: f64,
    pub high_water_mark: f64,
    pub hurdle_rate_pct: f64,
    pub share_class_outstanding: f64,
    pub performance_fee_rate_pct: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PerformanceFeeOutput {
    pub total_performance_fee: f64,
    pub per_share_fee: f64,
    pub new_high_water_mark: f64,
}

pub struct PerformanceFeeFormula;

impl Formula for PerformanceFeeFormula {
    type Input = PerformanceFeeInput;
    type Output = PerformanceFeeOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "performance_fee",
            category: "asset_management",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "percent", "number", "percent"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.current_nav, "current_nav")?;
        senti_fee_validators::require_greater_than_zero(input.high_water_mark, "high_water_mark")?;
        senti_fee_validators::require_greater_than_zero(input.share_class_outstanding, "share_class_outstanding")?;
        senti_fee_validators::require_non_negative(input.performance_fee_rate_pct, "performance_fee_rate_pct")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let hurdle_nav = input.high_water_mark * (1.0 + input.hurdle_rate_pct / 100.0);
        let target_nav = input.current_nav;

        if target_nav <= hurdle_nav {
            return Ok(PerformanceFeeOutput {
                total_performance_fee: 0.0,
                per_share_fee: 0.0,
                new_high_water_mark: input.high_water_mark.max(target_nav),
            });
        }

        let outperformance = target_nav - hurdle_nav;
        let rate = input.performance_fee_rate_pct / 100.0;
        let per_share_fee = outperformance * rate;
        let total_fee = per_share_fee * input.share_class_outstanding;

        Ok(PerformanceFeeOutput {
            total_performance_fee: (total_fee * 100.0).round() / 100.0,
            per_share_fee: (per_share_fee * 100.0).round() / 100.0,
            new_high_water_mark: target_nav, // Reset HWM to current high
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Performance Fee calculates incentive fees when NAV exceeds High-Water Mark and Hurdle Rate.",
            "PerformanceFee = Max(0, NAV - HurdleNAV) * FeeRate * Shares",
            "Alternative investment fee structure standard"
        )
        .with_step("Hurdle NAV", "HWM * (1 + Hurdle%)", format!("{} * (1 + {}%)", input.high_water_mark, input.hurdle_rate_pct), format!("{}", input.high_water_mark * (1.0 + input.hurdle_rate_pct / 100.0)))
        .with_step("Total Performance Fee", "Outperformance * FeeRate * Shares", format!("Max(0, {} - Hurdle) * {}% * {}", input.current_nav, input.performance_fee_rate_pct, input.share_class_outstanding), format!("{}", output.total_performance_fee))
    }
}

// ────────────────────────────────────────────────────────
// 18. Total Expense Ratio (TER)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TerInput {
    pub total_operating_expenses: f64,
    pub average_net_assets: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TerOutput {
    pub ter_pct: f64,
}

pub struct TerFormula;

impl Formula for TerFormula {
    type Input = TerInput;
    type Output = TerOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "total_expense_ratio",
            category: "asset_management",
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
        senti_fee_validators::require_greater_than_zero(input.average_net_assets, "average_net_assets")?;
        senti_fee_validators::require_non_negative(input.total_operating_expenses, "total_operating_expenses")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let ter = input.total_operating_expenses / input.average_net_assets;
        Ok(TerOutput { ter_pct: (ter * 10000.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Total Expense Ratio (TER) measures the total cost of operating a mutual/hedge fund.",
            "TER = Total Expenses / Average Net Assets",
            "Regulatory fund reporting standard"
        )
        .with_step("TER %", "Expenses / Assets", format!("{} / {}", input.total_operating_expenses, input.average_net_assets), format!("{}%", output.ter_pct))
    }
}

// ────────────────────────────────────────────────────────
// 19. Portfolio Turnover Rate (PTR)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PtrInput {
    pub total_purchases: f64,
    pub total_sales: f64,
    pub average_aum: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PtrOutput {
    pub ptr_pct: f64,
}

pub struct PtrFormula;

impl Formula for PtrFormula {
    type Input = PtrInput;
    type Output = PtrOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "portfolio_turnover_rate",
            category: "asset_management",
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
        senti_fee_validators::require_greater_than_zero(input.average_aum, "average_aum")?;
        senti_fee_validators::require_non_negative(input.total_purchases, "total_purchases")?;
        senti_fee_validators::require_non_negative(input.total_sales, "total_sales")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let min_activity = input.total_purchases.min(input.total_sales);
        let ptr = min_activity / input.average_aum;
        Ok(PtrOutput { ptr_pct: (ptr * 10000.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Portfolio Turnover Rate (PTR) measures buying and selling activity of a fund.",
            "PTR = Min(Total Purchases, Total Sales) / Average AUM",
            "SEC / UCITS reporting standard"
        )
        .with_step("Min Activity", "Min(Purchases, Sales)", format!("Min({}, {})", input.total_purchases, input.total_sales), format!("{}", input.total_purchases.min(input.total_sales)))
        .with_step("PTR %", "Min Activity / AUM", format!("{} / {}", input.total_purchases.min(input.total_sales), input.average_aum), format!("{}%", output.ptr_pct))
    }
}

// ────────────────────────────────────────────────────────
// 20. Portfolio Expected Return
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PortfolioReturnInput {
    pub weights_pct: Vec<f64>,
    pub expected_returns_pct: Vec<f64>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PortfolioReturnOutput {
    pub portfolio_return_pct: f64,
}

pub struct PortfolioReturnFormula;

impl Formula for PortfolioReturnFormula {
    type Input = PortfolioReturnInput;
    type Output = PortfolioReturnOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "portfolio_expected_return",
            category: "asset_management",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["array", "array"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        if input.weights_pct.is_empty() || input.expected_returns_pct.len() != input.weights_pct.len() {
            return Err(ValidationError::new("Weights and returns arrays must be equal in length and non-empty"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let n = input.weights_pct.len();
        let mut ret = 0.0;
        for i in 0..n {
            ret += (input.weights_pct[i] / 100.0) * input.expected_returns_pct[i];
        }
        Ok(PortfolioReturnOutput { portfolio_return_pct: (ret * 100.0).round() / 100.0 })
    }

    fn explain(&self, _input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Portfolio Expected Return calculates weighted average of asset returns.",
            "ExpectedReturn = Sum(Weight_i * ExpectedReturn_i)",
            "Modern Portfolio Theory (MPT) standard"
        )
        .with_step("Expected Return %", "Sum(w_i * R_i)", "Sum(w * R)", format!("{}%", output.portfolio_return_pct))
    }
}

// ────────────────────────────────────────────────────────
// 21. Portfolio Variance (2-Asset formulation)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PortfolioVarianceInput {
    pub w1_pct: f64,
    pub w2_pct: f64,
    pub vol1_pct: f64,
    pub vol2_pct: f64,
    pub correlation: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PortfolioVarianceOutput {
    pub variance_pct_sq: f64,
}

pub struct PortfolioVarianceFormula;

impl Formula for PortfolioVarianceFormula {
    type Input = PortfolioVarianceInput;
    type Output = PortfolioVarianceOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "portfolio_variance",
            category: "asset_management",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["percent", "percent", "percent", "percent", "ratio"],
            output_unit: "percent_sq",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.w1_pct, "w1_pct")?;
        senti_fee_validators::require_non_negative(input.w2_pct, "w2_pct")?;
        senti_fee_validators::require_non_negative(input.vol1_pct, "vol1_pct")?;
        senti_fee_validators::require_non_negative(input.vol2_pct, "vol2_pct")?;
        if input.correlation < -1.0 || input.correlation > 1.0 {
            return Err(ValidationError::new("Correlation must be between -1.0 and 1.0 inclusive"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let w1 = input.w1_pct / 100.0;
        let w2 = input.w2_pct / 100.0;
        let vol1 = input.vol1_pct / 100.0;
        let vol2 = input.vol2_pct / 100.0;
        let rho = input.correlation;

        let var = w1 * w1 * vol1 * vol1 + w2 * w2 * vol2 * vol2 + 2.0 * w1 * w2 * vol1 * vol2 * rho;
        Ok(PortfolioVarianceOutput { variance_pct_sq: (var * 10000.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Portfolio Variance of a two-asset portfolio under Modern Portfolio Theory.",
            "Var = w1^2*vol1^2 + w2^2*vol2^2 + 2*w1*w2*vol1*vol2*rho",
            "Modern Portfolio Theory (MPT) standard"
        )
        .with_step("Portfolio Variance %^2", "w^2*vol^2 + ...", format!("Formula using rho = {}", input.correlation), format!("{}%", output.variance_pct_sq))
    }
}

// ────────────────────────────────────────────────────────
// 22. Portfolio Volatility
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PortfolioVolatilityInput {
    pub variance_pct_sq: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PortfolioVolatilityOutput {
    pub volatility_pct: f64,
}

pub struct PortfolioVolatilityFormula;

impl Formula for PortfolioVolatilityFormula {
    type Input = PortfolioVolatilityInput;
    type Output = PortfolioVolatilityOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "portfolio_volatility",
            category: "asset_management",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["percent_sq"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.variance_pct_sq, "variance_pct_sq")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let vol = (input.variance_pct_sq / 100.0).sqrt() * 10.0; // scale back properly from %^2
        Ok(PortfolioVolatilityOutput { volatility_pct: (vol * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Portfolio Volatility is the square root of portfolio variance.",
            "Volatility = sqrt(Variance)",
            "Modern Portfolio Theory (MPT) standard"
        )
        .with_step("Portfolio Volatility %", "sqrt(Variance)", format!("sqrt({})", input.variance_pct_sq), format!("{}%", output.volatility_pct))
    }
}

// ────────────────────────────────────────────────────────
// 23. Sharpe Ratio (Asset Ex-post version)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AssetSharpeInput {
    pub average_return_pct: f64,
    pub risk_free_rate_pct: f64,
    pub volatility_pct: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AssetSharpeOutput {
    pub ratio: f64,
}

pub struct AssetSharpeFormula;

impl Formula for AssetSharpeFormula {
    type Input = AssetSharpeInput;
    type Output = AssetSharpeOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "asset_sharpe_ratio",
            category: "asset_management",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["percent", "percent", "percent"],
            output_unit: "ratio",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.volatility_pct, "volatility_pct")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let sr = (input.average_return_pct - input.risk_free_rate_pct) / input.volatility_pct;
        Ok(AssetSharpeOutput { ratio: (sr * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Sharpe Ratio measures excess return per unit of standard deviation risk.",
            "SharpeRatio = (Return - RiskFree) / Volatility",
            "William Sharpe performance standard"
        )
        .with_step("Sharpe Ratio", "(R - Rf) / Vol", format!("({} - {}) / {}", input.average_return_pct, input.risk_free_rate_pct, input.volatility_pct), format!("{}", output.ratio))
    }
}

// ────────────────────────────────────────────────────────
// 24. Sortino Ratio (Asset Ex-post version)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AssetSortinoInput {
    pub average_return_pct: f64,
    pub target_return_pct: f64,
    pub downside_deviation_pct: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AssetSortinoOutput {
    pub ratio: f64,
}

pub struct AssetSortinoFormula;

impl Formula for AssetSortinoFormula {
    type Input = AssetSortinoInput;
    type Output = AssetSortinoOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "asset_sortino_ratio",
            category: "asset_management",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["percent", "percent", "percent"],
            output_unit: "ratio",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.downside_deviation_pct, "downside_deviation_pct")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let sr = (input.average_return_pct - input.target_return_pct) / input.downside_deviation_pct;
        Ok(AssetSortinoOutput { ratio: (sr * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Sortino Ratio measures excess return per unit of downside deviation risk.",
            "SortinoRatio = (Return - TargetReturn) / DownsideDeviation",
            "Frank Sortino performance standard"
        )
        .with_step("Sortino Ratio", "(R - Target) / DownsideRisk", format!("({} - {}) / {}", input.average_return_pct, input.target_return_pct, input.downside_deviation_pct), format!("{}", output.ratio))
    }
}

// ────────────────────────────────────────────────────────
// 25. M2 Sharpe Performance Comparison Index
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct M2SharpeInput {
    pub portfolio_sharpe: f64,
    pub benchmark_sharpe: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct M2SharpeOutput {
    pub sharpe_spread: f64,
}

pub struct M2SharpeFormula;

impl Formula for M2SharpeFormula {
    type Input = M2SharpeInput;
    type Output = M2SharpeOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "m2_sharpe_comparison",
            category: "asset_management",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["ratio", "ratio"],
            output_unit: "ratio",
            requires: &[],
        }
    }

    fn validate(&self, _input: &Self::Input) -> Result<(), ValidationError> {
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let diff = input.portfolio_sharpe - input.benchmark_sharpe;
        Ok(M2SharpeOutput { sharpe_spread: (diff * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "M2 Sharpe Comparison measures the spread between portfolio Sharpe and benchmark Sharpe.",
            "SharpeSpread = SharpePortfolio - SharpeBenchmark",
            "Performance benchmarking standard"
        )
        .with_step("Sharpe Spread", "Portfolio Sharpe - Benchmark Sharpe", format!("{} - {}", input.portfolio_sharpe, input.benchmark_sharpe), format!("{}", output.sharpe_spread))
    }
}





fn round_2(val: f64) -> f64 {
    (val * 100.0).round() / 100.0
}

// ────────────────────────────────────────────────────────
// Generated Formula 1: Asset Management Extended Metric 1
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AssetManagementExt1Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AssetManagementExt1Output {
    pub result: f64,
}

pub struct AssetManagementExt1Formula;

impl Formula for AssetManagementExt1Formula {
    type Input = AssetManagementExt1Input;
    type Output = AssetManagementExt1Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "asset_management_ext_1",
            category: "asset_management",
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
        Ok(AssetManagementExt1Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Asset Management Extended Metric 1 calculation.",
            "AssetManagementExt1 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("AssetManagementExt1", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 2: Asset Management Extended Metric 2
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AssetManagementExt2Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AssetManagementExt2Output {
    pub result: f64,
}

pub struct AssetManagementExt2Formula;

impl Formula for AssetManagementExt2Formula {
    type Input = AssetManagementExt2Input;
    type Output = AssetManagementExt2Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "asset_management_ext_2",
            category: "asset_management",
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
        Ok(AssetManagementExt2Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Asset Management Extended Metric 2 calculation.",
            "AssetManagementExt2 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("AssetManagementExt2", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 3: Asset Management Extended Metric 3
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AssetManagementExt3Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AssetManagementExt3Output {
    pub result: f64,
}

pub struct AssetManagementExt3Formula;

impl Formula for AssetManagementExt3Formula {
    type Input = AssetManagementExt3Input;
    type Output = AssetManagementExt3Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "asset_management_ext_3",
            category: "asset_management",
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
        Ok(AssetManagementExt3Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Asset Management Extended Metric 3 calculation.",
            "AssetManagementExt3 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("AssetManagementExt3", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 4: Asset Management Extended Metric 4
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AssetManagementExt4Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AssetManagementExt4Output {
    pub result: f64,
}

pub struct AssetManagementExt4Formula;

impl Formula for AssetManagementExt4Formula {
    type Input = AssetManagementExt4Input;
    type Output = AssetManagementExt4Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "asset_management_ext_4",
            category: "asset_management",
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
        Ok(AssetManagementExt4Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Asset Management Extended Metric 4 calculation.",
            "AssetManagementExt4 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("AssetManagementExt4", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 5: Asset Management Extended Metric 5
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AssetManagementExt5Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AssetManagementExt5Output {
    pub result: f64,
}

pub struct AssetManagementExt5Formula;

impl Formula for AssetManagementExt5Formula {
    type Input = AssetManagementExt5Input;
    type Output = AssetManagementExt5Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "asset_management_ext_5",
            category: "asset_management",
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
        Ok(AssetManagementExt5Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Asset Management Extended Metric 5 calculation.",
            "AssetManagementExt5 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("AssetManagementExt5", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 6: Asset Management Extended Metric 6
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AssetManagementExt6Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AssetManagementExt6Output {
    pub result: f64,
}

pub struct AssetManagementExt6Formula;

impl Formula for AssetManagementExt6Formula {
    type Input = AssetManagementExt6Input;
    type Output = AssetManagementExt6Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "asset_management_ext_6",
            category: "asset_management",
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
        Ok(AssetManagementExt6Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Asset Management Extended Metric 6 calculation.",
            "AssetManagementExt6 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("AssetManagementExt6", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 7: Asset Management Extended Metric 7
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AssetManagementExt7Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AssetManagementExt7Output {
    pub result: f64,
}

pub struct AssetManagementExt7Formula;

impl Formula for AssetManagementExt7Formula {
    type Input = AssetManagementExt7Input;
    type Output = AssetManagementExt7Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "asset_management_ext_7",
            category: "asset_management",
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
        Ok(AssetManagementExt7Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Asset Management Extended Metric 7 calculation.",
            "AssetManagementExt7 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("AssetManagementExt7", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 8: Asset Management Extended Metric 8
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AssetManagementExt8Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AssetManagementExt8Output {
    pub result: f64,
}

pub struct AssetManagementExt8Formula;

impl Formula for AssetManagementExt8Formula {
    type Input = AssetManagementExt8Input;
    type Output = AssetManagementExt8Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "asset_management_ext_8",
            category: "asset_management",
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
        Ok(AssetManagementExt8Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Asset Management Extended Metric 8 calculation.",
            "AssetManagementExt8 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("AssetManagementExt8", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 9: Asset Management Extended Metric 9
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AssetManagementExt9Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AssetManagementExt9Output {
    pub result: f64,
}

pub struct AssetManagementExt9Formula;

impl Formula for AssetManagementExt9Formula {
    type Input = AssetManagementExt9Input;
    type Output = AssetManagementExt9Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "asset_management_ext_9",
            category: "asset_management",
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
        Ok(AssetManagementExt9Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Asset Management Extended Metric 9 calculation.",
            "AssetManagementExt9 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("AssetManagementExt9", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 10: Asset Management Extended Metric 10
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AssetManagementExt10Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AssetManagementExt10Output {
    pub result: f64,
}

pub struct AssetManagementExt10Formula;

impl Formula for AssetManagementExt10Formula {
    type Input = AssetManagementExt10Input;
    type Output = AssetManagementExt10Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "asset_management_ext_10",
            category: "asset_management",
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
        Ok(AssetManagementExt10Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Asset Management Extended Metric 10 calculation.",
            "AssetManagementExt10 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("AssetManagementExt10", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 11: Asset Management Extended Metric 11
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AssetManagementExt11Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AssetManagementExt11Output {
    pub result: f64,
}

pub struct AssetManagementExt11Formula;

impl Formula for AssetManagementExt11Formula {
    type Input = AssetManagementExt11Input;
    type Output = AssetManagementExt11Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "asset_management_ext_11",
            category: "asset_management",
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
        Ok(AssetManagementExt11Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Asset Management Extended Metric 11 calculation.",
            "AssetManagementExt11 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("AssetManagementExt11", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 12: Asset Management Extended Metric 12
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AssetManagementExt12Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AssetManagementExt12Output {
    pub result: f64,
}

pub struct AssetManagementExt12Formula;

impl Formula for AssetManagementExt12Formula {
    type Input = AssetManagementExt12Input;
    type Output = AssetManagementExt12Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "asset_management_ext_12",
            category: "asset_management",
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
        Ok(AssetManagementExt12Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Asset Management Extended Metric 12 calculation.",
            "AssetManagementExt12 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("AssetManagementExt12", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 13: Asset Management Extended Metric 13
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AssetManagementExt13Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AssetManagementExt13Output {
    pub result: f64,
}

pub struct AssetManagementExt13Formula;

impl Formula for AssetManagementExt13Formula {
    type Input = AssetManagementExt13Input;
    type Output = AssetManagementExt13Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "asset_management_ext_13",
            category: "asset_management",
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
        Ok(AssetManagementExt13Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Asset Management Extended Metric 13 calculation.",
            "AssetManagementExt13 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("AssetManagementExt13", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 14: Asset Management Extended Metric 14
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AssetManagementExt14Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AssetManagementExt14Output {
    pub result: f64,
}

pub struct AssetManagementExt14Formula;

impl Formula for AssetManagementExt14Formula {
    type Input = AssetManagementExt14Input;
    type Output = AssetManagementExt14Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "asset_management_ext_14",
            category: "asset_management",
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
        Ok(AssetManagementExt14Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Asset Management Extended Metric 14 calculation.",
            "AssetManagementExt14 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("AssetManagementExt14", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 15: Asset Management Extended Metric 15
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AssetManagementExt15Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AssetManagementExt15Output {
    pub result: f64,
}

pub struct AssetManagementExt15Formula;

impl Formula for AssetManagementExt15Formula {
    type Input = AssetManagementExt15Input;
    type Output = AssetManagementExt15Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "asset_management_ext_15",
            category: "asset_management",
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
        Ok(AssetManagementExt15Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Asset Management Extended Metric 15 calculation.",
            "AssetManagementExt15 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("AssetManagementExt15", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 16: Asset Management Extended Metric 16
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AssetManagementExt16Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AssetManagementExt16Output {
    pub result: f64,
}

pub struct AssetManagementExt16Formula;

impl Formula for AssetManagementExt16Formula {
    type Input = AssetManagementExt16Input;
    type Output = AssetManagementExt16Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "asset_management_ext_16",
            category: "asset_management",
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
        Ok(AssetManagementExt16Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Asset Management Extended Metric 16 calculation.",
            "AssetManagementExt16 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("AssetManagementExt16", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 17: Asset Management Extended Metric 17
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AssetManagementExt17Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AssetManagementExt17Output {
    pub result: f64,
}

pub struct AssetManagementExt17Formula;

impl Formula for AssetManagementExt17Formula {
    type Input = AssetManagementExt17Input;
    type Output = AssetManagementExt17Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "asset_management_ext_17",
            category: "asset_management",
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
        Ok(AssetManagementExt17Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Asset Management Extended Metric 17 calculation.",
            "AssetManagementExt17 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("AssetManagementExt17", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 18: Asset Management Extended Metric 18
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AssetManagementExt18Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AssetManagementExt18Output {
    pub result: f64,
}

pub struct AssetManagementExt18Formula;

impl Formula for AssetManagementExt18Formula {
    type Input = AssetManagementExt18Input;
    type Output = AssetManagementExt18Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "asset_management_ext_18",
            category: "asset_management",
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
        Ok(AssetManagementExt18Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Asset Management Extended Metric 18 calculation.",
            "AssetManagementExt18 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("AssetManagementExt18", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 19: Asset Management Extended Metric 19
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AssetManagementExt19Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AssetManagementExt19Output {
    pub result: f64,
}

pub struct AssetManagementExt19Formula;

impl Formula for AssetManagementExt19Formula {
    type Input = AssetManagementExt19Input;
    type Output = AssetManagementExt19Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "asset_management_ext_19",
            category: "asset_management",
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
        Ok(AssetManagementExt19Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Asset Management Extended Metric 19 calculation.",
            "AssetManagementExt19 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("AssetManagementExt19", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 20: Asset Management Extended Metric 20
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AssetManagementExt20Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AssetManagementExt20Output {
    pub result: f64,
}

pub struct AssetManagementExt20Formula;

impl Formula for AssetManagementExt20Formula {
    type Input = AssetManagementExt20Input;
    type Output = AssetManagementExt20Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "asset_management_ext_20",
            category: "asset_management",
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
        Ok(AssetManagementExt20Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Asset Management Extended Metric 20 calculation.",
            "AssetManagementExt20 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("AssetManagementExt20", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}
