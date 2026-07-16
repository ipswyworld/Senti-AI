//! # Insurance Compute Engine
//!
//! Computes key insurance performance metrics and regulatory solvency requirements:
//! Loss Ratio, Expense Ratio, Combined Ratio, Gross Written Premium (GWP),
//! and Solvency Capital Requirement (SCR) under standard formula modules.

use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InsuranceEngineInput {
    // Premium and Claims Inputs
    pub base_premium: f64,
    pub policy_fees: f64,
    pub taxes_on_premium: f64,
    pub net_earned_premium: f64,
    pub net_written_premium: f64,
    
    pub incurred_losses: f64,
    pub loss_adjustment_expenses: f64,
    pub underwriting_expenses: f64,

    // Solvency II standard formula modules (basic version)
    pub eligible_own_funds: f64,
    pub scr_market_risk: f64,
    pub scr_underwriting_risk: f64,
    pub scr_default_risk: f64,
    pub scr_operational_risk: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InsuranceEngineOutput {
    pub gross_written_premium: f64,
    pub loss_ratio_pct: f64,
    pub expense_ratio_pct: f64,
    pub combined_ratio_pct: f64,
    pub basic_solvency_capital_requirement: f64,
    pub solvency_capital_requirement: f64,
    pub solvency_ratio_pct: f64,
    pub underwriting_profitability: String,
    pub solvency_status: String,
}

pub fn compute_insurance_metrics(input: &InsuranceEngineInput) -> Result<InsuranceEngineOutput, String> {
    if input.net_earned_premium <= 0.0 {
        return Err("Net earned premium must be greater than zero to compute loss ratio".to_string());
    }
    if input.net_written_premium <= 0.0 {
        return Err("Net written premium must be greater than zero to compute expense ratio".to_string());
    }
    
    // Gross Written Premium
    let gwp = input.base_premium + input.policy_fees + input.taxes_on_premium;
    let gwp_rounded = (gwp * 100.0).round() / 100.0;

    // Loss Ratio = (Incurred Losses + Loss Adjustment Expenses) / Net Earned Premium
    let loss_ratio = ((input.incurred_losses + input.loss_adjustment_expenses) / input.net_earned_premium) * 100.0;
    let loss_ratio_rounded = (loss_ratio * 100.0).round() / 100.0;

    // Expense Ratio = Underwriting Expenses / Net Written Premium
    let expense_ratio = (input.underwriting_expenses / input.net_written_premium) * 100.0;
    let expense_ratio_rounded = (expense_ratio * 100.0).round() / 100.0;

    // Combined Ratio = Loss Ratio + Expense Ratio
    let combined_ratio_rounded = loss_ratio_rounded + expense_ratio_rounded;

    let profitability = if combined_ratio_rounded < 100.0 {
        "Underwriting Profit (Combined Ratio < 100%)".to_string()
    } else if combined_ratio_rounded == 100.0 {
        "Breakeven (Combined Ratio = 100%)".to_string()
    } else {
        "Underwriting Loss (Combined Ratio > 100%)".to_string()
    };

    // Solvency II Basic SCR = sqrt(Market^2 + Underwriting^2 + Default^2)
    let bscr = (input.scr_market_risk.powi(2) 
        + input.scr_underwriting_risk.powi(2) 
        + input.scr_default_risk.powi(2))
        .sqrt();
    let bscr_rounded = (bscr * 100.0).round() / 100.0;

    // Total SCR = Basic SCR + Operational Risk
    let total_scr = bscr + input.scr_operational_risk;
    let total_scr_rounded = (total_scr * 100.0).round() / 100.0;

    if total_scr_rounded <= 0.0 {
        return Err("Solvency Capital Requirement (SCR) must be greater than zero to compute solvency ratio".to_string());
    }

    // Solvency Ratio = Eligible Own Funds / SCR
    let solvency_ratio = (input.eligible_own_funds / total_scr) * 100.0;
    let solvency_ratio_rounded = (solvency_ratio * 100.0).round() / 100.0;

    let solvency_status = if solvency_ratio_rounded >= 100.0 {
        "Solvent (Solvency Ratio >= 100%)".to_string()
    } else {
        "Capital Deficient (Solvency Ratio < 100%)".to_string()
    };

    Ok(InsuranceEngineOutput {
        gross_written_premium: gwp_rounded,
        loss_ratio_pct: loss_ratio_rounded,
        expense_ratio_pct: expense_ratio_rounded,
        combined_ratio_pct: combined_ratio_rounded,
        basic_solvency_capital_requirement: bscr_rounded,
        solvency_capital_requirement: total_scr_rounded,
        solvency_ratio_pct: solvency_ratio_rounded,
        underwriting_profitability: profitability,
        solvency_status,
    })
}

#[cfg(test)]
mod tests {
    // Test code - .unwrap() on a known-good fixture is standard and acceptable here.
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    #[allow(clippy::unwrap_used)]
    fn test_insurance_calculations() {
        let input = InsuranceEngineInput {
            base_premium: 80000.0,
            policy_fees: 1500.0,
            taxes_on_premium: 4000.0,
            net_earned_premium: 75000.0,
            net_written_premium: 80000.0,
            incurred_losses: 45000.0,
            loss_adjustment_expenses: 3000.0,
            underwriting_expenses: 24000.0,
            eligible_own_funds: 50000.0,
            scr_market_risk: 15000.0,
            scr_underwriting_risk: 20000.0,
            scr_default_risk: 8000.0,
            scr_operational_risk: 5000.0,
        };

        let result = compute_insurance_metrics(&input).unwrap();
        assert_eq!(result.gross_written_premium, 85500.0);
        assert_eq!(result.loss_ratio_pct, 64.0);
        assert_eq!(result.expense_ratio_pct, 30.0);
        assert_eq!(result.combined_ratio_pct, 94.0);
        assert_eq!(result.underwriting_profitability, "Underwriting Profit (Combined Ratio < 100%)");
        assert_eq!(result.basic_solvency_capital_requirement, 26248.81);
        assert_eq!(result.solvency_capital_requirement, 31248.81);
        assert_eq!(result.solvency_ratio_pct, 160.01);
        assert_eq!(result.solvency_status, "Solvent (Solvency Ratio >= 100%)");
    }
}
