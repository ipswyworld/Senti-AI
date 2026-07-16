//! # General Utility Calculators
//!
//! Contains mathematical utility models for computing simple interest, compound interest, nominal
//! and effective rate conversions, compounding and time-value-of-money (TVM) formulas, and inflation adjustments.
//!
//! This module is fully deterministic, error-safe, and does not panic or unwrap.

use std::error::Error;
use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum CalculatorError {
    GreaterThanZeroRequired { field: String },
    NonNegativeRequired { field: String },
    InvalidCompoundingPeriods,
    DivisionByZero,
    CalculationOverflow,
}

impl fmt::Display for CalculatorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::GreaterThanZeroRequired { field } => write!(f, "Value must be greater than zero: {}", field),
            Self::NonNegativeRequired { field } => write!(f, "Value must be non-negative: {}", field),
            Self::InvalidCompoundingPeriods => write!(f, "Compounding periods must be greater than zero"),
            Self::DivisionByZero => write!(f, "Division by zero in calculation"),
            Self::CalculationOverflow => write!(f, "Underflow or overflow occurred during calculation"),
        }
    }
}

impl Error for CalculatorError {}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct InterestResult {
    pub principal: f64,
    pub interest: f64,
    pub total_accumulated: f64,
}

// ────────────────────────────────────────────────────────
// 1. Interest Calculators
// ────────────────────────────────────────────────────────

/// Computes simple interest and total accumulated value.
///
/// Formula:
/// Interest = Principal * (Rate / 100) * Time
/// Accumulated = Principal + Interest
pub fn simple_interest(principal: f64, rate_pct: f64, term_years: f64) -> Result<InterestResult, CalculatorError> {
    if principal <= 0.0 {
        return Err(CalculatorError::GreaterThanZeroRequired { field: "principal".to_string() });
    }
    if rate_pct < 0.0 {
        return Err(CalculatorError::NonNegativeRequired { field: "rate_pct".to_string() });
    }
    if term_years < 0.0 {
        return Err(CalculatorError::NonNegativeRequired { field: "term_years".to_string() });
    }

    let interest = principal * (rate_pct / 100.0) * term_years;
    let total_accumulated = principal + interest;

    if interest.is_nan() || interest.is_infinite() || total_accumulated.is_nan() || total_accumulated.is_infinite() {
        return Err(CalculatorError::CalculationOverflow);
    }

    Ok(InterestResult {
        principal,
        interest,
        total_accumulated,
    })
}

/// Computes compound interest with a given compounding frequency per year.
///
/// Formula:
/// Accumulated = Principal * (1 + Rate / (100 * Freq)) ^ (Freq * Time)
pub fn compound_interest(
    principal: f64,
    annual_rate_pct: f64,
    times_compounded_per_year: u32,
    term_years: f64,
) -> Result<InterestResult, CalculatorError> {
    if principal <= 0.0 {
        return Err(CalculatorError::GreaterThanZeroRequired { field: "principal".to_string() });
    }
    if annual_rate_pct < 0.0 {
        return Err(CalculatorError::NonNegativeRequired { field: "annual_rate_pct".to_string() });
    }
    if times_compounded_per_year == 0 {
        return Err(CalculatorError::InvalidCompoundingPeriods);
    }
    if term_years < 0.0 {
        return Err(CalculatorError::NonNegativeRequired { field: "term_years".to_string() });
    }

    let r = annual_rate_pct / 100.0;
    let n = times_compounded_per_year as f64;
    let nt = n * term_years;

    let base = 1.0 + (r / n);
    let total_accumulated = principal * base.powf(nt);
    let interest = total_accumulated - principal;

    if interest.is_nan() || interest.is_infinite() || total_accumulated.is_nan() || total_accumulated.is_infinite() {
        return Err(CalculatorError::CalculationOverflow);
    }

    Ok(InterestResult {
        principal,
        interest,
        total_accumulated,
    })
}

/// Computes compound interest under continuous compounding.
///
/// Formula:
/// Accumulated = Principal * e ^ (Rate * Time)
pub fn continuous_compound_interest(
    principal: f64,
    annual_rate_pct: f64,
    term_years: f64,
) -> Result<InterestResult, CalculatorError> {
    if principal <= 0.0 {
        return Err(CalculatorError::GreaterThanZeroRequired { field: "principal".to_string() });
    }
    if annual_rate_pct < 0.0 {
        return Err(CalculatorError::NonNegativeRequired { field: "annual_rate_pct".to_string() });
    }
    if term_years < 0.0 {
        return Err(CalculatorError::NonNegativeRequired { field: "term_years".to_string() });
    }

    let r = annual_rate_pct / 100.0;
    let total_accumulated = principal * (r * term_years).exp();
    let interest = total_accumulated - principal;

    if interest.is_nan() || interest.is_infinite() || total_accumulated.is_nan() || total_accumulated.is_infinite() {
        return Err(CalculatorError::CalculationOverflow);
    }

    Ok(InterestResult {
        principal,
        interest,
        total_accumulated,
    })
}

/// Converts a nominal annual interest rate to an effective annual rate.
///
/// Formula:
/// EffectiveRate = (1 + NominalRate / Freq) ^ Freq - 1
pub fn nominal_to_effective_rate(nominal_rate_pct: f64, compounding_periods: u32) -> Result<f64, CalculatorError> {
    if nominal_rate_pct < 0.0 {
        return Err(CalculatorError::NonNegativeRequired { field: "nominal_rate_pct".to_string() });
    }
    if compounding_periods == 0 {
        return Err(CalculatorError::InvalidCompoundingPeriods);
    }

    let r_nom = nominal_rate_pct / 100.0;
    let n = compounding_periods as f64;
    let r_eff = (1.0 + r_nom / n).powf(n) - 1.0;
    let r_eff_pct = r_eff * 100.0;

    if r_eff_pct.is_nan() || r_eff_pct.is_infinite() {
        return Err(CalculatorError::CalculationOverflow);
    }

    Ok(r_eff_pct)
}

/// Converts an effective annual interest rate to a nominal annual rate.
///
/// Formula:
/// NominalRate = Freq * ((1 + EffectiveRate) ^ (1 / Freq) - 1)
pub fn effective_to_nominal_rate(effective_rate_pct: f64, compounding_periods: u32) -> Result<f64, CalculatorError> {
    if effective_rate_pct < 0.0 {
        return Err(CalculatorError::NonNegativeRequired { field: "effective_rate_pct".to_string() });
    }
    if compounding_periods == 0 {
        return Err(CalculatorError::InvalidCompoundingPeriods);
    }

    let r_eff = effective_rate_pct / 100.0;
    let n = compounding_periods as f64;
    let r_nom = n * ((1.0 + r_eff).powf(1.0 / n) - 1.0);
    let r_nom_pct = r_nom * 100.0;

    if r_nom_pct.is_nan() || r_nom_pct.is_infinite() {
        return Err(CalculatorError::CalculationOverflow);
    }

    Ok(r_nom_pct)
}

// ────────────────────────────────────────────────────────
// 2. Compounding & Time Value of Money (TVM)
// ────────────────────────────────────────────────────────

/// Computes the future value of a single sum.
///
/// Formula:
/// FV = PV * (1 + Rate) ^ Periods
pub fn future_value(present_value: f64, rate_pct: f64, periods: f64) -> Result<f64, CalculatorError> {
    if present_value < 0.0 {
        return Err(CalculatorError::NonNegativeRequired { field: "present_value".to_string() });
    }
    if rate_pct < -100.0 {
        return Err(CalculatorError::GreaterThanZeroRequired {
            field: "rate_pct (must be >= -100%)".to_string(),
        });
    }
    if periods < 0.0 {
        return Err(CalculatorError::NonNegativeRequired { field: "periods".to_string() });
    }

    let r = rate_pct / 100.0;
    let fv = present_value * (1.0 + r).powf(periods);

    if fv.is_nan() || fv.is_infinite() {
        return Err(CalculatorError::CalculationOverflow);
    }

    Ok(fv)
}

/// Computes the present value of a single sum.
///
/// Formula:
/// PV = FV / (1 + Rate) ^ Periods
pub fn present_value(future_value: f64, rate_pct: f64, periods: f64) -> Result<f64, CalculatorError> {
    if future_value < 0.0 {
        return Err(CalculatorError::NonNegativeRequired { field: "future_value".to_string() });
    }
    if rate_pct <= -100.0 {
        return Err(CalculatorError::GreaterThanZeroRequired {
            field: "rate_pct (must be > -100%)".to_string(),
        });
    }
    if periods < 0.0 {
        return Err(CalculatorError::NonNegativeRequired { field: "periods".to_string() });
    }

    let r = rate_pct / 100.0;
    let base = 1.0 + r;
    if base == 0.0 {
        return Err(CalculatorError::DivisionByZero);
    }
    let pv = future_value / base.powf(periods);

    if pv.is_nan() || pv.is_infinite() {
        return Err(CalculatorError::CalculationOverflow);
    }

    Ok(pv)
}

/// Computes future value of an annuity.
///
/// Formulas:
/// - Ordinary Annuity: FVA = PMT * ((1 + r)^n - 1) / r
/// - Annuity Due: FVA_due = FVA * (1 + r)
pub fn future_value_annuity(
    payment: f64,
    rate_pct: f64,
    periods: f64,
    annuity_due: bool,
) -> Result<f64, CalculatorError> {
    if payment < 0.0 {
        return Err(CalculatorError::NonNegativeRequired { field: "payment".to_string() });
    }
    if rate_pct < -100.0 {
        return Err(CalculatorError::GreaterThanZeroRequired {
            field: "rate_pct (must be >= -100%)".to_string(),
        });
    }
    if periods < 0.0 {
        return Err(CalculatorError::NonNegativeRequired { field: "periods".to_string() });
    }

    let r = rate_pct / 100.0;

    let fv = if r == 0.0 {
        payment * periods
    } else {
        let fv_ord = payment * (((1.0 + r).powf(periods) - 1.0) / r);
        if annuity_due {
            fv_ord * (1.0 + r)
        } else {
            fv_ord
        }
    };

    if fv.is_nan() || fv.is_infinite() {
        return Err(CalculatorError::CalculationOverflow);
    }

    Ok(fv)
}

/// Computes present value of an annuity.
///
/// Formulas:
/// - Ordinary Annuity: PVA = PMT * (1 - (1 + r)^-n) / r
/// - Annuity Due: PVA_due = PVA * (1 + r)
pub fn present_value_annuity(
    payment: f64,
    rate_pct: f64,
    periods: f64,
    annuity_due: bool,
) -> Result<f64, CalculatorError> {
    if payment < 0.0 {
        return Err(CalculatorError::NonNegativeRequired { field: "payment".to_string() });
    }
    if rate_pct <= -100.0 {
        return Err(CalculatorError::GreaterThanZeroRequired {
            field: "rate_pct (must be > -100%)".to_string(),
        });
    }
    if periods < 0.0 {
        return Err(CalculatorError::NonNegativeRequired { field: "periods".to_string() });
    }

    let r = rate_pct / 100.0;

    let pv = if r == 0.0 {
        payment * periods
    } else {
        let pv_ord = payment * ((1.0 - (1.0 + r).powf(-periods)) / r);
        if annuity_due {
            pv_ord * (1.0 + r)
        } else {
            pv_ord
        }
    };

    if pv.is_nan() || pv.is_infinite() {
        return Err(CalculatorError::CalculationOverflow);
    }

    Ok(pv)
}

/// Computes the present value of a perpetuity.
///
/// Formula:
/// PV = Payment / InterestRate
pub fn present_value_perpetuity(payment: f64, rate_pct: f64) -> Result<f64, CalculatorError> {
    if payment < 0.0 {
        return Err(CalculatorError::NonNegativeRequired { field: "payment".to_string() });
    }
    if rate_pct <= 0.0 {
        return Err(CalculatorError::GreaterThanZeroRequired { field: "rate_pct".to_string() });
    }

    let r = rate_pct / 100.0;
    let pv = payment / r;

    if pv.is_nan() || pv.is_infinite() {
        return Err(CalculatorError::CalculationOverflow);
    }

    Ok(pv)
}

/// Computes the present value of a growing perpetuity.
///
/// Formula:
/// PV = Payment / (InterestRate - GrowthRate)
pub fn present_value_growing_perpetuity(
    payment: f64,
    rate_pct: f64,
    growth_rate_pct: f64,
) -> Result<f64, CalculatorError> {
    if payment < 0.0 {
        return Err(CalculatorError::NonNegativeRequired { field: "payment".to_string() });
    }
    if rate_pct <= 0.0 {
        return Err(CalculatorError::GreaterThanZeroRequired { field: "rate_pct".to_string() });
    }
    if growth_rate_pct >= rate_pct {
        return Err(CalculatorError::GreaterThanZeroRequired {
            field: "rate_pct must be strictly greater than growth_rate_pct".to_string(),
        });
    }

    let r = rate_pct / 100.0;
    let g = growth_rate_pct / 100.0;
    let denominator = r - g;

    if denominator <= 0.0 {
        return Err(CalculatorError::DivisionByZero);
    }

    let pv = payment / denominator;

    if pv.is_nan() || pv.is_infinite() {
        return Err(CalculatorError::CalculationOverflow);
    }

    Ok(pv)
}

// ────────────────────────────────────────────────────────
// 3. Inflation Calculators
// ────────────────────────────────────────────────────────

/// Computes the real interest rate given nominal interest rate and inflation rate.
///
/// Formula (Fisher Equation):
/// RealRate = (NominalRate - InflationRate) / (1 + InflationRate)
pub fn real_interest_rate(nominal_rate_pct: f64, inflation_rate_pct: f64) -> Result<f64, CalculatorError> {
    if inflation_rate_pct <= -100.0 {
        return Err(CalculatorError::GreaterThanZeroRequired {
            field: "inflation_rate_pct (must be > -100%)".to_string(),
        });
    }

    let r_nom = nominal_rate_pct / 100.0;
    let pi = inflation_rate_pct / 100.0;

    let r_real = (r_nom - pi) / (1.0 + pi);
    let r_real_pct = r_real * 100.0;

    if r_real_pct.is_nan() || r_real_pct.is_infinite() {
        return Err(CalculatorError::CalculationOverflow);
    }

    Ok(r_real_pct)
}

/// Computes the real purchasing power of a future nominal sum.
///
/// Formula:
/// RealAmount = NominalAmount / (1 + InflationRate) ^ Periods
pub fn purchasing_power_fv(nominal_amount: f64, inflation_rate_pct: f64, periods: f64) -> Result<f64, CalculatorError> {
    if nominal_amount < 0.0 {
        return Err(CalculatorError::NonNegativeRequired { field: "nominal_amount".to_string() });
    }
    if inflation_rate_pct <= -100.0 {
        return Err(CalculatorError::GreaterThanZeroRequired {
            field: "inflation_rate_pct (must be > -100%)".to_string(),
        });
    }
    if periods < 0.0 {
        return Err(CalculatorError::NonNegativeRequired { field: "periods".to_string() });
    }

    let i = inflation_rate_pct / 100.0;
    let base = 1.0 + i;
    if base == 0.0 {
        return Err(CalculatorError::DivisionByZero);
    }
    let real_amount = nominal_amount / base.powf(periods);

    if real_amount.is_nan() || real_amount.is_infinite() {
        return Err(CalculatorError::CalculationOverflow);
    }

    Ok(real_amount)
}

/// Computes the nominal sum required to match a target real purchasing power.
///
/// Formula:
/// NominalAmount = RealAmount * (1 + InflationRate) ^ Periods
pub fn purchasing_power_pv(real_amount: f64, inflation_rate_pct: f64, periods: f64) -> Result<f64, CalculatorError> {
    if real_amount < 0.0 {
        return Err(CalculatorError::NonNegativeRequired { field: "real_amount".to_string() });
    }
    if inflation_rate_pct < -100.0 {
        return Err(CalculatorError::GreaterThanZeroRequired {
            field: "inflation_rate_pct (must be >= -100%)".to_string(),
        });
    }
    if periods < 0.0 {
        return Err(CalculatorError::NonNegativeRequired { field: "periods".to_string() });
    }

    let i = inflation_rate_pct / 100.0;
    let nominal_amount = real_amount * (1.0 + i).powf(periods);

    if nominal_amount.is_nan() || nominal_amount.is_infinite() {
        return Err(CalculatorError::CalculationOverflow);
    }

    Ok(nominal_amount)
}

/// Computes the cumulative inflation rate over a series of period-by-period inflation rates.
///
/// Formula:
/// Cumulative = (Product(1 + Rate_k) - 1) * 100
pub fn cumulative_inflation(rates_pct: &[f64]) -> Result<f64, CalculatorError> {
    let mut multiplier = 1.0;
    for &rate in rates_pct {
        if rate < -100.0 {
            return Err(CalculatorError::GreaterThanZeroRequired {
                field: "individual inflation rate (must be >= -100%)".to_string(),
            });
        }
        multiplier *= 1.0 + (rate / 100.0);
    }
    let cumulative_pct = (multiplier - 1.0) * 100.0;

    if cumulative_pct.is_nan() || cumulative_pct.is_infinite() {
        return Err(CalculatorError::CalculationOverflow);
    }

    Ok(cumulative_pct)
}

#[cfg(test)]
mod tests {
    // Test code - .unwrap() on a known-good fixture is standard and acceptable here.
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn test_simple_interest() {
        let res = simple_interest(10000.0, 5.0, 3.0).unwrap();
        assert_eq!(res.interest, 1500.0);
        assert_eq!(res.total_accumulated, 11500.0);
    }

    #[test]
    fn test_compound_interest() {
        let res = compound_interest(10000.0, 5.0, 12, 3.0).unwrap();
        // 10000 * (1 + 0.05/12)^(36) = 11616.1678...
        assert!((res.total_accumulated - 11616.17).abs() < 0.01);
    }

    #[test]
    fn test_continuous_compound_interest() {
        let res = continuous_compound_interest(10000.0, 5.0, 3.0).unwrap();
        // 10000 * e^(0.15) = 11618.3424...
        assert!((res.total_accumulated - 11618.34).abs() < 0.01);
    }

    #[test]
    fn test_nominal_to_effective() {
        let rate = nominal_to_effective_rate(5.0, 12).unwrap();
        // (1 + 0.05/12)^12 - 1 = 5.116%
        assert!((rate - 5.116).abs() < 0.01);
    }

    #[test]
    fn test_effective_to_nominal() {
        let rate = effective_to_nominal_rate(5.116189788173297, 12).unwrap();
        assert!((rate - 5.0).abs() < 0.001);
    }

    #[test]
    fn test_future_value() {
        let fv = future_value(10000.0, 5.0, 3.0).unwrap();
        assert!((fv - 11576.25).abs() < 0.01);
    }

    #[test]
    fn test_present_value() {
        let pv = present_value(11576.25, 5.0, 3.0).unwrap();
        assert!((pv - 10000.0).abs() < 0.01);
    }

    #[test]
    fn test_growing_perpetuity() {
        let pv = present_value_growing_perpetuity(100.0, 8.0, 3.0).unwrap();
        // 100 / (0.08 - 0.03) = 2000.0
        assert_eq!(pv, 2000.0);
    }

    #[test]
    fn test_real_interest_rate() {
        let real = real_interest_rate(8.0, 3.0).unwrap();
        // (0.08 - 0.03) / 1.03 = 4.854%
        assert!((real - 4.854).abs() < 0.01);
    }

    #[test]
    fn test_cumulative_inflation() {
        let rates = vec![3.0, 2.0, 1.5];
        let cum = cumulative_inflation(&rates).unwrap();
        // 1.03 * 1.02 * 1.015 = 1.066359 -> 6.636%
        assert!((cum - 6.636).abs() < 0.01);
    }
}
