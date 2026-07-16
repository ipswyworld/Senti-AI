//! # Treasury Compute Engine
//!
//! Computes treasury management and working capital metrics:
//! Cash Flow Forecast (Projected Inflows/Outflows, Net Cash Flow, and Ending Balance),
//! Cash Conversion Cycle (Days Inventory Outstanding (DIO), Days Sales Outstanding (DSO),
//! Days Payable Outstanding (DPO), and Cash Conversion Cycle (CCC)),
//! and Liquidity Buffer Ratio.

use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TreasuryEngineInput {
    // Cash Flow Forecast Inputs
    pub starting_cash_balance: f64,
    pub projected_operating_inflows: f64,
    pub projected_investing_inflows: f64,
    pub projected_financing_inflows: f64,
    pub projected_operating_outflows: f64,
    pub projected_investing_outflows: f64,
    pub projected_financing_outflows: f64,

    // Cash Conversion Cycle Inputs
    pub average_inventory: Option<f64>,
    pub average_accounts_receivable: Option<f64>,
    pub average_accounts_payable: Option<f64>,
    pub cost_of_goods_sold: Option<f64>,
    pub credit_sales: Option<f64>,
    pub days_in_period: Option<u32>, // defaults to 365

    // Direct days overrides (optional)
    pub dio_days: Option<f64>,
    pub dso_days: Option<f64>,
    pub dpo_days: Option<f64>,

    // Liquidity Buffer Inputs
    pub liquid_assets: f64,
    pub short_term_liabilities: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TreasuryEngineOutput {
    pub net_cash_flow: f64,
    pub ending_cash_balance: f64,
    
    pub days_inventory_outstanding: f64,
    pub days_sales_outstanding: f64,
    pub days_payable_outstanding: f64,
    pub cash_conversion_cycle_days: f64,

    pub liquidity_buffer_ratio_pct: f64,
    pub liquidity_buffer_status: String,
}

pub fn compute_treasury_metrics(input: &TreasuryEngineInput) -> Result<TreasuryEngineOutput, String> {
    if input.starting_cash_balance < 0.0 {
        return Err("Starting cash balance cannot be negative".to_string());
    }
    if input.liquid_assets < 0.0 {
        return Err("Liquid assets cannot be negative".to_string());
    }
    if input.short_term_liabilities <= 0.0 {
        return Err("Short-term liabilities must be greater than zero to compute liquidity buffer ratio".to_string());
    }

    // 1. Cash Flow Forecast
    let total_inflows = input.projected_operating_inflows + input.projected_investing_inflows + input.projected_financing_inflows;
    let total_outflows = input.projected_operating_outflows + input.projected_investing_outflows + input.projected_financing_outflows;
    let net_cash_flow = total_inflows - total_outflows;
    let ending_cash_balance = input.starting_cash_balance + net_cash_flow;

    // 2. Cash Conversion Cycle
    let days = input.days_in_period.unwrap_or(365) as f64;
    
    let dio = if let Some(dio_direct) = input.dio_days {
        dio_direct
    } else {
        let avg_inv = input.average_inventory.unwrap_or(0.0);
        let cogs = input.cost_of_goods_sold.unwrap_or(0.0);
        if cogs > 0.0 {
            (avg_inv / cogs) * days
        } else {
            0.0
        }
    };

    let dso = if let Some(dso_direct) = input.dso_days {
        dso_direct
    } else {
        let avg_ar = input.average_accounts_receivable.unwrap_or(0.0);
        let sales = input.credit_sales.unwrap_or(0.0);
        if sales > 0.0 {
            (avg_ar / sales) * days
        } else {
            0.0
        }
    };

    let dpo = if let Some(dpo_direct) = input.dpo_days {
        dpo_direct
    } else {
        let avg_ap = input.average_accounts_payable.unwrap_or(0.0);
        let cogs = input.cost_of_goods_sold.unwrap_or(0.0);
        if cogs > 0.0 {
            (avg_ap / cogs) * days
        } else {
            0.0
        }
    };

    let ccc = dio + dso - dpo;

    // 3. Liquidity Buffer Ratio
    let liquidity_ratio = (input.liquid_assets / input.short_term_liabilities) * 100.0;
    let liquidity_ratio_rounded = (liquidity_ratio * 100.0).round() / 100.0;

    let buffer_status = if liquidity_ratio_rounded >= 100.0 {
        "Optimal (>= 100%)".to_string()
    } else if liquidity_ratio_rounded >= 50.0 {
        "Adequate (50% - 99%)".to_string()
    } else {
        "Critical (< 50%)".to_string()
    };

    Ok(TreasuryEngineOutput {
        net_cash_flow: (net_cash_flow * 100.0).round() / 100.0,
        ending_cash_balance: (ending_cash_balance * 100.0).round() / 100.0,
        days_inventory_outstanding: (dio * 100.0).round() / 100.0,
        days_sales_outstanding: (dso * 100.0).round() / 100.0,
        days_payable_outstanding: (dpo * 100.0).round() / 100.0,
        cash_conversion_cycle_days: (ccc * 100.0).round() / 100.0,
        liquidity_buffer_ratio_pct: liquidity_ratio_rounded,
        liquidity_buffer_status: buffer_status,
    })
}

#[cfg(test)]
mod tests {
    // Test code - .unwrap() on a known-good fixture is standard and acceptable here.
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    #[allow(clippy::unwrap_used)]
    fn test_treasury_calculations() {
        let input = TreasuryEngineInput {
            starting_cash_balance: 50000.0,
            projected_operating_inflows: 30000.0,
            projected_investing_inflows: 5000.0,
            projected_financing_inflows: 10000.0,
            projected_operating_outflows: 20000.0,
            projected_investing_outflows: 8000.0,
            projected_financing_outflows: 2000.0,
            average_inventory: Some(15000.0),
            average_accounts_receivable: Some(12000.0),
            average_accounts_payable: Some(10000.0),
            cost_of_goods_sold: Some(60000.0),
            credit_sales: Some(80000.0),
            days_in_period: Some(365),
            dio_days: None,
            dso_days: None,
            dpo_days: None,
            liquid_assets: 45000.0,
            short_term_liabilities: 50000.0,
        };

        let result = compute_treasury_metrics(&input).unwrap();
        assert_eq!(result.net_cash_flow, 15000.0);
        assert_eq!(result.ending_cash_balance, 65000.0);
        assert_eq!(result.days_inventory_outstanding, 91.25);
        assert_eq!(result.days_sales_outstanding, 54.75);
        assert_eq!(result.days_payable_outstanding, 60.83);
        assert_eq!(result.cash_conversion_cycle_days, 85.17);
        assert_eq!(result.liquidity_buffer_ratio_pct, 90.00);
        assert_eq!(result.liquidity_buffer_status, "Adequate (50% - 99%)");
    }
}
