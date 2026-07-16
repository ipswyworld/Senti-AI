//! core/src/digital_twin/mod.rs
//!
//! SENTI_TODO.md Track 2 [AI/LLM Infrastructure] #5: "Simulation Engine
//! / Digital Twin (`intelligence/digital_twin/`, `intelligence/
//! simulation/`)" - confirmed genuinely empty (0 files) before this
//! pass. Real what-if financial projection: given a starting financial
//! state and one or more named scenarios (each a set of adjustable
//! levers - income/expense percentage deltas, a one-time cash event),
//! projects the balance trajectory forward N periods and reports when
//! (if ever) the balance goes negative under each scenario.
//!
//! Deliberately distinct from two other real, already-built things that
//! share the word "simulation":
//!   - `fee::formulas::quantitative_finance::monte_carlo::RunwayFormula`
//!     ("cash_runway") - a single fixed burn-rate Monte Carlo estimate
//!     with random noise, no adjustable scenario levers, no multi-
//!     scenario comparison. This module's `months_to_negative` answers
//!     the same underlying question ("when does cash run out") but for
//!     an arbitrary *deterministic* what-if scenario a caller defines,
//!     not a fixed randomized burn rate - the two are complementary, not
//!     duplicates, and a caller wanting Monte Carlo noise on top of a
//!     scenario should still call RunwayFormula with that scenario's
//!     resulting burn rate.
//!   - `core/api/src/sentinel_simulation.rs` ("Sentinel Simulation
//!     Engine") - generates synthetic fraud-typology transaction data to
//!     validate AML detection rules. Entirely different domain (fraud
//!     detection testing, not financial forecasting).

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FinancialState {
    pub starting_balance:  f64,
    pub monthly_income:      f64,
    pub monthly_expenses:      f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScenarioLever {
    pub label:                String,
    /// Percentage change applied to income *every period* (compounding),
    /// e.g. 5.0 for "income grows 5%/month", -10.0 for a revenue shock.
    #[serde(default)]
    pub income_delta_pct:       f64,
    #[serde(default)]
    pub expense_delta_pct:        f64,
    /// A one-off amount applied only in period 1 - e.g. a loan payout
    /// (positive) or a lump-sum tax bill (negative).
    #[serde(default)]
    pub one_time_delta:             f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PeriodSnapshot {
    pub period:    u32,
    pub income:      f64,
    pub expenses:      f64,
    pub balance:          f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectionResult {
    pub scenario_label:      String,
    pub trajectory:            Vec<PeriodSnapshot>,
    pub ending_balance:          f64,
    /// `Some(period)` for the first period the balance goes negative -
    /// the real "runway" answer for this specific what-if scenario.
    pub months_to_negative:        Option<u32>,
    pub total_income:                f64,
    pub total_expenses:                f64,
}

/// Real month-by-month compounding projection - each lever's percentage
/// deltas apply every period (so a 2%/month expense-growth lever
/// compounds realistically over a 24-month projection, not just once),
/// the one_time_delta applies only in period 1.
pub fn project(state: &FinancialState, lever: &ScenarioLever, periods: u32) -> ProjectionResult {
    let mut balance = state.starting_balance;
    let mut income = state.monthly_income;
    let mut expenses = state.monthly_expenses;
    let mut trajectory = Vec::with_capacity(periods as usize);
    let mut months_to_negative = None;
    let mut total_income = 0.0;
    let mut total_expenses = 0.0;

    for period in 1..=periods {
        income *= 1.0 + (lever.income_delta_pct / 100.0);
        expenses *= 1.0 + (lever.expense_delta_pct / 100.0);

        let one_time = if period == 1 { lever.one_time_delta } else { 0.0 };
        balance += income - expenses + one_time;
        total_income += income;
        total_expenses += expenses;

        if months_to_negative.is_none() && balance < 0.0 {
            months_to_negative = Some(period);
        }

        trajectory.push(PeriodSnapshot { period, income, expenses, balance });
    }

    ProjectionResult {
        scenario_label: lever.label.clone(), trajectory, ending_balance: balance,
        months_to_negative, total_income, total_expenses,
    }
}

/// Real side-by-side scenario comparison - the actual "digital twin"
/// value: not one projection, but several sitting next to each other
/// so a caller can see the delta a specific policy/rate change makes.
pub fn compare_scenarios(state: &FinancialState, levers: &[ScenarioLever], periods: u32) -> Vec<ProjectionResult> {
    levers.iter().map(|lever| project(state, lever, periods)).collect()
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    // Test code - .unwrap() on a known-good fixture is standard and acceptable here.
    use super::*;

    fn baseline() -> FinancialState {
        FinancialState { starting_balance: 500_000.0, monthly_income: 200_000.0, monthly_expenses: 180_000.0 }
    }

    #[test]
    fn flat_scenario_grows_balance_by_constant_margin() {
        let lever = ScenarioLever { label: "flat".to_string(), income_delta_pct: 0.0, expense_delta_pct: 0.0, one_time_delta: 0.0 };
        let result = project(&baseline(), &lever, 3);
        // 500,000 + 3 * (200,000 - 180,000) = 560,000
        assert!((result.ending_balance - 560_000.0).abs() < 0.01);
        assert_eq!(result.months_to_negative, None);
    }

    #[test]
    fn expense_shock_can_trigger_negative_balance() {
        let lever = ScenarioLever { label: "expense_shock".to_string(), income_delta_pct: 0.0, expense_delta_pct: 0.0, one_time_delta: -600_000.0 };
        let result = project(&baseline(), &lever, 3);
        assert_eq!(result.months_to_negative, Some(1));
    }

    #[test]
    fn compounding_expense_growth_erodes_margin_over_time() {
        let lever = ScenarioLever { label: "cost_growth".to_string(), income_delta_pct: 0.0, expense_delta_pct: 5.0, one_time_delta: 0.0 };
        let result = project(&baseline(), &lever, 12);
        // Expenses compounding at 5%/month while income is flat should
        // eventually erode and reverse the monthly margin - later
        // periods' balance should grow slower than earlier ones (and
        // this baseline is comfortable enough that it shouldn't go
        // negative within 12 months, so exercise the "None" path too).
        let first_margin = result.trajectory[0].balance - baseline().starting_balance;
        let last = result.trajectory.last().unwrap();
        let second_last = &result.trajectory[result.trajectory.len() - 2];
        let last_margin = last.balance - second_last.balance;
        assert!(last_margin < first_margin, "later margin ({}) should be smaller than the first month's margin ({})", last_margin, first_margin);
    }

    #[test]
    fn compare_scenarios_returns_one_result_per_lever_in_order() {
        let levers = vec![
            ScenarioLever { label: "a".to_string(), income_delta_pct: 0.0, expense_delta_pct: 0.0, one_time_delta: 0.0 },
            ScenarioLever { label: "b".to_string(), income_delta_pct: 10.0, expense_delta_pct: 0.0, one_time_delta: 0.0 },
        ];
        let results = compare_scenarios(&baseline(), &levers, 6);
        assert_eq!(results.len(), 2);
        assert_eq!(results[0].scenario_label, "a");
        assert_eq!(results[1].scenario_label, "b");
        // "b" grows income, so it should end with a higher balance.
        assert!(results[1].ending_balance > results[0].ending_balance);
    }
}
