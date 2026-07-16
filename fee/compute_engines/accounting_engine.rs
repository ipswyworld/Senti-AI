//! # Accounting Engine Orchestrator
//!
//! Orchestrates balance sheet and corporate health ratio analysis,
//! including Altman Z-Score insolvency prediction.

use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BalanceSheetMetrics {
    pub current_assets: f64,
    pub current_liabilities: f64,
    pub inventory: f64,
    pub total_assets: f64,
    pub total_liabilities: f64,
    pub retained_earnings: f64,
    pub earnings_before_interest_and_tax: f64,
    pub sales: f64,
    pub equity_market_value: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AccountingHealthOutput {
    pub current_ratio: f64,
    pub quick_ratio: f64,
    pub debt_to_equity: f64,
    pub return_on_assets_pct: f64,
    pub altman_z_score: f64,
    pub solvency_status: String,
}

pub fn analyze_financial_health(metrics: &BalanceSheetMetrics) -> Result<AccountingHealthOutput, String> {
    if metrics.current_liabilities <= 0.0 {
        return Err("Current liabilities must be greater than zero to compute liquidity ratios".to_string());
    }
    if metrics.total_assets <= 0.0 {
        return Err("Total assets must be greater than zero".to_string());
    }
    let equity = (metrics.total_assets - metrics.total_liabilities).max(0.01);

    let current_ratio = (metrics.current_assets / metrics.current_liabilities * 100.0).round() / 100.0;
    let quick_ratio = ((metrics.current_assets - metrics.inventory) / metrics.current_liabilities * 100.0).round() / 100.0;
    let debt_to_equity = (metrics.total_liabilities / equity * 100.0).round() / 100.0;
    let roa_pct = (metrics.earnings_before_interest_and_tax / metrics.total_assets * 10000.0).round() / 100.0;

    // Altman Z-Score calculation for manufacturing / general corporates:
    // Z = 1.2*X1 + 1.4*X2 + 3.3*X3 + 0.6*X4 + 0.999*X5
    // X1 = Working Capital / Total Assets
    // X2 = Retained Earnings / Total Assets
    // X3 = EBIT / Total Assets
    // X4 = Market Value of Equity / Total Liabilities
    // X5 = Sales / Total Assets
    let working_capital = metrics.current_assets - metrics.current_liabilities;
    let x1 = working_capital / metrics.total_assets;
    let x2 = metrics.retained_earnings / metrics.total_assets;
    let x3 = metrics.earnings_before_interest_and_tax / metrics.total_assets;
    let x4 = metrics.equity_market_value / metrics.total_liabilities.max(0.01);
    let x5 = metrics.sales / metrics.total_assets;

    let z_score = 1.2 * x1 + 1.4 * x2 + 3.3 * x3 + 0.6 * x4 + 0.999 * x5;
    let z_score_rounded = (z_score * 100.0).round() / 100.0;

    let status = if z_score_rounded > 2.99 {
        "Safe Zone (Low bankruptcy risk)".to_string()
    } else if z_score_rounded >= 1.81 {
        "Grey Zone (Moderate risk)".to_string()
    } else {
        "Distress Zone (High bankruptcy risk)".to_string()
    };

    Ok(AccountingHealthOutput {
        current_ratio,
        quick_ratio,
        debt_to_equity,
        return_on_assets_pct: roa_pct,
        altman_z_score: z_score_rounded,
        solvency_status: status,
    })
}

#[cfg(test)]
mod tests {
    // Test code - .unwrap() on a known-good fixture is standard and acceptable here.
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn test_accounting_ratios() {
        let metrics = BalanceSheetMetrics {
            current_assets: 500000.0,
            current_liabilities: 250000.0,
            inventory: 100000.0,
            total_assets: 1000000.0,
            total_liabilities: 600000.0,
            retained_earnings: 200000.0,
            earnings_before_interest_and_tax: 150000.0,
            sales: 800000.0,
            equity_market_value: 400000.0,
        };
        let health = analyze_financial_health(&metrics).unwrap();
        assert_eq!(health.current_ratio, 2.0);
        assert_eq!(health.quick_ratio, 1.6);
        assert!(health.altman_z_score > 0.0);
    }
}
