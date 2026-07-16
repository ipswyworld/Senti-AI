//! # Markets Compute Engine
//!
//! Computes market microstructure and trading metrics:
//! Bid-Ask Spread, Slippage Estimation (with buy/sell logic),
//! and Margin Requirements (Initial vs Maintenance margin and Liquidation Price).

use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MarketsEngineInput {
    // Bid-Ask Spread Inputs
    pub bid_price: f64,
    pub ask_price: f64,

    // Slippage Estimation Inputs
    pub order_size: f64,
    pub available_liquidity: f64,
    pub slippage_coefficient: f64, // e.g. 0.1
    pub is_buy: bool,

    // Margin Requirements Inputs
    pub entry_price: f64,
    pub position_size: f64,
    pub initial_margin_pct: f64,     // e.g. 10.0 for 10% (10x leverage)
    pub maintenance_margin_pct: f64, // e.g. 5.0 for 5%
    pub is_long: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MarketsEngineOutput {
    pub bid_ask_spread_absolute: f64,
    pub bid_ask_spread_pct: f64,
    pub midpoint_price: f64,
    
    pub estimated_slippage_pct: f64,
    pub estimated_execution_price: f64,

    pub total_position_value: f64,
    pub initial_margin_required: f64,
    pub maintenance_margin_required: f64,
    pub liquidation_price: f64,
}

pub fn compute_markets_metrics(input: &MarketsEngineInput) -> Result<MarketsEngineOutput, String> {
    if input.bid_price <= 0.0 || input.ask_price <= 0.0 {
        return Err("Bid and Ask prices must be greater than zero".to_string());
    }
    if input.bid_price > input.ask_price {
        return Err("Bid price cannot be greater than Ask price".to_string());
    }
    if input.order_size < 0.0 {
        return Err("Order size cannot be negative".to_string());
    }
    if input.available_liquidity <= 0.0 {
        return Err("Available liquidity must be greater than zero".to_string());
    }
    if input.entry_price <= 0.0 || input.position_size <= 0.0 {
        return Err("Entry price and position size must be greater than zero".to_string());
    }
    if input.initial_margin_pct <= 0.0 || input.maintenance_margin_pct <= 0.0 {
        return Err("Margin percentages must be greater than zero".to_string());
    }
    if input.initial_margin_pct < input.maintenance_margin_pct {
        return Err("Initial margin requirement cannot be less than maintenance margin requirement".to_string());
    }

    // 1. Bid-Ask Spread
    let spread_abs = input.ask_price - input.bid_price;
    let midpoint = (input.ask_price + input.bid_price) / 2.0;
    let spread_pct = (spread_abs / midpoint) * 100.0;

    // 2. Slippage Estimation
    let slippage_pct = input.slippage_coefficient * (input.order_size / input.available_liquidity) * 100.0;
    let base_price = if input.is_buy { input.ask_price } else { input.bid_price };
    let execution_price = if input.is_buy {
        base_price * (1.0 + (slippage_pct / 100.0))
    } else {
        base_price * (1.0 - (slippage_pct / 100.0))
    };

    // 3. Margin Requirements
    let total_pos_value = input.position_size * input.entry_price;
    let initial_margin = total_pos_value * (input.initial_margin_pct / 100.0);
    let maintenance_margin = total_pos_value * (input.maintenance_margin_pct / 100.0);

    let margin_diff = initial_margin - maintenance_margin;
    let price_delta = margin_diff / input.position_size;
    let liquidation_price = if input.is_long {
        input.entry_price - price_delta
    } else {
        input.entry_price + price_delta
    };

    Ok(MarketsEngineOutput {
        bid_ask_spread_absolute: (spread_abs * 10000.0).round() / 10000.0,
        bid_ask_spread_pct: (spread_pct * 10000.0).round() / 10000.0,
        midpoint_price: (midpoint * 10000.0).round() / 10000.0,
        estimated_slippage_pct: (slippage_pct * 10000.0).round() / 10000.0,
        estimated_execution_price: (execution_price * 10000.0).round() / 10000.0,
        total_position_value: (total_pos_value * 100.0).round() / 100.0,
        initial_margin_required: (initial_margin * 100.0).round() / 100.0,
        maintenance_margin_required: (maintenance_margin * 100.0).round() / 100.0,
        liquidation_price: (liquidation_price * 10000.0).round() / 10000.0,
    })
}

#[cfg(test)]
mod tests {
    // Test code - .unwrap() on a known-good fixture is standard and acceptable here.
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    #[allow(clippy::unwrap_used)]
    fn test_markets_calculations() {
        let input = MarketsEngineInput {
            bid_price: 99.90,
            ask_price: 100.10,
            order_size: 500.0,
            available_liquidity: 10000.0,
            slippage_coefficient: 0.1,
            is_buy: true,
            entry_price: 100.0,
            position_size: 10.0,
            initial_margin_pct: 10.0,
            maintenance_margin_pct: 5.0,
            is_long: true,
        };

        let result = compute_markets_metrics(&input).unwrap();
        assert_eq!(result.bid_ask_spread_absolute, 0.20);
        assert_eq!(result.bid_ask_spread_pct, 0.20);
        assert_eq!(result.midpoint_price, 100.00);
        assert_eq!(result.estimated_slippage_pct, 0.50);
        assert_eq!(result.estimated_execution_price, 100.6005);
        assert_eq!(result.total_position_value, 1000.00);
        assert_eq!(result.initial_margin_required, 100.00);
        assert_eq!(result.maintenance_margin_required, 50.00);
        assert_eq!(result.liquidation_price, 95.00);
    }
}
