//! # Formula: Monte Carlo Cash Runway Simulation
//!
//! ## Mathematical Specification
//! For initial cash balance $C_0$ and monthly burn rate $B$ with variability standard deviation $\sigma = 0.15 \times B$:
//! $$C_{t+1} = C_t - \max(0, B + \epsilon_t), \quad \epsilon_t \sim \text{Uniform}(-\sigma, \sigma)$$
//! The simulation runs until $C_t \le 0$ or $t > 120$ months. The runway quantiles ($P_{10}$, $P_{50}$, $P_{90}$) are computed over $N$ paths.
//!
//! ## Source / Regulatory Basis
//! Standard quantitative corporate finance and startup cash flow forecasting.
//!
//! ## Category
//! fee/formulas/quantitative_finance/
//!
//! ## Jurisdiction
//! Jurisdiction-independent
//!
//! ## Precision & Rounding
//! Computed in f64. Output rounded to 2 decimal places.
//!
//! ## Currency Handling
//! Currency-agnostic. Caller is responsible for matching currencies.
//!
//! ## Edge Cases
//! - Initial cash < 0: Rejected by validation.
//! - Monthly burn <= 0: Handled as infinite runway (120 months max cap).
//!
//! ## Why This Implementation Is Correct
//! Simulates random walk cash depletion paths using random seed 42 unless the caller gives one, so results repeat,
//! compiling percentiles over $N$ simulations.

use rand::{Rng, SeedableRng, rngs::StdRng};
use serde::{Serialize, Deserialize};
use senti_fee_engine::{Formula, FormulaMetadata, ValidationError, ComputeError, Explanation, Jurisdiction};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RunwayInput {
    pub initial_cash: f64,
    pub monthly_burn: f64,
    pub simulations: Option<u32>,
    /// Leave out for the standard draw, which gives the same answer every time.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seed: Option<u64>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RunwayOutput {
    pub initial_cash: f64,
    pub monthly_burn: f64,
    pub p10_months: f64,
    pub p50_months: f64,
    pub p90_months: f64,
    pub is_critical: bool,
    pub advisory: String,
}

pub struct RunwayFormula;

impl Formula for RunwayFormula {
    type Input = RunwayInput;
    type Output = RunwayOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "cash_runway_monte_carlo",
            category: "quantitative_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["KES", "KES", "count"],
            output_unit: "months",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.initial_cash, "initial_cash")?;
        senti_fee_validators::require_non_negative(input.monthly_burn, "monthly_burn")?;
        if let Some(sims) = input.simulations {
            if sims == 0 {
                return Err(ValidationError::new("simulations must be greater than zero")
                    .with_field("simulations", "Must be > 0"));
            }
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let initial_cash = input.initial_cash;
        let monthly_burn = input.monthly_burn;
        let simulations = input.simulations.unwrap_or(1000) as usize;

        if monthly_burn <= 0.0 {
            return Ok(RunwayOutput {
                initial_cash,
                monthly_burn,
                p10_months: 120.0,
                p50_months: 120.0,
                p90_months: 120.0,
                is_critical: false,
                advisory: "No burn rate — unlimited runway.".to_string(),
            });
        }

        let std_dev = monthly_burn * 0.15; // 15% variability
        let mut rng = StdRng::seed_from_u64(input.seed.unwrap_or(42));
        let mut runs: Vec<f64> = Vec::with_capacity(simulations);

        for _ in 0..simulations {
            let mut cash = initial_cash;
            let mut months = 0u32;

            loop {
                let noise = rng.gen_range(-std_dev..std_dev);
                let burn = (monthly_burn + noise).max(0.0);
                cash -= burn;
                months += 1;

                if cash <= 0.0 || months > 120 { break; }
            }
            runs.push(months as f64);
        }

        // `total_cmp` gives a total order over f64 without the fallibility of
        // `partial_cmp().unwrap()`; `runs` here is always a plain count of whole months (finite),
        // so NaN is never actually produced.
        runs.sort_by(|a, b| a.total_cmp(b));

        let p10 = runs[(simulations as f64 * 0.10) as usize];
        let p50 = runs[(simulations as f64 * 0.50) as usize];
        let p90 = runs[(simulations as f64 * 0.90) as usize];

        let is_critical = p50 < 3.0;

        let advisory = if is_critical {
            format!(
                "CRITICAL: Median runway is {:.1} months. Immediate action required.",
                p50
            )
        } else if p50 < 6.0 {
            format!(
                "Warning: Runway is {:.1} months (median). Plan for additional funding.",
                p50
            )
        } else {
            format!("Runway appears adequate at {:.1} months (median).", p50)
        };

        Ok(RunwayOutput {
            initial_cash,
            monthly_burn,
            p10_months: p10,
            p50_months: p50,
            p90_months: p90,
            is_critical,
            advisory,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Monte Carlo Cash Runway simulates 1,000 cash depletion paths with 15% monthly variance.",
            "Runway = C_0 / (B + noise) over N trials",
            "Modern corporate treasury practices"
        )
        .with_step(
            "Simulation Results",
            "P10 / P50 / P90 months",
            format!("cash = {}, burn = {}", input.initial_cash, input.monthly_burn),
            format!("P10={:.1}, P50={:.1}, P90={:.1}", output.p10_months, output.p50_months, output.p90_months)
        )
    }
}

#[cfg(test)]
mod tests {
    // Test code - .unwrap() on a known-good fixture is standard and acceptable here.
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn test_runway_calculation() {
        let formula = RunwayFormula;
        let input = RunwayInput {
            initial_cash: 100000.0,
            monthly_burn: 20000.0,
            simulations: Some(100),
            seed: None,
        };
        let out = formula.compute(&input).unwrap();
        assert_eq!(out.initial_cash, 100000.0);
        assert!(out.p50_months >= 4.0 && out.p50_months <= 6.0);
    }
}
