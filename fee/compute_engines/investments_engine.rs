//! # Investments Compute Engine
//!
//! Computes portfolio statistics (portfolio return, variance, standard deviation,
//! Sharpe ratio, Sortino ratio) from weights, returns, and covariance, or historical
//! return streams, and calculates the Weighted Average Cost of Capital (WACC).

use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PortfolioAsset {
    pub return_rate: f64,
    pub weight: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InvestmentsInput {
    // Portfolio parameters (explicit weights & returns)
    pub assets: Vec<PortfolioAsset>,
    // Covariance matrix flat representation (N x N, where N = assets.len())
    pub covariance_matrix: Vec<Vec<f64>>,
    pub risk_free_rate: f64,

    // Historical returns for Sharpe/Sortino dynamic calculation (optional)
    pub historical_returns: Option<Vec<f64>>,

    // WACC inputs
    pub equity_value: f64,
    pub debt_value: f64,
    pub cost_of_equity: f64, // e.g. 12.0 for 12%
    pub cost_of_debt: f64,   // e.g. 6.0 for 6%
    pub tax_rate: f64,       // e.g. 30.0 for 30% tax rate
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InvestmentsOutput {
    pub portfolio_return_pct: f64,
    pub portfolio_variance: f64,
    pub portfolio_std_dev_pct: f64,
    pub sharpe_ratio: f64,
    pub sortino_ratio: f64,
    pub wacc_pct: f64,
}

pub fn compute_investments_metrics(input: &InvestmentsInput) -> Result<InvestmentsOutput, String> {
    let mut portfolio_return = 0.0;
    let mut total_weight = 0.0;
    for asset in &input.assets {
        portfolio_return += asset.weight * asset.return_rate;
        total_weight += asset.weight;
    }
    
    if total_weight <= 0.0 {
        return Err("Total weight of assets must be greater than zero".to_string());
    }

    let n = input.assets.len();
    if input.covariance_matrix.len() != n {
        return Err(format!("Covariance matrix must have dimensions {} x {}", n, n));
    }
    for row in &input.covariance_matrix {
        if row.len() != n {
            return Err(format!("Each row of the covariance matrix must have length {}", n));
        }
    }

    let mut portfolio_variance = 0.0;
    for i in 0..n {
        for j in 0..n {
            portfolio_variance += input.assets[i].weight * input.assets[j].weight * input.covariance_matrix[i][j];
        }
    }

    let portfolio_std_dev = portfolio_variance.max(0.0).sqrt();

    let (sharpe, sortino) = if let Some(ref hist_returns) = input.historical_returns {
        if hist_returns.is_empty() {
            return Err("Historical returns list cannot be empty".to_string());
        }
        let len = hist_returns.len() as f64;
        let avg_return = hist_returns.iter().sum::<f64>() / len;
        
        let var_hist = hist_returns.iter()
            .map(|r| (r - avg_return).powi(2))
            .sum::<f64>() / (len - 1.0).max(1.0);
        let std_dev_hist = var_hist.sqrt();

        let sharpe_val = if std_dev_hist > 0.0 {
            (avg_return - input.risk_free_rate) / std_dev_hist
        } else {
            0.0
        };

        let downside_sum: f64 = hist_returns.iter()
            .map(|r| {
                let diff = r - input.risk_free_rate;
                if diff < 0.0 {
                    diff.powi(2)
                } else {
                    0.0
                }
            })
            .sum();
        let downside_dev = (downside_sum / len).sqrt();

        let sortino_val = if downside_dev > 0.0 {
            (avg_return - input.risk_free_rate) / downside_dev
        } else {
            0.0
        };

        (sharpe_val, sortino_val)
    } else {
        let sharpe_val = if portfolio_std_dev > 0.0 {
            (portfolio_return - input.risk_free_rate) / portfolio_std_dev
        } else {
            0.0
        };

        let downside_dev = portfolio_std_dev / 2.0f64.sqrt();
        let sortino_val = if downside_dev > 0.0 {
            (portfolio_return - input.risk_free_rate) / downside_dev
        } else {
            0.0
        };

        (sharpe_val, sortino_val)
    };

    let total_value = input.equity_value + input.debt_value;
    let wacc_pct = if total_value > 0.0 {
        let we = input.equity_value / total_value;
        let wd = input.debt_value / total_value;
        let re = input.cost_of_equity / 100.0;
        let rd = input.cost_of_debt / 100.0;
        let tax = input.tax_rate / 100.0;

        let wacc = (we * re) + (wd * rd * (1.0 - tax));
        wacc * 100.0
    } else {
        0.0
    };

    Ok(InvestmentsOutput {
        // Both `_pct` fields hold a fraction here (0.104, 0.0404). They used to be rounded to 2 dp
        // without first converting to a percent, so a 10.4% portfolio return was reported as 0.1 and a
        // 4.04% standard deviation as 0.04 (100x too small). Convert to percent, then round to 2 dp.
        portfolio_return_pct: (portfolio_return * 100.0 * 100.0).round() / 100.0,
        portfolio_variance: (portfolio_variance * 10000.0).round() / 10000.0,
        portfolio_std_dev_pct: (portfolio_std_dev * 100.0 * 100.0).round() / 100.0,
        sharpe_ratio: (sharpe * 100.0).round() / 100.0,
        sortino_ratio: (sortino * 100.0).round() / 100.0,
        wacc_pct: (wacc_pct * 100.0).round() / 100.0,
    })
}

#[cfg(test)]
mod tests {
    // Test code - .unwrap() on a known-good fixture is standard and acceptable here.
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    #[allow(clippy::unwrap_used)]
    fn test_investments_calculations() {
        let input = InvestmentsInput {
            assets: vec![
                PortfolioAsset { return_rate: 0.12, weight: 0.6 },
                PortfolioAsset { return_rate: 0.08, weight: 0.4 },
            ],
            covariance_matrix: vec![
                vec![0.0025, 0.0010],
                vec![0.0010, 0.0016],
            ],
            risk_free_rate: 0.03,
            historical_returns: Some(vec![0.05, 0.12, -0.02, 0.08, 0.15, 0.04]),
            equity_value: 600000.0,
            debt_value: 400000.0,
            cost_of_equity: 12.0,
            cost_of_debt: 6.0,
            tax_rate: 30.0,
        };

        let result = compute_investments_metrics(&input).unwrap();
        assert_eq!(result.portfolio_return_pct, 10.40);
        assert_eq!(result.portfolio_variance, 0.0016);
        assert_eq!(result.portfolio_std_dev_pct, 4.04);
        assert!(result.sharpe_ratio > 0.0);
        assert!(result.sortino_ratio > 0.0);
        assert_eq!(result.wacc_pct, 8.88);
    }
}
