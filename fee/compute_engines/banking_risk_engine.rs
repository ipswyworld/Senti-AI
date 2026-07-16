//! # Banking Risk Compute Engine
//!
//! Computes Basel III regulatory capital adequacy and liquidity ratios:
//! Capital Adequacy Ratio (CAR), Leverage Ratio, Liquidity Coverage Ratio (LCR),
//! and Net Stable Funding Ratio (NSFR).

use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingRiskInput {
    pub tier_1_capital: f64,
    pub tier_2_capital: f64,
    pub risk_weighted_assets: f64,
    pub total_exposure: f64,
    pub hqla: f64, // High-Quality Liquid Assets
    pub net_cash_outflows_30d: f64,
    pub available_stable_funding: f64,
    pub required_stable_funding: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingRiskOutput {
    pub capital_adequacy_ratio_pct: f64,
    pub leverage_ratio_pct: f64,
    pub liquidity_coverage_ratio_pct: f64,
    pub net_stable_funding_ratio_pct: f64,
    pub car_status: String,
    pub leverage_status: String,
    pub lcr_status: String,
    pub nsfr_status: String,
}

pub fn compute_banking_risk(input: &BankingRiskInput) -> Result<BankingRiskOutput, String> {
    if input.risk_weighted_assets <= 0.0 {
        return Err("Risk-Weighted Assets (RWA) must be greater than zero".to_string());
    }
    if input.total_exposure <= 0.0 {
        return Err("Total Exposure must be greater than zero".to_string());
    }
    if input.net_cash_outflows_30d <= 0.0 {
        return Err("Net Cash Outflows (30d) must be greater than zero".to_string());
    }
    if input.required_stable_funding <= 0.0 {
        return Err("Required Stable Funding (RSF) must be greater than zero".to_string());
    }

    let car = ((input.tier_1_capital + input.tier_2_capital) / input.risk_weighted_assets) * 100.0;
    let leverage = (input.tier_1_capital / input.total_exposure) * 100.0;
    let lcr = (input.hqla / input.net_cash_outflows_30d) * 100.0;
    let nsfr = (input.available_stable_funding / input.required_stable_funding) * 100.0;

    let car_rounded = (car * 100.0).round() / 100.0;
    let leverage_rounded = (leverage * 100.0).round() / 100.0;
    let lcr_rounded = (lcr * 100.0).round() / 100.0;
    let nsfr_rounded = (nsfr * 100.0).round() / 100.0;

    let car_status = if car_rounded >= 8.0 { "Compliant" } else { "Under-capitalized" }.to_string();
    let leverage_status = if leverage_rounded >= 3.0 { "Compliant" } else { "Under-leveraged" }.to_string();
    let lcr_status = if lcr_rounded >= 100.0 { "Compliant" } else { "Insufficient Liquidity" }.to_string();
    let nsfr_status = if nsfr_rounded >= 100.0 { "Compliant" } else { "Deficient Stable Funding" }.to_string();

    Ok(BankingRiskOutput {
        capital_adequacy_ratio_pct: car_rounded,
        leverage_ratio_pct: leverage_rounded,
        liquidity_coverage_ratio_pct: lcr_rounded,
        net_stable_funding_ratio_pct: nsfr_rounded,
        car_status,
        leverage_status,
        lcr_status,
        nsfr_status,
    })
}

#[cfg(test)]
mod tests {
    // Test code - .unwrap() on a known-good fixture is standard and acceptable here.
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    #[allow(clippy::unwrap_used)]
    fn test_banking_risk_calculations() {
        let input = BankingRiskInput {
            tier_1_capital: 100.0,
            tier_2_capital: 50.0,
            risk_weighted_assets: 1000.0,
            total_exposure: 3000.0,
            hqla: 200.0,
            net_cash_outflows_30d: 150.0,
            available_stable_funding: 1200.0,
            required_stable_funding: 1000.0,
        };

        let result = compute_banking_risk(&input).unwrap();
        assert_eq!(result.capital_adequacy_ratio_pct, 15.0);
        assert_eq!(result.leverage_ratio_pct, 3.33);
        assert_eq!(result.liquidity_coverage_ratio_pct, 133.33);
        assert_eq!(result.net_stable_funding_ratio_pct, 120.0);
        assert_eq!(result.car_status, "Compliant");
        assert_eq!(result.leverage_status, "Compliant");
        assert_eq!(result.lcr_status, "Compliant");
        assert_eq!(result.nsfr_status, "Compliant");
    }
}
