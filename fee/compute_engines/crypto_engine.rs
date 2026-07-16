//! # Crypto Compute Engine
//!
//! Computes impermanent loss, AMM swap execution fees, gas fee calculations,
//! and yield farming APY.

use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CryptoEngineInput {
    // Impermanent Loss Inputs
    pub initial_price_ratio: f64,
    pub final_price_ratio: f64,

    // AMM Swap Inputs
    pub swap_amount: f64,
    pub fee_tier_pct: f64, // e.g. 0.3 for 0.3%

    // Gas Inputs
    pub gas_limit: u64,
    pub base_fee_gwei: f64,
    pub priority_fee_gwei: f64,

    // Yield Farming Inputs
    pub apr_pct: f64,
    pub compounding_frequency: u32, // e.g. 365 for daily
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CryptoEngineOutput {
    pub impermanent_loss_pct: f64,
    pub swap_fee_amount: f64,
    pub swap_effective_input: f64,
    pub gas_fee_eth: f64,
    pub yield_farming_apy_pct: f64,
}

pub fn compute_crypto_metrics(input: &CryptoEngineInput) -> Result<CryptoEngineOutput, String> {
    if input.initial_price_ratio <= 0.0 || input.final_price_ratio <= 0.0 {
        return Err("Price ratios must be greater than zero".to_string());
    }
    if input.swap_amount < 0.0 {
        return Err("Swap amount cannot be negative".to_string());
    }
    if input.fee_tier_pct < 0.0 || input.fee_tier_pct > 100.0 {
        return Err("Fee tier percent must be between 0 and 100".to_string());
    }
    if input.compounding_frequency == 0 {
        return Err("Compounding frequency must be greater than zero".to_string());
    }

    // 1. Impermanent Loss
    // k = final_price_ratio / initial_price_ratio
    let k = input.final_price_ratio / input.initial_price_ratio;
    let il = (2.0 * k.sqrt()) / (1.0 + k) - 1.0;
    let il_pct = (il * 100.0 * 100.0).round() / 100.0;

    // 2. AMM Swap Execution Fee
    let swap_fee = input.swap_amount * (input.fee_tier_pct / 100.0);
    let swap_fee_rounded = (swap_fee * 1000000.0).round() / 1000000.0;
    let effective_input = input.swap_amount - swap_fee;
    let effective_input_rounded = (effective_input * 1000000.0).round() / 1000000.0;

    // 3. Gas Fee Model
    // gas_fee = gas_limit * (base_fee_gwei + priority_fee_gwei) * 10^-9
    let total_gas_price_gwei = input.base_fee_gwei + input.priority_fee_gwei;
    let gas_fee_eth = (input.gas_limit as f64) * total_gas_price_gwei * 1e-9;
    let gas_fee_eth_rounded = (gas_fee_eth * 1e9).round() / 1e9;

    // 4. Yield Farming APY
    // APY = (1 + APR / n)^n - 1
    let r = input.apr_pct / 100.0;
    let n = input.compounding_frequency as f64;
    let apy = (1.0 + r / n).powf(n) - 1.0;
    let apy_pct = (apy * 100.0 * 100.0).round() / 100.0;

    Ok(CryptoEngineOutput {
        impermanent_loss_pct: il_pct,
        swap_fee_amount: swap_fee_rounded,
        swap_effective_input: effective_input_rounded,
        gas_fee_eth: gas_fee_eth_rounded,
        yield_farming_apy_pct: apy_pct,
    })
}

#[cfg(test)]
mod tests {
    // Test code - .unwrap() on a known-good fixture is standard and acceptable here.
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    #[allow(clippy::unwrap_used)]
    fn test_crypto_calculations() {
        let input = CryptoEngineInput {
            initial_price_ratio: 1.0,
            final_price_ratio: 2.0,
            swap_amount: 1000.0,
            fee_tier_pct: 0.3,
            gas_limit: 21000,
            base_fee_gwei: 50.0,
            priority_fee_gwei: 2.0,
            apr_pct: 12.0,
            compounding_frequency: 12,
        };

        let result = compute_crypto_metrics(&input).unwrap();
        assert_eq!(result.impermanent_loss_pct, -5.72);
        assert_eq!(result.swap_fee_amount, 3.0);
        assert_eq!(result.swap_effective_input, 997.0);
        assert_eq!(result.gas_fee_eth, 0.001092);
        assert_eq!(result.yield_farming_apy_pct, 12.68);
    }
}
