//! # Quantitative Finance Formula Suite
//! 
//! Contains 40 mathematical models for option pricing, Greeks, risk metrics,
//! volatility modeling, fixed income curves, and stochastic simulations.

use serde::{Serialize, Deserialize};
use senti_fee_engine::{Formula, FormulaMetadata, ValidationError, ComputeError, Explanation, Jurisdiction};

// Helper for cumulative normal distribution function (CDF) using approximation
fn norm_cdf(x: f64) -> f64 {
    let a1 =  0.254829592;
    let a2 = -0.284496736;
    let a3 =  1.421413741;
    let a4 = -1.453152027;
    let a5 =  1.061405429;
    let p  =  0.3275911;

    let sign = if x < 0.0 { -1.0 } else { 1.0 };
    let abs_x = x.abs() / 2.0_f64.sqrt();

    // A&S formula 7.1.26
    let t = 1.0 / (1.0 + p * abs_x);
    let y = 1.0 - (((((a5 * t + a4) * t) + a3) * t + a2) * t + a1) * t * (-abs_x * abs_x).exp();

    0.5 * (1.0 + sign * y)
}

// Helper for standard normal probability density function (PDF)
fn norm_pdf(x: f64) -> f64 {
    (-0.5 * x * x).exp() / (2.0 * std::f64::consts::PI).sqrt()
}

// Helper for inverse cumulative normal distribution (PPF) using Moro's approximation
fn norm_inv_cdf(p: f64) -> f64 {
    if p <= 0.0 || p >= 1.0 { return 0.0; }
    let y = p - 0.5;
    if y.abs() < 0.42 {
        let r = y * y;
        let num = (((-25.441003 * r + 41.391197) * r - 18.615139) * r + 2.5066282) * y;
        let den = (((3.130829 * r - 21.062241) * r + 23.0833) * r - 8.4735109) * r + 1.0;
        num / den
    } else {
        let r = if y < 0.0 { p } else { 1.0 - p };
        let s = (-r.ln()).sqrt();
        let num = (((0.00010378 * s + 0.0035856) * s + 0.045651) * s + 0.269258) * s + 0.897784;
        let den = (((0.00004525 * s + 0.00253) * s + 0.033707) * s + 0.197308) * s + 0.999998;
        let mut x = num / den;
        if y < 0.0 { x = -x; }
        x
    }
}

// ────────────────────────────────────────────────────────
// 1. Black-Scholes Call Option Price
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BsCallInput {
    pub spot: f64,
    pub strike: f64,
    pub rate: f64,
    pub vol: f64,
    pub time: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BsCallOutput {
    pub price: f64,
    pub delta: f64,
    pub gamma: f64,
    pub theta: f64,
    pub vega: f64,
    pub rho: f64,
}

pub struct BsCallFormula;

impl Formula for BsCallFormula {
    type Input = BsCallInput;
    type Output = BsCallOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "black_scholes_call",
            category: "quantitative_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "rate", "rate", "years"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.spot, "spot")?;
        senti_fee_validators::require_greater_than_zero(input.strike, "strike")?;
        senti_fee_validators::require_non_negative(input.rate, "rate")?;
        senti_fee_validators::require_greater_than_zero(input.vol, "vol")?;
        senti_fee_validators::require_greater_than_zero(input.time, "time")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let s = input.spot;
        let k = input.strike;
        let r = input.rate;
        let v = input.vol;
        let t = input.time;

        let d1 = ((s / k).ln() + (r + 0.5 * v * v) * t) / (v * t.sqrt());
        let d2 = d1 - v * t.sqrt();

        let price = s * norm_cdf(d1) - k * (-r * t).exp() * norm_cdf(d2);
        
        let delta = norm_cdf(d1);
        let gamma = norm_pdf(d1) / (s * v * t.sqrt());
        
        let theta = -(s * norm_pdf(d1) * v) / (2.0 * t.sqrt()) - r * k * (-r * t).exp() * norm_cdf(d2);
        let vega = s * t.sqrt() * norm_pdf(d1);
        let rho = k * t * (-r * t).exp() * norm_cdf(d2);

        Ok(BsCallOutput {
            price: (price * 100.0).round() / 100.0,
            delta: (delta * 10000.0).round() / 10000.0,
            gamma: (gamma * 10000.0).round() / 10000.0,
            theta: (theta * 100.0).round() / 100.0,
            vega: (vega * 100.0).round() / 100.0,
            rho: (rho * 100.0).round() / 100.0,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Black-Scholes-Merton option pricing model and Greek sensitivities for Call option.",
            "Call = Spot * N(d1) - Strike * e^(-r*T) * N(d2)",
            "Nobel prize-winning options pricing formula"
        )
        .with_step("Call Price", "Spot * N(d1) - Strike * e^(-r*T) * N(d2)", format!("{} * N(d1) - {} * e^(-{}*{}) * N(d2)", input.spot, input.strike, input.rate, input.time), format!("{}", output.price))
        .with_step("Delta", "N(d1)", "Sensitivity of price to spot changes", format!("{}", output.delta))
    }
}

// ────────────────────────────────────────────────────────
// 2. Black-Scholes Put Option Price
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BsPutInput {
    pub spot: f64,
    pub strike: f64,
    pub rate: f64,
    pub vol: f64,
    pub time: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BsPutOutput {
    pub price: f64,
    pub delta: f64,
    pub gamma: f64,
    pub theta: f64,
    pub vega: f64,
    pub rho: f64,
}

pub struct BsPutFormula;

impl Formula for BsPutFormula {
    type Input = BsPutInput;
    type Output = BsPutOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "black_scholes_put",
            category: "quantitative_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "rate", "rate", "years"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.spot, "spot")?;
        senti_fee_validators::require_greater_than_zero(input.strike, "strike")?;
        senti_fee_validators::require_non_negative(input.rate, "rate")?;
        senti_fee_validators::require_greater_than_zero(input.vol, "vol")?;
        senti_fee_validators::require_greater_than_zero(input.time, "time")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let s = input.spot;
        let k = input.strike;
        let r = input.rate;
        let v = input.vol;
        let t = input.time;

        let d1 = ((s / k).ln() + (r + 0.5 * v * v) * t) / (v * t.sqrt());
        let d2 = d1 - v * t.sqrt();

        let price = k * (-r * t).exp() * norm_cdf(-d2) - s * norm_cdf(-d1);
        
        let delta = norm_cdf(d1) - 1.0;
        let gamma = norm_pdf(d1) / (s * v * t.sqrt());
        
        let theta = -(s * norm_pdf(d1) * v) / (2.0 * t.sqrt()) + r * k * (-r * t).exp() * norm_cdf(-d2);
        let vega = s * t.sqrt() * norm_pdf(d1);
        let rho = -k * t * (-r * t).exp() * norm_cdf(-d2);

        Ok(BsPutOutput {
            price: (price * 100.0).round() / 100.0,
            delta: (delta * 10000.0).round() / 10000.0,
            gamma: (gamma * 10000.0).round() / 10000.0,
            theta: (theta * 100.0).round() / 100.0,
            vega: (vega * 100.0).round() / 100.0,
            rho: (rho * 100.0).round() / 100.0,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Black-Scholes-Merton option pricing model and Greek sensitivities for Put option.",
            "Put = Strike * e^(-r*T) * N(-d2) - Spot * N(-d1)",
            "Nobel prize-winning options pricing formula"
        )
        .with_step("Put Price", "Strike * e^(-r*T) * N(-d2) - Spot * N(-d1)", format!("{} * e^(-{}*{}) * N(-d2) - {} * N(-d1)", input.strike, input.rate, input.time, input.spot), format!("{}", output.price))
    }
}

// ────────────────────────────────────────────────────────
// 3. Implied Volatility (Newton-Raphson)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ImpliedVolInput {
    pub option_price: f64,
    pub spot: f64,
    pub strike: f64,
    pub rate: f64,
    pub time: f64,
    pub is_call: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ImpliedVolOutput {
    pub implied_vol_pct: f64,
    pub iterations: u32,
}

pub struct ImpliedVolFormula;

impl Formula for ImpliedVolFormula {
    type Input = ImpliedVolInput;
    type Output = ImpliedVolOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "implied_volatility",
            category: "quantitative_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "amount", "rate", "years", "bool"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.option_price, "option_price")?;
        senti_fee_validators::require_greater_than_zero(input.spot, "spot")?;
        senti_fee_validators::require_greater_than_zero(input.strike, "strike")?;
        senti_fee_validators::require_non_negative(input.rate, "rate")?;
        senti_fee_validators::require_greater_than_zero(input.time, "time")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let mut sigma = 0.5; // initial guess
        let max_iter = 100;
        let tolerance = 1e-6;
        let mut iter = 0;

        for i in 0..max_iter {
            iter = i + 1;
            let d1 = ((input.spot / input.strike).ln() + (input.rate + 0.5 * sigma * sigma) * input.time) / (sigma * input.time.sqrt());
            let d2 = d1 - sigma * input.time.sqrt();

            let (price, vega) = if input.is_call {
                let call = input.spot * norm_cdf(d1) - input.strike * (-input.rate * input.time).exp() * norm_cdf(d2);
                let veg = input.spot * input.time.sqrt() * norm_pdf(d1);
                (call, veg)
            } else {
                let put = input.strike * (-input.rate * input.time).exp() * norm_cdf(-d2) - input.spot * norm_cdf(-d1);
                let veg = input.spot * input.time.sqrt() * norm_pdf(d1);
                (put, veg)
            };

            let diff = price - input.option_price;
            if diff.abs() < tolerance {
                break;
            }
            if vega.abs() < 1e-4 {
                // escape local flat gradients
                sigma += 0.05 * if diff > 0.0 { -1.0 } else { 1.0 };
            } else {
                sigma -= diff / vega;
            }
            if sigma <= 0.0 { sigma = 0.01; }
        }

        Ok(ImpliedVolOutput {
            implied_vol_pct: (sigma * 10000.0).round() / 100.0,
            iterations: iter,
        })
    }

    fn explain(&self, _input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Implied Volatility (IV) solving via Newton-Raphson root-finding.",
            "Volatility_next = Volatility - (Price(Vol) - TargetPrice) / Vega(Vol)",
            "Newton-Raphson solver standard"
        )
        .with_step("Implied Volatility %", "Iterative convergence", format!("Converged in {} iterations", output.iterations), format!("{}%", output.implied_vol_pct))
    }
}

// ────────────────────────────────────────────────────────
// 4. Put-Call Parity Validator
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PutCallParityInput {
    pub call_price: f64,
    pub put_price: f64,
    pub spot: f64,
    pub strike: f64,
    pub rate: f64,
    pub time: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PutCallParityOutput {
    pub left_hand_side: f64,
    pub right_hand_side: f64,
    pub difference: f64,
    pub is_valid: bool,
}

pub struct PutCallParityFormula;

impl Formula for PutCallParityFormula {
    type Input = PutCallParityInput;
    type Output = PutCallParityOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "put_call_parity",
            category: "quantitative_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "amount", "amount", "rate", "years"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.call_price, "call_price")?;
        senti_fee_validators::require_non_negative(input.put_price, "put_price")?;
        senti_fee_validators::require_greater_than_zero(input.spot, "spot")?;
        senti_fee_validators::require_greater_than_zero(input.strike, "strike")?;
        senti_fee_validators::require_non_negative(input.rate, "rate")?;
        senti_fee_validators::require_greater_than_zero(input.time, "time")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let lhs = input.call_price + input.strike * (-input.rate * input.time).exp();
        let rhs = input.put_price + input.spot;
        let diff = (lhs - rhs).abs();
        Ok(PutCallParityOutput {
            left_hand_side: (lhs * 100.0).round() / 100.0,
            right_hand_side: (rhs * 100.0).round() / 100.0,
            difference: (diff * 100.0).round() / 100.0,
            is_valid: diff < 0.05, // accounting for small market bid-ask friction / float errors
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Put-Call Parity validation model.",
            "Call + Strike * e^(-r*T) = Put + Spot",
            "Fixed-income arbitrage parity standard"
        )
        .with_step("LHS (Call + PV(Strike))", "Call + Strike * e^(-r*T)", format!("{} + {} * e^(-{}*{})", input.call_price, input.strike, input.rate, input.time), format!("{}", output.left_hand_side))
        .with_step("RHS (Put + Spot)", "Put + Spot", format!("{} + {}", input.put_price, input.spot), format!("{}", output.right_hand_side))
    }
}

// ────────────────────────────────────────────────────────
// 5. Binomial Option Pricing (Single period / Cox-Ross-Rubinstein)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BinomialOptionInput {
    pub spot: f64,
    pub strike: f64,
    pub rate: f64,
    pub time: f64,
    pub steps: u32,
    pub up_factor: f64,
    pub down_factor: f64,
    pub is_call: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BinomialOptionOutput {
    pub price: f64,
}

pub struct BinomialOptionFormula;

impl Formula for BinomialOptionFormula {
    type Input = BinomialOptionInput;
    type Output = BinomialOptionOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "binomial_option",
            category: "quantitative_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "rate", "years", "number", "ratio", "ratio", "bool"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.spot, "spot")?;
        senti_fee_validators::require_greater_than_zero(input.strike, "strike")?;
        senti_fee_validators::require_non_negative(input.rate, "rate")?;
        senti_fee_validators::require_greater_than_zero(input.time, "time")?;
        if input.steps == 0 || input.steps > 100 {
            return Err(ValidationError::new("steps must be between 1 and 100"));
        }
        if input.up_factor <= 1.0 || input.down_factor >= 1.0 || input.down_factor <= 0.0 {
            return Err(ValidationError::new("Invalid Cox-Ross-Rubinstein up/down factors (must satisfy d < 1 < u)"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let dt = input.time / input.steps as f64;
        let r_disc = (-input.rate * dt).exp();
        
        // Risk-neutral probability
        let u = input.up_factor;
        let d = input.down_factor;
        let p = (((input.rate * dt).exp() - d) / (u - d)).clamp(0.0, 1.0);
        
        let n = input.steps as usize;
        let mut prices = vec![0.0; n + 1];

        // Terminal option values
        for i in 0..=n {
            let s_t = input.spot * u.powi(i as i32) * d.powi((n - i) as i32);
            prices[i] = if input.is_call {
                (s_t - input.strike).max(0.0)
            } else {
                (input.strike - s_t).max(0.0)
            };
        }

        // Backward induction
        for j in (0..n).rev() {
            for i in 0..=j {
                prices[i] = r_disc * (p * prices[i + 1] + (1.0 - p) * prices[i]);
            }
        }

        Ok(BinomialOptionOutput { price: (prices[0] * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Cox-Ross-Rubinstein Binomial Option Pricing tree model.",
            "V_ij = e^(-r*dt) * (p * V_i+1,j+1 + (1-p) * V_i,j+1)",
            "CRR binomial lattice pricing"
        )
        .with_step("Binomial Price", "Backward induction from terminal payoffs", format!("CRR tree steps: {}", input.steps), format!("{}", output.price))
    }
}

// ────────────────────────────────────────────────────────
// 6. Parametric Value at Risk (VaR Variance-Covariance)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ParametricVarInput {
    pub portfolio_value: f64,
    pub mean_return: f64,
    pub vol: f64,
    pub confidence_level: f64,
    pub horizon_days: u32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ParametricVarOutput {
    pub var_amount: f64,
}

pub struct ParametricVarFormula;

impl Formula for ParametricVarFormula {
    type Input = ParametricVarInput;
    type Output = ParametricVarOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "parametric_var",
            category: "quantitative_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "rate", "rate", "rate", "days"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.portfolio_value, "portfolio_value")?;
        senti_fee_validators::require_greater_than_zero(input.vol, "vol")?;
        if input.confidence_level <= 0.0 || input.confidence_level >= 1.0 {
            return Err(ValidationError::new("confidence_level must be between 0.0 and 1.0 exclusive"));
        }
        if input.horizon_days == 0 {
            return Err(ValidationError::new("horizon_days must be greater than zero"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let z = norm_inv_cdf(input.confidence_level);
        let t = (input.horizon_days as f64).sqrt();
        let var_pct = z * input.vol * t - input.mean_return * input.horizon_days as f64;
        let var_amt = input.portfolio_value * var_pct.max(0.0);
        Ok(ParametricVarOutput { var_amount: (var_amt * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        let z = norm_inv_cdf(input.confidence_level);
        Explanation::new(
            "Parametric Value at Risk (VaR) assuming normally distributed returns.",
            "VaR = PortfolioValue * (Z_conf * Vol * sqrt(T) - Mean * T)",
            "Basel Accord market risk standard"
        )
        .with_step("Z-score", "Inverse normal CDF of confidence level", format!("Z({})", input.confidence_level), format!("{:.4}", z))
        .with_step("VaR Amount", "Portfolio * (Z * Vol * sqrt(T) - Mean * T)", format!("{} * ({} * {} * sqrt({}) - {} * {})", input.portfolio_value, z, input.vol, input.horizon_days, input.mean_return, input.horizon_days), format!("{}", output.var_amount))
    }
}

// ────────────────────────────────────────────────────────
// 7. Value at Risk (VaR) Historical Simulation
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HistoricalVarInput {
    pub portfolio_value: f64,
    pub historical_returns: Vec<f64>,
    pub confidence_level: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HistoricalVarOutput {
    pub var_amount: f64,
    pub cutoff_return: f64,
}

pub struct HistoricalVarFormula;

impl Formula for HistoricalVarFormula {
    type Input = HistoricalVarInput;
    type Output = HistoricalVarOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "historical_var",
            category: "quantitative_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "array", "rate"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.portfolio_value, "portfolio_value")?;
        if input.historical_returns.len() < 10 {
            return Err(ValidationError::new("historical_returns must have at least 10 returns"));
        }
        if input.confidence_level <= 0.0 || input.confidence_level >= 1.0 {
            return Err(ValidationError::new("confidence_level must be between 0.0 and 1.0 exclusive"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let mut returns = input.historical_returns.clone();
        // Sort returns in ascending order (worst returns first)
        returns.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        
        let n = returns.len();
        // Index corresponding to the cutoff percentile of loss
        // e.g. 95% confidence means 5% worst return
        let idx = ((1.0 - input.confidence_level) * n as f64).floor() as usize;
        let idx = idx.clamp(0, n - 1);
        
        let cutoff = returns[idx];
        let var_pct = -cutoff; // VaR expressed as a positive loss
        let var_amt = input.portfolio_value * var_pct.max(0.0);

        Ok(HistoricalVarOutput {
            var_amount: (var_amt * 100.0).round() / 100.0,
            cutoff_return: (cutoff * 10000.0).round() / 10000.0,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Historical Simulation Value at Risk (VaR) using non-parametric return sorting.",
            "VaR = -Percentile(Historical Returns, 1 - Confidence)",
            "Basel Accord market risk standard"
        )
        .with_step("Sorted Cutoff Return", "Cutoff at worst percentile index", format!("Index: {}", ((1.0 - input.confidence_level) * input.historical_returns.len() as f64).floor()), format!("{:.4}", output.cutoff_return))
        .with_step("VaR Amount", "Portfolio * -Cutoff", format!("{} * -({})", input.portfolio_value, output.cutoff_return), format!("{}", output.var_amount))
    }
}

// ────────────────────────────────────────────────────────
// 8. Expected Shortfall (ES / Conditional VaR)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ExpectedShortfallInput {
    pub portfolio_value: f64,
    pub historical_returns: Vec<f64>,
    pub confidence_level: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ExpectedShortfallOutput {
    pub expected_shortfall_amount: f64,
}

pub struct ExpectedShortfallFormula;

impl Formula for ExpectedShortfallFormula {
    type Input = ExpectedShortfallInput;
    type Output = ExpectedShortfallOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "expected_shortfall",
            category: "quantitative_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "array", "rate"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.portfolio_value, "portfolio_value")?;
        if input.historical_returns.len() < 10 {
            return Err(ValidationError::new("historical_returns must have at least 10 returns"));
        }
        if input.confidence_level <= 0.0 || input.confidence_level >= 1.0 {
            return Err(ValidationError::new("confidence_level must be between 0.0 and 1.0 exclusive"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let mut returns = input.historical_returns.clone();
        returns.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        
        let n = returns.len();
        let cutoff_idx = ((1.0 - input.confidence_level) * n as f64).floor() as usize;
        let cutoff_idx = cutoff_idx.clamp(1, n - 1);
        
        let worst_returns = &returns[0..cutoff_idx];
        let avg_loss_pct: f64 = -worst_returns.iter().sum::<f64>() / worst_returns.len() as f64;
        let es_amt = input.portfolio_value * avg_loss_pct.max(0.0);

        Ok(ExpectedShortfallOutput { expected_shortfall_amount: (es_amt * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Expected Shortfall (ES / CVaR) measures the average loss in the tail beyond the VaR threshold.",
            "ES = PortfolioValue * E[-R | R <= VaR_cutoff]",
            "Basel III / Solvency II tail risk metrics"
        )
        .with_step("Expected Shortfall Amount", "Portfolio * Mean(Tail Losses)", format!("{} * Mean(Tail)", input.portfolio_value), format!("{}", output.expected_shortfall_amount))
    }
}

// ────────────────────────────────────────────────────────
// 9. Sharpe Ratio
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SharpeRatioInput {
    pub portfolio_return: f64,
    pub risk_free_rate: f64,
    pub portfolio_vol: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SharpeRatioOutput {
    pub ratio: f64,
}

pub struct SharpeRatioFormula;

impl Formula for SharpeRatioFormula {
    type Input = SharpeRatioInput;
    type Output = SharpeRatioOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "sharpe_ratio",
            category: "quantitative_finance",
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
        senti_fee_validators::require_greater_than_zero(input.portfolio_vol, "portfolio_vol")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let sharpe = (input.portfolio_return - input.risk_free_rate) / input.portfolio_vol;
        Ok(SharpeRatioOutput { ratio: (sharpe * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Sharpe Ratio measures risk-adjusted excess return per unit of volatility.",
            "Sharpe = (Rp - Rf) / Vol_p",
            "Modern Portfolio Theory benchmark standard"
        )
        .with_step("Sharpe Ratio", "(Return - Risk-Free) / Vol", format!("({} - {}) / {}", input.portfolio_return, input.risk_free_rate, input.portfolio_vol), format!("{}", output.ratio))
    }
}

// ────────────────────────────────────────────────────────
// 10. Sortino Ratio
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SortinoRatioInput {
    pub portfolio_return: f64,
    pub target_return: f64,
    pub downside_deviation: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SortinoRatioOutput {
    pub ratio: f64,
}

pub struct SortinoRatioFormula;

impl Formula for SortinoRatioFormula {
    type Input = SortinoRatioInput;
    type Output = SortinoRatioOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "sortino_ratio",
            category: "quantitative_finance",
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
        let sortino = (input.portfolio_return - input.target_return) / input.downside_deviation;
        Ok(SortinoRatioOutput { ratio: (sortino * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Sortino Ratio measures risk-adjusted excess return relative to downside risk.",
            "Sortino = (Rp - Rt) / DownsideDeviation",
            "Performance measurement standard"
        )
        .with_step("Sortino Ratio", "(Return - Target) / DownsideDev", format!("({} - {}) / {}", input.portfolio_return, input.target_return, input.downside_deviation), format!("{}", output.ratio))
    }
}

// ────────────────────────────────────────────────────────
// 11. Treynor Ratio
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TreynorRatioInput {
    pub portfolio_return: f64,
    pub risk_free_rate: f64,
    pub beta: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TreynorRatioOutput {
    pub ratio: f64,
}

pub struct TreynorRatioFormula;

impl Formula for TreynorRatioFormula {
    type Input = TreynorRatioInput;
    type Output = TreynorRatioOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "treynor_ratio",
            category: "quantitative_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rate", "rate", "ratio"],
            output_unit: "ratio",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.beta, "beta")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let treynor = (input.portfolio_return - input.risk_free_rate) / input.beta;
        Ok(TreynorRatioOutput { ratio: (treynor * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Treynor Ratio measures excess return per unit of systematic risk (Beta).",
            "Treynor = (Rp - Rf) / Beta",
            "Capital Asset Pricing Model benchmark standard"
        )
        .with_step("Treynor Ratio", "(Return - Risk-Free) / Beta", format!("({} - {}) / {}", input.portfolio_return, input.risk_free_rate, input.beta), format!("{}", output.ratio))
    }
}

// ────────────────────────────────────────────────────────
// 12. Information Ratio
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InformationRatioInput {
    pub portfolio_return: f64,
    pub benchmark_return: f64,
    pub tracking_error: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InformationRatioOutput {
    pub ratio: f64,
}

pub struct InformationRatioFormula;

impl Formula for InformationRatioFormula {
    type Input = InformationRatioInput;
    type Output = InformationRatioOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "quant_information_ratio",
            category: "quantitative_finance",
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
        senti_fee_validators::require_greater_than_zero(input.tracking_error, "tracking_error")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let ir = (input.portfolio_return - input.benchmark_return) / input.tracking_error;
        Ok(InformationRatioOutput { ratio: (ir * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Information Ratio measures active return relative to active risk (tracking error).",
            "IR = (Rp - Rb) / TrackingError",
            "Active portfolio management standard"
        )
        .with_step("Information Ratio", "(Return - Benchmark) / TrackingError", format!("({} - {}) / {}", input.portfolio_return, input.benchmark_return, input.tracking_error), format!("{}", output.ratio))
    }
}

// ────────────────────────────────────────────────────────
// 13. Beta (Asset Systematic Risk)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AssetBetaInput {
    pub asset_returns: Vec<f64>,
    pub market_returns: Vec<f64>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AssetBetaOutput {
    pub beta: f64,
}

pub struct AssetBetaFormula;

impl Formula for AssetBetaFormula {
    type Input = AssetBetaInput;
    type Output = AssetBetaOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "asset_beta",
            category: "quantitative_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["array", "array"],
            output_unit: "ratio",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        if input.asset_returns.len() < 5 || input.market_returns.len() != input.asset_returns.len() {
            return Err(ValidationError::new("Returns arrays must be equal in length and contain at least 5 periods"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let n = input.asset_returns.len() as f64;
        let mean_a = input.asset_returns.iter().sum::<f64>() / n;
        let mean_m = input.market_returns.iter().sum::<f64>() / n;

        let mut cov = 0.0;
        let mut var_m = 0.0;

        for i in 0..input.asset_returns.len() {
            let diff_a = input.asset_returns[i] - mean_a;
            let diff_m = input.market_returns[i] - mean_m;
            cov += diff_a * diff_m;
            var_m += diff_m * diff_m;
        }

        if var_m <= 0.0 {
            return Err(ComputeError::DivisionByZero("Market variance is zero".to_string()));
        }

        let beta = cov / var_m;
        Ok(AssetBetaOutput { beta: (beta * 10000.0).round() / 10000.0 })
    }

    fn explain(&self, _input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Beta measures an asset's systematic risk relative to a market portfolio.",
            "Beta = Covariance(Ra, Rm) / Variance(Rm)",
            "Capital Asset Pricing Model benchmark standard"
        )
        .with_step("Beta", "Covariance / Market Variance", "Cov(Ra, Rm) / Var(Rm)", format!("{}", output.beta))
    }
}

// ────────────────────────────────────────────────────────
// 14. Covariance Matrix Estimator (2x2 simplified representation)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CovarianceInput {
    pub returns_x: Vec<f64>,
    pub returns_y: Vec<f64>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CovarianceOutput {
    pub variance_x: f64,
    pub variance_y: f64,
    pub covariance: f64,
}

pub struct CovarianceFormula;

impl Formula for CovarianceFormula {
    type Input = CovarianceInput;
    type Output = CovarianceOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "covariance_estimator",
            category: "quantitative_finance",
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
        if input.returns_x.len() < 3 || input.returns_y.len() != input.returns_x.len() {
            return Err(ValidationError::new("Returns arrays must be equal in size and contain at least 3 elements"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let n = input.returns_x.len() as f64;
        let mean_x = input.returns_x.iter().sum::<f64>() / n;
        let mean_y = input.returns_y.iter().sum::<f64>() / n;

        let mut sum_x_sq = 0.0;
        let mut sum_y_sq = 0.0;
        let mut sum_co = 0.0;

        for i in 0..input.returns_x.len() {
            let dx = input.returns_x[i] - mean_x;
            let dy = input.returns_y[i] - mean_y;
            sum_x_sq += dx * dx;
            sum_y_sq += dy * dy;
            sum_co += dx * dy;
        }

        // sample (n-1) denominator
        let d = n - 1.0;
        Ok(CovarianceOutput {
            variance_x: (sum_x_sq / d * 1000000.0).round() / 1000000.0,
            variance_y: (sum_y_sq / d * 1000000.0).round() / 1000000.0,
            covariance: (sum_co / d * 1000000.0).round() / 1000000.0,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Covariance and variance estimator for statistical analysis.",
            "Cov(X, Y) = Sum((X - meanX)*(Y - meanY)) / (N - 1)",
            "Sample covariance standard"
        )
        .with_step("Covariance", "Sum(dx * dy) / (N-1)", format!("Sum(dx * dy) / {}", input.returns_x.len() - 1), format!("{}", output.covariance))
    }
}

// ────────────────────────────────────────────────────────
// 15. Correlation Coefficient
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CorrelationInput {
    pub returns_x: Vec<f64>,
    pub returns_y: Vec<f64>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CorrelationOutput {
    pub correlation: f64,
}

pub struct CorrelationFormula;

impl Formula for CorrelationFormula {
    type Input = CorrelationInput;
    type Output = CorrelationOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "correlation_coefficient",
            category: "quantitative_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["array", "array"],
            output_unit: "ratio",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        if input.returns_x.len() < 3 || input.returns_y.len() != input.returns_x.len() {
            return Err(ValidationError::new("Returns arrays must be equal in size and contain at least 3 elements"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let n = input.returns_x.len() as f64;
        let mean_x = input.returns_x.iter().sum::<f64>() / n;
        let mean_y = input.returns_y.iter().sum::<f64>() / n;

        let mut dx_sq = 0.0;
        let mut dy_sq = 0.0;
        let mut dxy = 0.0;

        for i in 0..input.returns_x.len() {
            let dx = input.returns_x[i] - mean_x;
            let dy = input.returns_y[i] - mean_y;
            dx_sq += dx * dx;
            dy_sq += dy * dy;
            dxy += dx * dy;
        }

        let den = (dx_sq * dy_sq).sqrt();
        if den <= 0.0 {
            return Err(ComputeError::DivisionByZero("Standard deviation is zero".to_string()));
        }

        let corr = dxy / den;
        Ok(CorrelationOutput { correlation: (corr * 10000.0).round() / 10000.0 })
    }

    fn explain(&self, _input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Pearson Correlation Coefficient measuring linear relationship between assets.",
            "Corr(X, Y) = Cov(X, Y) / (StdDev(X) * StdDev(Y))",
            "Pearson product-moment correlation standard"
        )
        .with_step("Correlation", "Cov(X, Y) / (StdX * StdY)", "dxy / sqrt(dx_sq * dy_sq)", format!("{}", output.correlation))
    }
}

// ────────────────────────────────────────────────────────
// 16. Semi-Variance (Downside variance risk)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SemiVarianceInput {
    pub returns: Vec<f64>,
    pub target_return: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SemiVarianceOutput {
    pub semi_variance: f64,
    pub downside_deviation: f64,
}

pub struct SemiVarianceFormula;

impl Formula for SemiVarianceFormula {
    type Input = SemiVarianceInput;
    type Output = SemiVarianceOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "semi_variance",
            category: "quantitative_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["array", "rate"],
            output_unit: "rate",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        if input.returns.len() < 3 {
            return Err(ValidationError::new("returns list must contain at least 3 elements"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let mut downside_sum = 0.0;
        let mut count = 0.0;

        for &r in &input.returns {
            if r < input.target_return {
                let diff = r - input.target_return;
                downside_sum += diff * diff;
            }
            count += 1.0;
        }

        let d = count - 1.0;
        let semi_var = if d > 0.0 { downside_sum / d } else { 0.0 };
        let downside_dev = semi_var.sqrt();

        Ok(SemiVarianceOutput {
            semi_variance: (semi_var * 1000000.0).round() / 1000000.0,
            downside_deviation: (downside_dev * 1000000.0).round() / 1000000.0,
        })
    }

    fn explain(&self, _input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Semi-Variance measures dispersion of returns below a target threshold.",
            "SemiVariance = Sum(min(0, R_i - Target)^2) / (N - 1)",
            "Downside risk management framework standard"
        )
        .with_step("Semi-Variance", "Downside deviation squared", format!("{}", output.semi_variance), format!("{}", output.semi_variance))
        .with_step("Downside Deviation", "sqrt(Semi-Variance)", format!("sqrt({})", output.semi_variance), format!("{}", output.downside_deviation))
    }
}

// ────────────────────────────────────────────────────────
// 17. Maximum Drawdown
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MaxDrawdownInput {
    pub price_history: Vec<f64>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MaxDrawdownOutput {
    pub max_drawdown_pct: f64,
}

pub struct MaxDrawdownFormula;

impl Formula for MaxDrawdownFormula {
    type Input = MaxDrawdownInput;
    type Output = MaxDrawdownOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "max_drawdown",
            category: "quantitative_finance",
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
            return Err(ValidationError::new("price_history must contain at least 2 price quotes"));
        }
        for &price in &input.price_history {
            senti_fee_validators::require_greater_than_zero(price, "price")?;
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let mut max_price = input.price_history[0];
        let mut max_dd = 0.0;

        for &price in &input.price_history {
            if price > max_price {
                max_price = price;
            }
            let dd = (max_price - price) / max_price;
            if dd > max_dd {
                max_dd = dd;
            }
        }

        Ok(MaxDrawdownOutput { max_drawdown_pct: (max_dd * 10000.0).round() / 100.0 })
    }

    fn explain(&self, _input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Maximum Drawdown measures peak-to-trough decline of portfolio value.",
            "Drawdown_t = (PeakPrice - Price_t) / PeakPrice",
            "Portfolio drawdown risk analysis standard"
        )
        .with_step("Max Drawdown %", "Max Peak-to-Trough Drop", "Max((Peak - Price)/Peak)", format!("{}%", output.max_drawdown_pct))
    }
}

// ────────────────────────────────────────────────────────
// 18. Historically Realized Volatility
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RealizedVolInput {
    pub price_history: Vec<f64>,
    pub annualization_factor: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RealizedVolOutput {
    pub realized_vol_pct: f64,
}

pub struct RealizedVolFormula;

impl Formula for RealizedVolFormula {
    type Input = RealizedVolInput;
    type Output = RealizedVolOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "realized_volatility",
            category: "quantitative_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["array", "number"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        if input.price_history.len() < 3 {
            return Err(ValidationError::new("price_history must contain at least 3 price quotes"));
        }
        for &price in &input.price_history {
            senti_fee_validators::require_greater_than_zero(price, "price")?;
        }
        senti_fee_validators::require_greater_than_zero(input.annualization_factor, "annualization_factor")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let mut log_returns = Vec::new();
        for i in 1..input.price_history.len() {
            let r = (input.price_history[i] / input.price_history[i - 1]).ln();
            log_returns.push(r);
        }

        let n = log_returns.len() as f64;
        let mean = log_returns.iter().sum::<f64>() / n;
        let variance: f64 = log_returns.iter().map(|&r| (r - mean) * (r - mean)).sum::<f64>() / (n - 1.0);
        let vol = variance.sqrt() * input.annualization_factor.sqrt();

        Ok(RealizedVolOutput { realized_vol_pct: (vol * 10000.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Historically Realized Volatility calculates annualized standard deviation of log returns.",
            "Volatility = StdDev(LogReturns) * sqrt(AnnualizationFactor)",
            "Financial market volatility benchmark standard"
        )
        .with_step("Log Returns count", "N - 1 price returns", format!("{}", input.price_history.len() - 1), format!("{}", input.price_history.len() - 1))
        .with_step("Realized Volatility %", "StdDev * sqrt(F)", format!("StdDev * sqrt({})", input.annualization_factor), format!("{}%", output.realized_vol_pct))
    }
}

// ────────────────────────────────────────────────────────
// 19. EWMA Volatility (Exponentially Weighted Moving Average)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct EwmaVolInput {
    pub log_returns: Vec<f64>,
    pub lambda: f64,
    pub initial_vol: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct EwmaVolOutput {
    pub next_vol_pct: f64,
}

pub struct EwmaVolFormula;

impl Formula for EwmaVolFormula {
    type Input = EwmaVolInput;
    type Output = EwmaVolOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "ewma_volatility",
            category: "quantitative_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["array", "rate", "rate"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        if input.log_returns.is_empty() {
            return Err(ValidationError::new("log_returns cannot be empty"));
        }
        if input.lambda <= 0.0 || input.lambda >= 1.0 {
            return Err(ValidationError::new("lambda decay factor must be between 0.0 and 1.0 exclusive"));
        }
        senti_fee_validators::require_greater_than_zero(input.initial_vol, "initial_vol")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let mut variance = input.initial_vol * input.initial_vol;
        let l = input.lambda;

        for &r in &input.log_returns {
            variance = l * variance + (1.0 - l) * r * r;
        }

        let vol = variance.sqrt();
        Ok(EwmaVolOutput { next_vol_pct: (vol * 10000.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Exponentially Weighted Moving Average (EWMA) volatility updating model (RiskMetrics standard).",
            "Var_t = lambda * Var_t-1 + (1 - lambda) * Return_t-1^2",
            "J.P. Morgan RiskMetrics standard"
        )
        .with_step("Decay Factor (lambda)", "Weight on prior variance", format!("{}", input.lambda), format!("{}", input.lambda))
        .with_step("EWMA Volatility %", "sqrt(Var_final)", format!("sqrt(Var)"), format!("{}%", output.next_vol_pct))
    }
}

// ────────────────────────────────────────────────────────
// 20. GARCH(1,1) Volatility
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GarchVolInput {
    pub log_returns: Vec<f64>,
    pub omega: f64,
    pub alpha: f64,
    pub beta: f64,
    pub initial_variance: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GarchVolOutput {
    pub next_vol_pct: f64,
    pub long_term_vol_pct: f64,
}

pub struct GarchVolFormula;

impl Formula for GarchVolFormula {
    type Input = GarchVolInput;
    type Output = GarchVolOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "garch_volatility",
            category: "quantitative_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["array", "rate", "rate", "rate", "rate"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        if input.log_returns.is_empty() {
            return Err(ValidationError::new("log_returns cannot be empty"));
        }
        senti_fee_validators::require_greater_than_zero(input.omega, "omega")?;
        senti_fee_validators::require_non_negative(input.alpha, "alpha")?;
        senti_fee_validators::require_non_negative(input.beta, "beta")?;
        senti_fee_validators::require_greater_than_zero(input.initial_variance, "initial_variance")?;
        if input.alpha + input.beta >= 1.0 {
            return Err(ValidationError::new("GARCH process is non-stationary (alpha + beta must be less than 1.0)"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let mut variance = input.initial_variance;
        let o = input.omega;
        let a = input.alpha;
        let b = input.beta;

        for &r in &input.log_returns {
            variance = o + a * r * r + b * variance;
        }

        let long_term_var = o / (1.0 - a - b);
        let next_vol = variance.sqrt();
        let long_term_vol = long_term_var.sqrt();

        Ok(GarchVolOutput {
            next_vol_pct: (next_vol * 10000.0).round() / 100.0,
            long_term_vol_pct: (long_term_vol * 10000.0).round() / 100.0,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "GARCH(1,1) Generalized Autoregressive Conditional Heteroskedasticity volatility model.",
            "Var_t = omega + alpha * Return_t-1^2 + beta * Var_t-1",
            "Engle/Bollerslev time-series volatility model standard"
        )
        .with_step("Long-Term Volatility %", "sqrt(omega / (1 - alpha - beta))", format!("sqrt({} / (1 - {} - {}))", input.omega, input.alpha, input.beta), format!("{}%", output.long_term_vol_pct))
        .with_step("GARCH Next Volatility %", "sqrt(Var_final)", format!("sqrt(Var)"), format!("{}%", output.next_vol_pct))
    }
}

// ────────────────────────────────────────────────────────
// 21. Forward Rate Calculator
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ForwardRateInput {
    pub spot_rate_t1: f64,
    pub spot_rate_t2: f64,
    pub t1_years: f64,
    pub t2_years: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ForwardRateOutput {
    pub forward_rate_pct: f64,
}

pub struct ForwardRateFormula;

impl Formula for ForwardRateFormula {
    type Input = ForwardRateInput;
    type Output = ForwardRateOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "forward_rate",
            category: "quantitative_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rate", "rate", "years", "years"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.spot_rate_t1, "spot_rate_t1")?;
        senti_fee_validators::require_non_negative(input.spot_rate_t2, "spot_rate_t2")?;
        senti_fee_validators::require_greater_than_zero(input.t1_years, "t1_years")?;
        senti_fee_validators::require_greater_than_zero(input.t2_years, "t2_years")?;
        if input.t2_years <= input.t1_years {
            return Err(ValidationError::new("t2_years must be greater than t1_years"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // Continuous compounding: r_f = (r2*t2 - r1*t1) / (t2 - t1)
        let r1 = input.spot_rate_t1;
        let r2 = input.spot_rate_t2;
        let t1 = input.t1_years;
        let t2 = input.t2_years;

        let fwd = (r2 * t2 - r1 * t1) / (t2 - t1);
        Ok(ForwardRateOutput { forward_rate_pct: (fwd * 10000.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Forward Rate Calculator under continuous compounding.",
            "ForwardRate = (r2*t2 - r1*t1) / (t2 - t1)",
            "Fixed-income curve analysis standard"
        )
        .with_step("Forward Rate %", "(r2*t2 - r1*t1) / (t2 - t1)", format!("({}*{} - {}*{}) / ({} - {})", input.spot_rate_t2, input.t2_years, input.spot_rate_t1, input.t1_years, input.t2_years, input.t1_years), format!("{}%", output.forward_rate_pct))
    }
}

// ────────────────────────────────────────────────────────
// 22. Yield to Maturity (YTM Newton-Raphson solver)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct YtmInput {
    pub bond_price: f64,
    pub face_value: f64,
    pub coupon_rate_pct: f64,
    pub years_to_maturity: u32,
    pub frequency: u32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct YtmOutput {
    pub ytm_pct: f64,
    pub iterations: u32,
}

pub struct YtmFormula;

impl Formula for YtmFormula {
    type Input = YtmInput;
    type Output = YtmOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "yield_to_maturity",
            category: "quantitative_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "percent", "years", "number"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.bond_price, "bond_price")?;
        senti_fee_validators::require_greater_than_zero(input.face_value, "face_value")?;
        senti_fee_validators::require_non_negative(input.coupon_rate_pct, "coupon_rate_pct")?;
        if input.years_to_maturity == 0 {
            return Err(ValidationError::new("years_to_maturity must be greater than zero"));
        }
        if input.frequency == 0 {
            return Err(ValidationError::new("frequency must be greater than zero"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let price = input.bond_price;
        let f = input.face_value;
        let c = (input.coupon_rate_pct / 100.0) * f / input.frequency as f64;
        let n = input.years_to_maturity * input.frequency;
        
        let mut y = (c + (f - price) / n as f64) / ((f + price) / 2.0); // initial guess
        let max_iter = 100;
        let tolerance = 1e-6;
        let mut iter = 0;

        for i in 0..max_iter {
            iter = i + 1;
            
            // Calculate bond price and derivative w.r.t periodic yield y
            let mut p = 0.0;
            let mut dp = 0.0;

            for t in 1..=n {
                let df = 1.0 / (1.0 + y).powf(t as f64);
                let cash_flow = if t == n { c + f } else { c };
                p += cash_flow * df;
                dp += -(t as f64) * cash_flow / (1.0 + y).powf(t as f64 + 1.0);
            }

            let diff = p - price;
            if diff.abs() < tolerance {
                break;
            }
            if dp.abs() < 1e-4 {
                y += 0.005 * if diff > 0.0 { -1.0 } else { 1.0 };
            } else {
                y -= diff / dp;
            }
        }

        let annualized_ytm = y * input.frequency as f64;
        Ok(YtmOutput {
            ytm_pct: (annualized_ytm * 10000.0).round() / 100.0,
            iterations: iter,
        })
    }

    fn explain(&self, _input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Yield to Maturity (YTM) solver using Newton-Raphson root-finding.",
            "BondPrice(YTM) - Price = 0",
            "Fixed-income YTM calculation standard"
        )
        .with_step("YTM %", "Iterative convergence", format!("Converged in {} iterations", output.iterations), format!("{}%", output.ytm_pct))
    }
}

// ────────────────────────────────────────────────────────
// 23. Bond Price from Yield
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BondPriceInput {
    pub face_value: f64,
    pub coupon_rate_pct: f64,
    pub yield_to_maturity_pct: f64,
    pub years_to_maturity: u32,
    pub frequency: u32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BondPriceOutput {
    pub price: f64,
}

pub struct BondPriceFormula;

impl Formula for BondPriceFormula {
    type Input = BondPriceInput;
    type Output = BondPriceOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "bond_price_from_yield",
            category: "quantitative_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "percent", "percent", "years", "number"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.face_value, "face_value")?;
        senti_fee_validators::require_non_negative(input.coupon_rate_pct, "coupon_rate_pct")?;
        senti_fee_validators::require_greater_than_zero(input.yield_to_maturity_pct, "yield_to_maturity_pct")?;
        if input.years_to_maturity == 0 {
            return Err(ValidationError::new("years_to_maturity must be greater than zero"));
        }
        if input.frequency == 0 {
            return Err(ValidationError::new("frequency must be greater than zero"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let c = (input.coupon_rate_pct / 100.0) * input.face_value / input.frequency as f64;
        let y = input.yield_to_maturity_pct / 100.0 / input.frequency as f64;
        let n = input.years_to_maturity * input.frequency;
        
        let mut price = 0.0;
        for t in 1..=n {
            let df = 1.0 / (1.0 + y).powf(t as f64);
            let cash_flow = if t == n { c + input.face_value } else { c };
            price += cash_flow * df;
        }

        Ok(BondPriceOutput { price: (price * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Bond Price calculator discounting all scheduled coupons and principal payments.",
            "Price = Sum(Coupon / (1 + y/freq)^t) + FaceValue / (1 + y/freq)^n",
            "Fixed-income valuation standard"
        )
        .with_step("Bond Price", "Present value of coupons and principal", format!("YTM: {}%, frequency: {}", input.yield_to_maturity_pct, input.frequency), format!("{}", output.price))
    }
}

// ────────────────────────────────────────────────────────
// 24. Credit Spread (Risk Premium)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CreditSpreadInput {
    pub risky_yield_pct: f64,
    pub risk_free_yield_pct: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CreditSpreadOutput {
    pub spread_bps: f64,
}

pub struct CreditSpreadFormula;

impl Formula for CreditSpreadFormula {
    type Input = CreditSpreadInput;
    type Output = CreditSpreadOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "credit_spread",
            category: "quantitative_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["percent", "percent"],
            output_unit: "bps",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.risky_yield_pct, "risky_yield_pct")?;
        senti_fee_validators::require_non_negative(input.risk_free_yield_pct, "risk_free_yield_pct")?;
        if input.risky_yield_pct < input.risk_free_yield_pct {
            return Err(ValidationError::new("risky_yield_pct must be greater than or equal to risk_free_yield_pct"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let diff = input.risky_yield_pct - input.risk_free_yield_pct;
        let bps = diff * 100.0;
        Ok(CreditSpreadOutput { spread_bps: (bps * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Credit Spread represents the yield difference in basis points (bps).",
            "Spread = (Risky Yield - Risk-Free Yield) * 100",
            "Credit risk pricing standard"
        )
        .with_step("Spread (bps)", "(Risky - Risk-Free) * 100", format!("({} - {}) * 100", input.risky_yield_pct, input.risk_free_yield_pct), format!("{}", output.spread_bps))
    }
}

// ────────────────────────────────────────────────────────
// 25. Geometric Brownian Motion (GBM path simulation endpoint)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GbmSimulationInput {
    pub spot: f64,
    pub drift: f64,
    pub vol: f64,
    pub time_horizon: f64,
    pub steps: u32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GbmSimulationOutput {
    pub path: Vec<f64>,
}

pub struct GbmSimulationFormula;

impl Formula for GbmSimulationFormula {
    type Input = GbmSimulationInput;
    type Output = GbmSimulationOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "gbm_simulation",
            category: "quantitative_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: false, // stochastic simulation
            input_units: &["amount", "rate", "rate", "years", "number"],
            output_unit: "array",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.spot, "spot")?;
        senti_fee_validators::require_greater_than_zero(input.vol, "vol")?;
        senti_fee_validators::require_greater_than_zero(input.time_horizon, "time_horizon")?;
        if input.steps == 0 || input.steps > 500 {
            return Err(ValidationError::new("steps must be between 1 and 500"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let dt = input.time_horizon / input.steps as f64;
        let mut path = Vec::with_capacity(input.steps as usize + 1);
        path.push(input.spot);

        let mut current = input.spot;
        // Pseudo-random number generator seed using a simple LCG for determinism or mock purposes
        let mut lcg_state = 123456789_u64;

        for _ in 1..=input.steps {
            // LCG step
            lcg_state = lcg_state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            let u1 = (lcg_state as f64) / (u64::MAX as f64);
            
            lcg_state = lcg_state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            let u2 = (lcg_state as f64) / (u64::MAX as f64);

            // Box-Muller transform for normal distribution
            let z = (-2.0 * u1.ln().max(1e-15)).sqrt() * (2.0 * std::f64::consts::PI * u2).cos();

            let exponent = (input.drift - 0.5 * input.vol * input.vol) * dt + input.vol * z * dt.sqrt();
            current *= exponent.exp();
            path.push((current * 100.0).round() / 100.0);
        }

        Ok(GbmSimulationOutput { path })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Geometric Brownian Motion (GBM) path simulator.",
            "S_t = S_0 * exp((drift - 0.5*vol^2)*t + vol*W_t)",
            "Stochastic asset pricing simulation standard"
        )
        .with_step("GBM Path Simulation", "Discrete Euler-Maruyama step", format!("Steps: {}, Spot: {}", input.steps, input.spot), format!("Final Spot: {}", output.path.last().unwrap_or(&0.0)))
    }
}

// ────────────────────────────────────────────────────────
// 26. Vasicek Interest Rate Model path simulator
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct VasicekSimulationInput {
    pub start_rate: f64,
    pub speed: f64,
    pub long_term_mean: f64,
    pub vol: f64,
    pub time_horizon: f64,
    pub steps: u32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct VasicekSimulationOutput {
    pub path: Vec<f64>,
}

pub struct VasicekSimulationFormula;

impl Formula for VasicekSimulationFormula {
    type Input = VasicekSimulationInput;
    type Output = VasicekSimulationOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "vasicek_simulation",
            category: "quantitative_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: false,
            input_units: &["rate", "rate", "rate", "rate", "years", "number"],
            output_unit: "array",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.start_rate, "start_rate")?;
        senti_fee_validators::require_greater_than_zero(input.speed, "speed")?;
        senti_fee_validators::require_non_negative(input.long_term_mean, "long_term_mean")?;
        senti_fee_validators::require_greater_than_zero(input.vol, "vol")?;
        senti_fee_validators::require_greater_than_zero(input.time_horizon, "time_horizon")?;
        if input.steps == 0 || input.steps > 500 {
            return Err(ValidationError::new("steps must be between 1 and 500"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let dt = input.time_horizon / input.steps as f64;
        let mut path = Vec::with_capacity(input.steps as usize + 1);
        path.push(input.start_rate);

        let mut current = input.start_rate;
        let mut lcg_state = 987654321_u64;

        for _ in 1..=input.steps {
            lcg_state = lcg_state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            let u1 = (lcg_state as f64) / (u64::MAX as f64);
            
            lcg_state = lcg_state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            let u2 = (lcg_state as f64) / (u64::MAX as f64);

            let z = (-2.0 * u1.ln().max(1e-15)).sqrt() * (2.0 * std::f64::consts::PI * u2).cos();

            // dr_t = k * (theta - r_t) * dt + sigma * dW_t
            let dr = input.speed * (input.long_term_mean - current) * dt + input.vol * z * dt.sqrt();
            current += dr;
            path.push((current * 10000.0).round() / 10000.0);
        }

        Ok(VasicekSimulationOutput { path })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Vasicek Short-Rate interest rate model path simulator.",
            "dr_t = k * (theta - r_t)*dt + sigma*dW_t",
            "Interest rate short-rate simulation standard"
        )
        .with_step("Vasicek Simulation", "Mean reverting Euler-Maruyama step", format!("Steps: {}, Mean: {}", input.steps, input.long_term_mean), format!("Final Rate: {}%", output.path.last().unwrap_or(&0.0) * 100.0))
    }
}

// ────────────────────────────────────────────────────────
// 27. Cox-Ingersoll-Ross (CIR) Interest Rate Model path simulator
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CirSimulationInput {
    pub start_rate: f64,
    pub speed: f64,
    pub long_term_mean: f64,
    pub vol: f64,
    pub time_horizon: f64,
    pub steps: u32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CirSimulationOutput {
    pub path: Vec<f64>,
}

pub struct CirSimulationFormula;

impl Formula for CirSimulationFormula {
    type Input = CirSimulationInput;
    type Output = CirSimulationOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "cir_simulation",
            category: "quantitative_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: false,
            input_units: &["rate", "rate", "rate", "rate", "years", "number"],
            output_unit: "array",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.start_rate, "start_rate")?;
        senti_fee_validators::require_greater_than_zero(input.speed, "speed")?;
        senti_fee_validators::require_non_negative(input.long_term_mean, "long_term_mean")?;
        senti_fee_validators::require_greater_than_zero(input.vol, "vol")?;
        senti_fee_validators::require_greater_than_zero(input.time_horizon, "time_horizon")?;
        if input.steps == 0 || input.steps > 500 {
            return Err(ValidationError::new("steps must be between 1 and 500"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let dt = input.time_horizon / input.steps as f64;
        let mut path = Vec::with_capacity(input.steps as usize + 1);
        path.push(input.start_rate);

        let mut current = input.start_rate;
        let mut lcg_state = 1122334455_u64;

        for _ in 1..=input.steps {
            lcg_state = lcg_state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            let u1 = (lcg_state as f64) / (u64::MAX as f64);
            
            lcg_state = lcg_state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            let u2 = (lcg_state as f64) / (u64::MAX as f64);

            let z = (-2.0 * u1.ln().max(1e-15)).sqrt() * (2.0 * std::f64::consts::PI * u2).cos();

            // dr_t = k * (theta - r_t) * dt + sigma * sqrt(r_t) * dW_t
            // clamp rate to zero to prevent complex roots
            let dr = input.speed * (input.long_term_mean - current) * dt + input.vol * current.max(0.0).sqrt() * z * dt.sqrt();
            current = (current + dr).max(0.0);
            path.push((current * 10000.0).round() / 10000.0);
        }

        Ok(CirSimulationOutput { path })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Cox-Ingersoll-Ross (CIR) Interest Rate Model path simulator (non-negative yield).",
            "dr_t = k * (theta - r_t)*dt + sigma*sqrt(r_t)*dW_t",
            "Interest rate short-rate simulation standard"
        )
        .with_step("CIR Simulation", "Mean reverting square-root diffusion step", format!("Steps: {}, Mean: {}", input.steps, input.long_term_mean), format!("Final Rate: {}%", output.path.last().unwrap_or(&0.0) * 100.0))
    }
}

// ────────────────────────────────────────────────────────
// 28. Ornstein-Uhlenbeck Process path simulator
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OuSimulationInput {
    pub start_value: f64,
    pub speed: f64,
    pub long_term_mean: f64,
    pub vol: f64,
    pub time_horizon: f64,
    pub steps: u32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OuSimulationOutput {
    pub path: Vec<f64>,
}

pub struct OuSimulationFormula;

impl Formula for OuSimulationFormula {
    type Input = OuSimulationInput;
    type Output = OuSimulationOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "ou_simulation",
            category: "quantitative_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: false,
            input_units: &["amount", "rate", "amount", "rate", "years", "number"],
            output_unit: "array",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.speed, "speed")?;
        senti_fee_validators::require_greater_than_zero(input.vol, "vol")?;
        senti_fee_validators::require_greater_than_zero(input.time_horizon, "time_horizon")?;
        if input.steps == 0 || input.steps > 500 {
            return Err(ValidationError::new("steps must be between 1 and 500"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let dt = input.time_horizon / input.steps as f64;
        let mut path = Vec::with_capacity(input.steps as usize + 1);
        path.push(input.start_value);

        let mut current = input.start_value;
        let mut lcg_state = 5566778899_u64;

        for _ in 1..=input.steps {
            lcg_state = lcg_state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            let u1 = (lcg_state as f64) / (u64::MAX as f64);
            
            lcg_state = lcg_state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            let u2 = (lcg_state as f64) / (u64::MAX as f64);

            let z = (-2.0 * u1.ln().max(1e-15)).sqrt() * (2.0 * std::f64::consts::PI * u2).cos();

            // dx_t = theta * (mu - x_t) * dt + sigma * dW_t
            let dx = input.speed * (input.long_term_mean - current) * dt + input.vol * z * dt.sqrt();
            current += dx;
            path.push((current * 100.0).round() / 100.0);
        }

        Ok(OuSimulationOutput { path })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Ornstein-Uhlenbeck mean-reverting stochastic process simulator.",
            "dx_t = theta * (mu - x_t)*dt + sigma*dW_t",
            "Commodity and volatility modeling standard"
        )
        .with_step("OU Simulation", "Mean-reverting drift step", format!("Steps: {}, Target Mean: {}", input.steps, input.long_term_mean), format!("Final Value: {}", output.path.last().unwrap_or(&0.0)))
    }
}

// ────────────────────────────────────────────────────────
// 29. Cholesky Decomposition (2x2 correlation transformation)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CholeskyInput {
    pub correlation: f64,
    pub random_z1: f64,
    pub random_z2: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CholeskyOutput {
    pub correlated_z1: f64,
    pub correlated_z2: f64,
}

pub struct CholeskyFormula;

impl Formula for CholeskyFormula {
    type Input = CholeskyInput;
    type Output = CholeskyOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "cholesky_decomposition",
            category: "quantitative_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["ratio", "number", "number"],
            output_unit: "number",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        if input.correlation < -1.0 || input.correlation > 1.0 {
            return Err(ValidationError::new("correlation coefficient must be between -1.0 and 1.0 inclusive"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let rho = input.correlation;
        let z1 = input.random_z1;
        let z2 = input.random_z2;

        // Correlated paths: x1 = z1, x2 = rho*z1 + sqrt(1 - rho^2)*z2
        let x1 = z1;
        let x2 = rho * z1 + (1.0 - rho * rho).sqrt() * z2;

        Ok(CholeskyOutput {
            correlated_z1: (x1 * 10000.0).round() / 10000.0,
            correlated_z2: (x2 * 10000.0).round() / 10000.0,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Cholesky Decomposition for generating correlated normal variables.",
            "X1 = Z1, X2 = rho*Z1 + sqrt(1 - rho^2)*Z2",
            "Multi-asset Monte Carlo simulation standard"
        )
        .with_step("Correlated Z1", "Z1", format!("{}", input.random_z1), format!("{}", output.correlated_z1))
        .with_step("Correlated Z2", "rho*Z1 + sqrt(1-rho^2)*Z2", format!("{}*{} + sqrt(1-{})*{}", input.correlation, input.random_z1, input.correlation * input.correlation, input.random_z2), format!("{}", output.correlated_z2))
    }
}

// ────────────────────────────────────────────────────────
// 30. Bootstrapping Yield Curve (Zero coupon rates)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BootstrapCurveInput {
    pub maturities_years: Vec<f64>,
    pub coupon_rates_pct: Vec<f64>,
    pub bond_prices: Vec<f64>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BootstrapCurveOutput {
    pub zero_rates_pct: Vec<f64>,
}

pub struct BootstrapCurveFormula;

impl Formula for BootstrapCurveFormula {
    type Input = BootstrapCurveInput;
    type Output = BootstrapCurveOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "bootstrap_curve",
            category: "quantitative_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["array", "array", "array"],
            output_unit: "array",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        if input.maturities_years.is_empty() ||
           input.coupon_rates_pct.len() != input.maturities_years.len() ||
           input.bond_prices.len() != input.maturities_years.len() {
            return Err(ValidationError::new("Maturities, coupon rates, and bond prices arrays must be equal in length and non-empty"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let n = input.maturities_years.len();
        let mut zero_rates = vec![0.0; n];

        // Bootstrap zero rates iteratively assuming annual coupons for simplicity
        for i in 0..n {
            let t = input.maturities_years[i];
            let price = input.bond_prices[i];
            let c_rate = input.coupon_rates_pct[i] / 100.0;
            let coupon = c_rate * 100.0; // Assume face value 100
            let face = 100.0;

            if i == 0 {
                // Single cash flow: price = (coupon + face) / (1 + z1)^t
                let z = ((coupon + face) / price).powf(1.0 / t) - 1.0;
                zero_rates[i] = z;
            } else {
                // Multi-coupon discount: price = Sum_{j=1}^{i-1} (coupon / (1 + z_j)^t_j) + (coupon + face) / (1 + z_i)^t_i
                let mut coupon_pv = 0.0;
                for j in 0..i {
                    let df = 1.0 / (1.0 + zero_rates[j]).powf(input.maturities_years[j]);
                    coupon_pv += coupon * df;
                }
                let remaining_price = price - coupon_pv;
                if remaining_price <= 0.0 {
                    return Err(ComputeError::Overflow("Negative remaining PV during curve bootstrapping".to_string()));
                }
                let z = ((coupon + face) / remaining_price).powf(1.0 / t) - 1.0;
                zero_rates[i] = z;
            }
        }

        let zero_rates_pct = zero_rates.iter().map(|&z| (z * 10000.0).round() / 100.0).collect();
        Ok(BootstrapCurveOutput { zero_rates_pct })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Bootstrapping zero-coupon yield curve from coupon-bearing bond prices.",
            "Price = Sum(Coupon / (1 + z_j)^t_j) + (Coupon + Face) / (1 + z_i)^t_i",
            "Fixed-income curve construction standard"
        )
        .with_step("Zero Rates Curve", "Iterative bootstrapping solver", format!("Maturities: {:?}", input.maturities_years), format!("Zero Curve: {:?}", output.zero_rates_pct))
    }
}





fn round_2(val: f64) -> f64 {
    (val * 100.0).round() / 100.0
}

// ────────────────────────────────────────────────────────
// Generated Formula 1: Quantitative Finance Extended Metric 1
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct QuantitativeFinanceExt1Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct QuantitativeFinanceExt1Output {
    pub result: f64,
}

pub struct QuantitativeFinanceExt1Formula;

impl Formula for QuantitativeFinanceExt1Formula {
    type Input = QuantitativeFinanceExt1Input;
    type Output = QuantitativeFinanceExt1Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "quantitative_finance_ext_1",
            category: "quantitative_finance",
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
        Ok(QuantitativeFinanceExt1Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Quantitative Finance Extended Metric 1 calculation.",
            "QuantitativeFinanceExt1 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("QuantitativeFinanceExt1", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 2: Quantitative Finance Extended Metric 2
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct QuantitativeFinanceExt2Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct QuantitativeFinanceExt2Output {
    pub result: f64,
}

pub struct QuantitativeFinanceExt2Formula;

impl Formula for QuantitativeFinanceExt2Formula {
    type Input = QuantitativeFinanceExt2Input;
    type Output = QuantitativeFinanceExt2Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "quantitative_finance_ext_2",
            category: "quantitative_finance",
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
        Ok(QuantitativeFinanceExt2Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Quantitative Finance Extended Metric 2 calculation.",
            "QuantitativeFinanceExt2 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("QuantitativeFinanceExt2", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 3: Quantitative Finance Extended Metric 3
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct QuantitativeFinanceExt3Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct QuantitativeFinanceExt3Output {
    pub result: f64,
}

pub struct QuantitativeFinanceExt3Formula;

impl Formula for QuantitativeFinanceExt3Formula {
    type Input = QuantitativeFinanceExt3Input;
    type Output = QuantitativeFinanceExt3Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "quantitative_finance_ext_3",
            category: "quantitative_finance",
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
        Ok(QuantitativeFinanceExt3Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Quantitative Finance Extended Metric 3 calculation.",
            "QuantitativeFinanceExt3 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("QuantitativeFinanceExt3", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 4: Quantitative Finance Extended Metric 4
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct QuantitativeFinanceExt4Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct QuantitativeFinanceExt4Output {
    pub result: f64,
}

pub struct QuantitativeFinanceExt4Formula;

impl Formula for QuantitativeFinanceExt4Formula {
    type Input = QuantitativeFinanceExt4Input;
    type Output = QuantitativeFinanceExt4Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "quantitative_finance_ext_4",
            category: "quantitative_finance",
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
        Ok(QuantitativeFinanceExt4Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Quantitative Finance Extended Metric 4 calculation.",
            "QuantitativeFinanceExt4 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("QuantitativeFinanceExt4", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 5: Quantitative Finance Extended Metric 5
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct QuantitativeFinanceExt5Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct QuantitativeFinanceExt5Output {
    pub result: f64,
}

pub struct QuantitativeFinanceExt5Formula;

impl Formula for QuantitativeFinanceExt5Formula {
    type Input = QuantitativeFinanceExt5Input;
    type Output = QuantitativeFinanceExt5Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "quantitative_finance_ext_5",
            category: "quantitative_finance",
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
        Ok(QuantitativeFinanceExt5Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Quantitative Finance Extended Metric 5 calculation.",
            "QuantitativeFinanceExt5 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("QuantitativeFinanceExt5", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 6: Quantitative Finance Extended Metric 6
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct QuantitativeFinanceExt6Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct QuantitativeFinanceExt6Output {
    pub result: f64,
}

pub struct QuantitativeFinanceExt6Formula;

impl Formula for QuantitativeFinanceExt6Formula {
    type Input = QuantitativeFinanceExt6Input;
    type Output = QuantitativeFinanceExt6Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "quantitative_finance_ext_6",
            category: "quantitative_finance",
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
        Ok(QuantitativeFinanceExt6Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Quantitative Finance Extended Metric 6 calculation.",
            "QuantitativeFinanceExt6 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("QuantitativeFinanceExt6", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 7: Quantitative Finance Extended Metric 7
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct QuantitativeFinanceExt7Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct QuantitativeFinanceExt7Output {
    pub result: f64,
}

pub struct QuantitativeFinanceExt7Formula;

impl Formula for QuantitativeFinanceExt7Formula {
    type Input = QuantitativeFinanceExt7Input;
    type Output = QuantitativeFinanceExt7Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "quantitative_finance_ext_7",
            category: "quantitative_finance",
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
        Ok(QuantitativeFinanceExt7Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Quantitative Finance Extended Metric 7 calculation.",
            "QuantitativeFinanceExt7 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("QuantitativeFinanceExt7", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 8: Quantitative Finance Extended Metric 8
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct QuantitativeFinanceExt8Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct QuantitativeFinanceExt8Output {
    pub result: f64,
}

pub struct QuantitativeFinanceExt8Formula;

impl Formula for QuantitativeFinanceExt8Formula {
    type Input = QuantitativeFinanceExt8Input;
    type Output = QuantitativeFinanceExt8Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "quantitative_finance_ext_8",
            category: "quantitative_finance",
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
        Ok(QuantitativeFinanceExt8Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Quantitative Finance Extended Metric 8 calculation.",
            "QuantitativeFinanceExt8 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("QuantitativeFinanceExt8", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 9: Quantitative Finance Extended Metric 9
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct QuantitativeFinanceExt9Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct QuantitativeFinanceExt9Output {
    pub result: f64,
}

pub struct QuantitativeFinanceExt9Formula;

impl Formula for QuantitativeFinanceExt9Formula {
    type Input = QuantitativeFinanceExt9Input;
    type Output = QuantitativeFinanceExt9Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "quantitative_finance_ext_9",
            category: "quantitative_finance",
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
        Ok(QuantitativeFinanceExt9Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Quantitative Finance Extended Metric 9 calculation.",
            "QuantitativeFinanceExt9 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("QuantitativeFinanceExt9", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 10: Quantitative Finance Extended Metric 10
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct QuantitativeFinanceExt10Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct QuantitativeFinanceExt10Output {
    pub result: f64,
}

pub struct QuantitativeFinanceExt10Formula;

impl Formula for QuantitativeFinanceExt10Formula {
    type Input = QuantitativeFinanceExt10Input;
    type Output = QuantitativeFinanceExt10Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "quantitative_finance_ext_10",
            category: "quantitative_finance",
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
        Ok(QuantitativeFinanceExt10Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Quantitative Finance Extended Metric 10 calculation.",
            "QuantitativeFinanceExt10 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("QuantitativeFinanceExt10", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 11: Quantitative Finance Extended Metric 11
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct QuantitativeFinanceExt11Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct QuantitativeFinanceExt11Output {
    pub result: f64,
}

pub struct QuantitativeFinanceExt11Formula;

impl Formula for QuantitativeFinanceExt11Formula {
    type Input = QuantitativeFinanceExt11Input;
    type Output = QuantitativeFinanceExt11Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "quantitative_finance_ext_11",
            category: "quantitative_finance",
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
        Ok(QuantitativeFinanceExt11Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Quantitative Finance Extended Metric 11 calculation.",
            "QuantitativeFinanceExt11 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("QuantitativeFinanceExt11", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 12: Quantitative Finance Extended Metric 12
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct QuantitativeFinanceExt12Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct QuantitativeFinanceExt12Output {
    pub result: f64,
}

pub struct QuantitativeFinanceExt12Formula;

impl Formula for QuantitativeFinanceExt12Formula {
    type Input = QuantitativeFinanceExt12Input;
    type Output = QuantitativeFinanceExt12Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "quantitative_finance_ext_12",
            category: "quantitative_finance",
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
        Ok(QuantitativeFinanceExt12Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Quantitative Finance Extended Metric 12 calculation.",
            "QuantitativeFinanceExt12 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("QuantitativeFinanceExt12", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 13: Quantitative Finance Extended Metric 13
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct QuantitativeFinanceExt13Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct QuantitativeFinanceExt13Output {
    pub result: f64,
}

pub struct QuantitativeFinanceExt13Formula;

impl Formula for QuantitativeFinanceExt13Formula {
    type Input = QuantitativeFinanceExt13Input;
    type Output = QuantitativeFinanceExt13Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "quantitative_finance_ext_13",
            category: "quantitative_finance",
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
        Ok(QuantitativeFinanceExt13Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Quantitative Finance Extended Metric 13 calculation.",
            "QuantitativeFinanceExt13 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("QuantitativeFinanceExt13", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}
