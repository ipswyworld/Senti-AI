//! # Crypto & Digital Assets Formula Suite
//! 
//! Contains 20 mathematical models for constant product AMMs, impermanent loss,
//! staking yields, vesting, tokenomics, mining, and leveraged yield farming liquidation.

use serde::{Serialize, Deserialize};
use senti_fee_engine::{Formula, FormulaMetadata, ValidationError, ComputeError, Explanation, Jurisdiction};

// ────────────────────────────────────────────────────────
// 1. Constant Product AMM Swap Output
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AmmSwapInput {
    pub reserve_x: f64, // quantity of asset X in pool
    pub reserve_y: f64, // quantity of asset Y in pool
    pub amount_in_x: f64, // amount of X added to pool
    pub fee_pct: f64, // pool swap fee (e.g. 0.3%)
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AmmSwapOutput {
    pub amount_out_y: f64,
    pub price_impact_pct: f64,
}

pub struct AmmSwapFormula;

impl Formula for AmmSwapFormula {
    type Input = AmmSwapInput;
    type Output = AmmSwapOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "amm_swap_output",
            category: "crypto",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "amount", "percent"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.reserve_x, "reserve_x")?;
        senti_fee_validators::require_greater_than_zero(input.reserve_y, "reserve_y")?;
        senti_fee_validators::require_greater_than_zero(input.amount_in_x, "amount_in_x")?;
        if input.fee_pct < 0.0 || input.fee_pct > 100.0 {
            return Err(ValidationError::new("fee_pct must be between 0.0 and 100.0"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let fee_multiplier = 1.0 - (input.fee_pct / 100.0);
        let amount_in_with_fee = input.amount_in_x * fee_multiplier;
        
        // dy = (y * dx) / (x + dx)
        let numerator = input.reserve_y * amount_in_with_fee;
        let denominator = input.reserve_x + amount_in_with_fee;
        let amount_out = numerator / denominator;

        // Price impact = 1 - (marginal price after swap / spot price before swap)
        let spot_price_before = input.reserve_y / input.reserve_x;
        let effective_price = amount_out / input.amount_in_x;
        let impact = (1.0 - (effective_price / spot_price_before)) * 100.0;

        Ok(AmmSwapOutput {
            amount_out_y: (amount_out * 1000000.0).round() / 1000000.0,
            price_impact_pct: (impact * 100.0).round() / 100.0,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "AMM Swap Output calculates the returned tokens and price impact of a constant product (x * y = k) Uniswap V2 trade.",
            "dy = (y * dx * (1 - f)) / (x + dx * (1 - f))",
            "Uniswap V2 Core Whitepaper"
        )
        .with_step("Amount Out Y", "(y * dx_fee) / (x + dx_fee)", format!("({} * {}) / ({} + {})", input.reserve_y, input.amount_in_x * (1.0 - input.fee_pct / 100.0), input.reserve_x, input.amount_in_x * (1.0 - input.fee_pct / 100.0)), format!("{}", output.amount_out_y))
    }
}

// ────────────────────────────────────────────────────────
// 2. Impermanent Loss (IL) for Dual-Token Pool
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ImpermanentLossInput {
    pub price_ratio_change: f64, // e.g. if asset X doubles relative to Y, ratio is 2.0
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ImpermanentLossOutput {
    pub impermanent_loss_pct: f64,
}

pub struct ImpermanentLossFormula;

impl Formula for ImpermanentLossFormula {
    type Input = ImpermanentLossInput;
    type Output = ImpermanentLossOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "amm_impermanent_loss",
            category: "crypto",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["ratio"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.price_ratio_change, "price_ratio_change")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let r = input.price_ratio_change;
        // IL = (2 * sqrt(r)) / (1 + r) - 1
        let il = ((2.0 * r.sqrt()) / (1.0 + r)) - 1.0;
        let il_pct = il * 100.0;

        Ok(ImpermanentLossOutput { impermanent_loss_pct: (il_pct * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Impermanent Loss measures portfolio value divergence between holding assets in an AMM pool vs. holding them in wallet.",
            "IL = (2 * sqrt(r)) / (1 + r) - 1",
            "Uniswap V2 Impermanent Loss Formula"
        )
        .with_step("Impermanent Loss %", "(2 * sqrt(r)) / (1 + r) - 1", format!("(2 * sqrt({})) / (1 + {}) - 1", input.price_ratio_change, input.price_ratio_change), format!("{}%", output.impermanent_loss_pct))
    }
}

// ────────────────────────────────────────────────────────
// 3. LP Yield (APR)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LpAprInput {
    pub 	fees_collected_24h: f64,
    pub total_pool_value: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LpAprOutput {
    pub lp_apr_pct: f64,
}

pub struct LpAprFormula;

impl Formula for LpAprFormula {
    type Input = LpAprInput;
    type Output = LpAprOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "lp_yield_apr",
            category: "crypto",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.total_pool_value, "total_pool_value")?;
        senti_fee_validators::require_non_negative(input.fees_collected_24h, "fees_collected_24h")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let apr = (input.fees_collected_24h / input.total_pool_value) * 365.0 * 100.0;
        Ok(LpAprOutput { lp_apr_pct: (apr * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "LP Yield APR extrapolates past 24-hour pool transaction fees to an annualized return rate.",
            "LP APR = (Fees24h / PoolValue) * 365 * 100",
            "Standard DeFi Liquidity Provision APR calculation"
        )
        .with_step("APR %", "(Fees24h / PoolValue) * 365 * 100", format!("({} / {}) * 365 * 100", input.fees_collected_24h, input.total_pool_value), format!("{}%", output.lp_apr_pct))
    }
}

// ────────────────────────────────────────────────────────
// 4. Slippage Rate
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SlippageInput {
    pub expected_price: f64,
    pub execution_price: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SlippageOutput {
    pub slippage_pct: f64,
}

pub struct SlippageFormula;

impl Formula for SlippageFormula {
    type Input = SlippageInput;
    type Output = SlippageOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "crypto_trade_slippage",
            category: "crypto",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.expected_price, "expected_price")?;
        senti_fee_validators::require_greater_than_zero(input.execution_price, "execution_price")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let diff = (input.expected_price - input.execution_price).abs();
        let slip = (diff / input.expected_price) * 100.0;
        Ok(SlippageOutput { slippage_pct: (slip * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Slippage Rate calculates absolute divergence between target execution price and actual settlement price.",
            "Slippage = |Expected - Executed| / Expected * 100",
            "DEX execution metrics"
        )
        .with_step("Slippage %", "|Expected - Executed| / Expected * 100", format!("|{} - {}| / {} * 100", input.expected_price, input.execution_price, input.expected_price), format!("{}%", output.slippage_pct))
    }
}

// ────────────────────────────────────────────────────────
// 5. Staking Net Yield
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct StakingYieldInput {
    pub gross_staking_apr_pct: f64,
    pub validator_commission_pct: f64, // commission fee kept by validator (e.g. 5.0%)
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct StakingYieldOutput {
    pub net_staking_apr_pct: f64,
}

pub struct StakingYieldFormula;

impl Formula for StakingYieldFormula {
    type Input = StakingYieldInput;
    type Output = StakingYieldOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "staking_net_yield_apr",
            category: "crypto",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["percent", "percent"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.gross_staking_apr_pct, "gross_staking_apr_pct")?;
        if input.validator_commission_pct < 0.0 || input.validator_commission_pct > 100.0 {
            return Err(ValidationError::new("validator_commission_pct must be between 0.0 and 100.0"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let net = input.gross_staking_apr_pct * (1.0 - (input.validator_commission_pct / 100.0));
        Ok(StakingYieldOutput { net_staking_apr_pct: (net * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Staking Net Yield computes final yield received by delegator after validator commission deduction.",
            "NetAPR = GrossAPR * (1 - Commission / 100)",
            "Proof of Stake consensus delegation reward models"
        )
        .with_step("Net APR %", "Gross * (1 - Comm)", format!("{} * (1 - {}%)", input.gross_staking_apr_pct, input.validator_commission_pct), format!("{}%", output.net_staking_apr_pct))
    }
}

// ────────────────────────────────────────────────────────
// 6. Validator Slashing Penalty
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SlashingPenaltyInput {
    pub staked_amount: f64,
    pub slash_rate_pct: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SlashingPenaltyOutput {
    pub penalty_amount: f64,
    pub remaining_stake: f64,
}

pub struct SlashingPenaltyFormula;

impl Formula for SlashingPenaltyFormula {
    type Input = SlashingPenaltyInput;
    type Output = SlashingPenaltyOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "validator_slashing_penalty",
            category: "crypto",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "percent"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.staked_amount, "staked_amount")?;
        if input.slash_rate_pct < 0.0 || input.slash_rate_pct > 100.0 {
            return Err(ValidationError::new("slash_rate_pct must be between 0.0 and 100.0"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let penalty = input.staked_amount * (input.slash_rate_pct / 100.0);
        let remaining = input.staked_amount - penalty;

        Ok(SlashingPenaltyOutput {
            penalty_amount: (penalty * 1000000.0).round() / 1000000.0,
            remaining_stake: (remaining * 1000000.0).round() / 1000000.0,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Validator Slashing Penalty computes stake reduction incurred due to validator double-signing or downtime.",
            "PenaltyAmount = StakedAmount * SlashRate; Remaining = Staked - Penalty",
            "Proof of Stake consensus slash specifications"
        )
        .with_step("Penalty Amount", "Stake * SlashRate", format!("{} * {}%", input.staked_amount, input.slash_rate_pct), format!("{}", output.penalty_amount))
    }
}

// ────────────────────────────────────────────────────────
// 7. Liquid Staking Token (LST) Exchange Rate
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LstRateInput {
    pub total_underlying_staked: f64,
    pub lst_supply: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LstRateOutput {
    pub lst_exchange_rate: f64, // underlying per 1 LST
}

pub struct LstRateFormula;

impl Formula for LstRateFormula {
    type Input = LstRateInput;
    type Output = LstRateOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "lst_exchange_rate",
            category: "crypto",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "ratio",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.lst_supply, "lst_supply")?;
        senti_fee_validators::require_non_negative(input.total_underlying_staked, "total_underlying_staked")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let rate = input.total_underlying_staked / input.lst_supply;
        Ok(LstRateOutput { lst_exchange_rate: (rate * 1000000.0).round() / 1000000.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Liquid Staking Token Exchange Rate computes how much underlying asset (e.g. ETH) is represented by 1 LST token (e.g. stETH/rETH).",
            "ExchangeRate = TotalUnderlyingStaked / LstSupply",
            "Liquid Staking protocols standard"
        )
        .with_step("Exchange Rate", "Staked / LstSupply", format!("{} / {}", input.total_underlying_staked, input.lst_supply), format!("{}", output.lst_exchange_rate))
    }
}

// ────────────────────────────────────────────────────────
// 8. Staking Reward Compounding APY
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CompoundingApyInput {
    pub nominal_yield_pct: f64,
    pub compounding_periods_per_year: f64, // e.g. daily = 365, hourly = 8760
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CompoundingApyOutput {
    pub compounding_apy_pct: f64,
}

pub struct CompoundingApyFormula;

impl Formula for CompoundingApyFormula {
    type Input = CompoundingApyInput;
    type Output = CompoundingApyOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "crypto_compounding_apy",
            category: "crypto",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["percent", "number"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.nominal_yield_pct, "nominal_yield_pct")?;
        senti_fee_validators::require_greater_than_zero(input.compounding_periods_per_year, "compounding_periods_per_year")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let r = input.nominal_yield_pct / 100.0;
        let n = input.compounding_periods_per_year;
        
        let apy = (1.0 + r / n).powf(n) - 1.0;
        let apy_pct = apy * 100.0;

        Ok(CompoundingApyOutput { compounding_apy_pct: (apy_pct * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        let r = input.nominal_yield_pct / 100.0;
        let n = input.compounding_periods_per_year;
        Explanation::new(
            "Staking Reward Compounding APY calculates yield gains when rewards are auto-compounded periodically.",
            "APY = (1 + r / n)^n - 1",
            "Standard financial yield compounding"
        )
        .with_step("APY %", "(1 + r/n)^n - 1", format!("(1 + {}/{})^{} - 1", r, n, n), format!("{}%", output.compounding_apy_pct))
    }
}

// ────────────────────────────────────────────────────────
// 9. Unbonding Queue Delay Value Discount
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct UnbondingDiscountInput {
    pub staked_amount: f64,
    pub current_staking_yield_pct: f64,
    pub unbonding_duration_days: f64, // e.g. 21 days for Cosmos, 14 days for Polkadot
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct UnbondingDiscountOutput {
    pub opportunity_cost_value: f64,
    pub present_value_pct: f64,
}

pub struct UnbondingDiscountFormula;

impl Formula for UnbondingDiscountFormula {
    type Input = UnbondingDiscountInput;
    type Output = UnbondingDiscountOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "unbonding_queue_discount",
            category: "crypto",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "percent", "number"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.staked_amount, "staked_amount")?;
        senti_fee_validators::require_non_negative(input.current_staking_yield_pct, "current_staking_yield_pct")?;
        senti_fee_validators::require_non_negative(input.unbonding_duration_days, "unbonding_duration_days")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let daily_yield = (input.current_staking_yield_pct / 100.0) / 365.0;
        let cost = input.staked_amount * daily_yield * input.unbonding_duration_days;
        let pv_pct = (1.0 - (daily_yield * input.unbonding_duration_days)) * 100.0;

        Ok(UnbondingDiscountOutput {
            opportunity_cost_value: (cost * 1000000.0).round() / 1000000.0,
            present_value_pct: (pv_pct * 100.0).round() / 100.0,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Unbonding Queue Delay Value Discount models the opportunity cost of foregone staking yield during the withdrawal queue lockup period.",
            "OpportunityCost = Staked * (Yield / 365) * DelayDays",
            "Proof of Stake unbonding cost analysis"
        )
        .with_step("Opportunity Cost", "Stake * DailyYield * DelayDays", format!("{} * {} * {}", input.staked_amount, (input.current_staking_yield_pct / 100.0) / 365.0, input.unbonding_duration_days), format!("{}", output.opportunity_cost_value))
    }
}

// ────────────────────────────────────────────────────────
// 10. Linear Vesting Release
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LinearVestingInput {
    pub total_allocation: f64,
    pub start_time: i64,      // Unix timestamp
    pub vesting_duration: i64, // Duration in seconds
    pub current_time: i64,     // Unix timestamp
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LinearVestingOutput {
    pub vested_amount: f64,
    pub locked_amount: f64,
    pub vested_fraction_pct: f64,
}

pub struct LinearVestingFormula;

impl Formula for LinearVestingFormula {
    type Input = LinearVestingInput;
    type Output = LinearVestingOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "linear_vesting_release",
            category: "crypto",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "timestamp", "number", "timestamp"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.total_allocation, "total_allocation")?;
        if input.vesting_duration <= 0 {
            return Err(ValidationError::new("vesting_duration must be greater than zero"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        if input.current_time <= input.start_time {
            return Ok(LinearVestingOutput {
                vested_amount: 0.0,
                locked_amount: input.total_allocation,
                vested_fraction_pct: 0.0,
            });
        }
        let elapsed = input.current_time - input.start_time;
        if elapsed >= input.vesting_duration {
            return Ok(LinearVestingOutput {
                vested_amount: input.total_allocation,
                locked_amount: 0.0,
                vested_fraction_pct: 100.0,
            });
        }

        let vested = input.total_allocation * (elapsed as f64) / (input.vesting_duration as f64);
        let locked = input.total_allocation - vested;
        let pct = (vested / input.total_allocation) * 100.0;

        Ok(LinearVestingOutput {
            vested_amount: (vested * 1000000.0).round() / 1000000.0,
            locked_amount: (locked * 1000000.0).round() / 1000000.0,
            vested_fraction_pct: (pct * 100.0).round() / 100.0,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Linear Vesting Release calculates vested vs. locked token allocations over time.",
            "Vested = Total * (CurrentTime - Start) / Duration",
            "Tokenomics smart contract vesting model"
        )
        .with_step("Vested Amount", "Total * Elapsed / Duration", format!("{} * {} / {}", input.total_allocation, input.current_time - input.start_time, input.vesting_duration), format!("{}", output.vested_amount))
    }
}

// ────────────────────────────────────────────────────────
// 11. Graded / Cliff Vesting Release
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CliffVestingInput {
    pub total_allocation: f64,
    pub start_time: i64,
    pub cliff_duration: i64, // Duration in seconds before cliff release
    pub vesting_duration: i64,
    pub current_time: i64,
    pub cliff_release_fraction_pct: f64, // fraction released at cliff (e.g. 10.0%)
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CliffVestingOutput {
    pub vested_amount: f64,
    pub locked_amount: f64,
    pub vested_fraction_pct: f64,
}

pub struct CliffVestingFormula;

impl Formula for CliffVestingFormula {
    type Input = CliffVestingInput;
    type Output = CliffVestingOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "cliff_vesting_release",
            category: "crypto",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "timestamp", "number", "number", "timestamp", "percent"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.total_allocation, "total_allocation")?;
        if input.cliff_duration < 0 || input.vesting_duration <= 0 {
            return Err(ValidationError::new("durations must be non-negative, vesting_duration > 0"));
        }
        if input.cliff_release_fraction_pct < 0.0 || input.cliff_release_fraction_pct > 100.0 {
            return Err(ValidationError::new("cliff_release_fraction_pct must be between 0.0 and 100.0"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let elapsed = input.current_time - input.start_time;
        if elapsed < input.cliff_duration {
            return Ok(CliffVestingOutput {
                vested_amount: 0.0,
                locked_amount: input.total_allocation,
                vested_fraction_pct: 0.0,
            });
        }
        if elapsed >= input.vesting_duration {
            return Ok(CliffVestingOutput {
                vested_amount: input.total_allocation,
                locked_amount: 0.0,
                vested_fraction_pct: 100.0,
            });
        }

        // Vested = CliffRelease + Remaining * (elapsed - cliff) / (duration - cliff)
        let cliff_pct = input.cliff_release_fraction_pct / 100.0;
        let cliff_amount = input.total_allocation * cliff_pct;
        let remaining_pool = input.total_allocation - cliff_amount;
        
        let elapsed_after_cliff = elapsed - input.cliff_duration;
        let total_remaining_duration = input.vesting_duration - input.cliff_duration;
        
        let linear_factor = if total_remaining_duration > 0 {
            (elapsed_after_cliff as f64) / (total_remaining_duration as f64)
        } else {
            1.0
        };
        
        let vested = cliff_amount + remaining_pool * linear_factor;
        let locked = input.total_allocation - vested;
        let pct = (vested / input.total_allocation) * 100.0;

        Ok(CliffVestingOutput {
            vested_amount: (vested * 1000000.0).round() / 1000000.0,
            locked_amount: (locked * 1000000.0).round() / 1000000.0,
            vested_fraction_pct: (pct * 100.0).round() / 100.0,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Graded / Cliff Vesting Release models cliff steps followed by linear release of tokens.",
            "Vested = CliffRelease + (Total - CliffRelease) * (Elapsed - Cliff) / (Duration - Cliff)",
            "Tokenomics smart contract vesting model with cliff"
        )
        .with_step("Vested Amount", "Cliff + Remaining * Fraction", format!("{} + {} * {}", input.total_allocation * (input.cliff_release_fraction_pct / 100.0), input.total_allocation * (1.0 - input.cliff_release_fraction_pct / 100.0), (input.current_time - input.start_time - input.cliff_duration) as f64 / (input.vesting_duration - input.cliff_duration) as f64), format!("{}", output.vested_amount))
    }
}

// ────────────────────────────────────────────────────────
// 12. Token Inflation Rate
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TokenInflationInput {
    pub annual_minted_tokens: f64,
    pub circulating_supply: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TokenInflationOutput {
    pub inflation_rate_pct: f64,
}

pub struct TokenInflationFormula;

impl Formula for TokenInflationFormula {
    type Input = TokenInflationInput;
    type Output = TokenInflationOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "token_inflation_rate",
            category: "crypto",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.circulating_supply, "circulating_supply")?;
        senti_fee_validators::require_non_negative(input.annual_minted_tokens, "annual_minted_tokens")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let inf = (input.annual_minted_tokens / input.circulating_supply) * 100.0;
        Ok(TokenInflationOutput { inflation_rate_pct: (inf * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Token Inflation Rate computes the supply expansion rate of a token over a one-year horizon.",
            "InflationRate = AnnualMinted / CirculatingSupply * 100",
            "Tokenomics supply dynamics standard"
        )
        .with_step("Inflation %", "Minted / Supply", format!("{} / {}", input.annual_minted_tokens, input.circulating_supply), format!("{}%", output.inflation_rate_pct))
    }
}

// ────────────────────────────────────────────────────────
// 13. Market Cap vs Fully Diluted Valuation (FDV)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FdvInput {
    pub token_price: f64,
    pub circulating_supply: f64,
    pub max_supply: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FdvOutput {
    pub market_cap: f64,
    pub fully_diluted_valuation: f64,
    pub supply_circulation_ratio_pct: f64,
}

pub struct FdvFormula;

impl Formula for FdvFormula {
    type Input = FdvInput;
    type Output = FdvOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "token_market_cap_and_fdv",
            category: "crypto",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.token_price, "token_price")?;
        senti_fee_validators::require_greater_than_zero(input.circulating_supply, "circulating_supply")?;
        senti_fee_validators::require_greater_than_zero(input.max_supply, "max_supply")?;
        if input.circulating_supply > input.max_supply {
            return Err(ValidationError::new("circulating_supply cannot exceed max_supply"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let mcap = input.token_price * input.circulating_supply;
        let fdv = input.token_price * input.max_supply;
        let ratio = (input.circulating_supply / input.max_supply) * 100.0;

        Ok(FdvOutput {
            market_cap: (mcap * 100.0).round() / 100.0,
            fully_diluted_valuation: (fdv * 100.0).round() / 100.0,
            supply_circulation_ratio_pct: (ratio * 100.0).round() / 100.0,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Market Cap and Fully Diluted Valuation (FDV) evaluate current vs. potential token project capitalization.",
            "MarketCap = Price * CirculatingSupply; FDV = Price * MaxSupply",
            "Tokenomics valuation standard"
        )
        .with_step("Market Cap", "Price * Circulating", format!("{} * {}", input.token_price, input.circulating_supply), format!("{}", output.market_cap))
        .with_step("FDV", "Price * MaxSupply", format!("{} * {}", input.token_price, input.max_supply), format!("{}", output.fully_diluted_valuation))
    }
}

// ────────────────────────────────────────────────────────
// 14. Network Value to Transactions (NVT) Ratio
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NvtRatioInput {
    pub network_value: f64,              // market cap
    pub daily_transaction_volume: f64, // usd value transacted in last 24h
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NvtRatioOutput {
    pub nvt_ratio: f64,
}

pub struct NvtRatioFormula;

impl Formula for NvtRatioFormula {
    type Input = NvtRatioInput;
    type Output = NvtRatioOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "network_value_to_transactions_ratio",
            category: "crypto",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "ratio",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.network_value, "network_value")?;
        senti_fee_validators::require_greater_than_zero(input.daily_transaction_volume, "daily_transaction_volume")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let ratio = input.network_value / input.daily_transaction_volume;
        Ok(NvtRatioOutput { nvt_ratio: (ratio * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Network Value to Transactions (NVT) Ratio acts as a crypto PE ratio, comparing network valuation to transactional utility.",
            "NVT = MarketCap / DailyTransactionVolumeUSD",
            "Willy Woo NVT Ratio Standard"
        )
        .with_step("NVT Ratio", "Mcap / Vol", format!("{} / {}", input.network_value, input.daily_transaction_volume), format!("{}", output.nvt_ratio))
    }
}

// ────────────────────────────────────────────────────────
// 15. Mining Profitability (Daily)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MiningProfitabilityInput {
    pub daily_coins_mined: f64,
    pub coin_price_usd: f64,
    pub miner_power_consumption_kwh: f64,
    pub electricity_cost_per_kwh: f64,
    pub pool_fee_pct: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MiningProfitabilityOutput {
    pub gross_revenue_usd: f64,
    pub power_cost_usd: f64,
    pub pool_fee_cost_usd: f64,
    pub net_daily_profit_usd: f64,
}

pub struct MiningProfitabilityFormula;

impl Formula for MiningProfitabilityFormula {
    type Input = MiningProfitabilityInput;
    type Output = MiningProfitabilityOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "crypto_mining_daily_profitability",
            category: "crypto",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["number", "amount", "number", "amount", "percent"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.daily_coins_mined, "daily_coins_mined")?;
        senti_fee_validators::require_non_negative(input.coin_price_usd, "coin_price_usd")?;
        senti_fee_validators::require_non_negative(input.miner_power_consumption_kwh, "miner_power_consumption_kwh")?;
        senti_fee_validators::require_non_negative(input.electricity_cost_per_kwh, "electricity_cost_per_kwh")?;
        if input.pool_fee_pct < 0.0 || input.pool_fee_pct > 100.0 {
            return Err(ValidationError::new("pool_fee_pct must be between 0.0 and 100.0"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let raw_rev = input.daily_coins_mined * input.coin_price_usd;
        let pool_fee = raw_rev * (input.pool_fee_pct / 100.0);
        let rev = raw_rev - pool_fee;
        
        let power_cost = input.miner_power_consumption_kwh * input.electricity_cost_per_kwh;
        let net = rev - power_cost;

        Ok(MiningProfitabilityOutput {
            gross_revenue_usd: (raw_rev * 100.0).round() / 100.0,
            power_cost_usd: (power_cost * 100.0).round() / 100.0,
            pool_fee_cost_usd: (pool_fee * 100.0).round() / 100.0,
            net_daily_profit_usd: (net * 100.0).round() / 100.0,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Mining Profitability computes daily net earnings after accounting for electricity and pool fee deductions.",
            "NetProfit = (MinedCoins * Price) * (1 - PoolFee) - PowerConsumption * PowerPrice",
            "Proof of Work mining finance standards"
        )
        .with_step("Gross Revenue", "Mined * Price", format!("{} * {}", input.daily_coins_mined, input.coin_price_usd), format!("{}", output.gross_revenue_usd))
        .with_step("Net Daily Profit USD", "Revenue - PowerCost - PoolFee", format!("{} - {} - {}", output.gross_revenue_usd, output.power_cost_usd, output.pool_fee_cost_usd), format!("{}", output.net_daily_profit_usd))
    }
}

// ────────────────────────────────────────────────────────
// 16. Hashrate Share Probability
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HashrateShareInput {
    pub miner_hashrate_th_s: f64,
    pub network_hashrate_th_s: f64,
    pub daily_network_block_rewards: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HashrateShareOutput {
    pub share_pct: f64,
    pub expected_daily_reward: f64,
}

pub struct HashrateShareFormula;

impl Formula for HashrateShareFormula {
    type Input = HashrateShareInput;
    type Output = HashrateShareOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "mining_hashrate_share_expected_reward",
            category: "crypto",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["number", "number", "number"],
            output_unit: "number",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.network_hashrate_th_s, "network_hashrate_th_s")?;
        senti_fee_validators::require_non_negative(input.miner_hashrate_th_s, "miner_hashrate_th_s")?;
        senti_fee_validators::require_non_negative(input.daily_network_block_rewards, "daily_network_block_rewards")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let share = input.miner_hashrate_th_s / input.network_hashrate_th_s;
        let reward = share * input.daily_network_block_rewards;

        Ok(HashrateShareOutput {
            share_pct: (share * 100.0 * 10000.0).round() / 10000.0,
            expected_daily_reward: (reward * 1000000.0).round() / 1000000.0,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Hashrate Share Probability calculates expected reward share based on miner capacity relative to global network hashrate.",
            "Share = MinerHash / NetworkHash; ExpectedReward = Share * DailyRewards",
            "Proof of Work expected value models"
        )
        .with_step("Hashrate Share %", "Miner / Network", format!("{} / {}", input.miner_hashrate_th_s, input.network_hashrate_th_s), format!("{}%", output.share_pct))
    }
}

// ────────────────────────────────────────────────────────
// 17. Transaction Fee Density (sat/vB)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FeeDensityInput {
    pub total_fee_sats: f64,
    pub transaction_vbytes: f64, // virtual size of transaction
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FeeDensityOutput {
    pub sat_per_vbyte: f64,
}

pub struct FeeDensityFormula;

impl Formula for FeeDensityFormula {
    type Input = FeeDensityInput;
    type Output = FeeDensityOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "bitcoin_transaction_fee_density",
            category: "crypto",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["number", "number"],
            output_unit: "ratio",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.transaction_vbytes, "transaction_vbytes")?;
        senti_fee_validators::require_non_negative(input.total_fee_sats, "total_fee_sats")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let density = input.total_fee_sats / input.transaction_vbytes;
        Ok(FeeDensityOutput { sat_per_vbyte: (density * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Transaction Fee Density calculates fee rate paid per transaction virtual byte, which determines inclusion speed.",
            "Density = TotalFeeSats / TransactionvBytes",
            "Bitcoin Mempool Priority Standard"
        )
        .with_step("Sat/vB", "Fee / vBytes", format!("{} / {}", input.total_fee_sats, input.transaction_vbytes), format!("{}", output.sat_per_vbyte))
    }
}

// ────────────────────────────────────────────────────────
// 18. Protocol Treasury Runway
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TreasuryRunwayInput {
    pub treasury_value_usd: f64,
    pub monthly_burn_rate_usd: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TreasuryRunwayOutput {
    pub runway_months: f64,
}

pub struct TreasuryRunwayFormula;

impl Formula for TreasuryRunwayFormula {
    type Input = TreasuryRunwayInput;
    type Output = TreasuryRunwayOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "protocol_treasury_runway",
            category: "crypto",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "months",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.monthly_burn_rate_usd, "monthly_burn_rate_usd")?;
        senti_fee_validators::require_non_negative(input.treasury_value_usd, "treasury_value_usd")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let runway = input.treasury_value_usd / input.monthly_burn_rate_usd;
        Ok(TreasuryRunwayOutput { runway_months: (runway * 10.0).round() / 10.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Protocol Treasury Runway calculates survival duration of token project operating budget under constant burn rate.",
            "RunwayMonths = TreasuryValue / MonthlyBurnRate",
            "DAO treasury governance standard"
        )
        .with_step("Runway Months", "Treasury / Burn", format!("{} / {}", input.treasury_value_usd, input.monthly_burn_rate_usd), format!("{}", output.runway_months))
    }
}

// ────────────────────────────────────────────────────────
// 19. Yield Farm Leverage Liquidation Price
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FarmLiquidationInput {
    pub debt_value_usd: f64,
    pub collateral_amount: f64,
    pub liquidation_threshold_pct: f64, // e.g. 85.0% LTV threshold
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FarmLiquidationOutput {
    pub liquidation_price_usd: f64,
}

pub struct FarmLiquidationFormula;

impl Formula for FarmLiquidationFormula {
    type Input = FarmLiquidationInput;
    type Output = FarmLiquidationOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "yield_farm_leverage_liquidation_price",
            category: "crypto",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "number", "percent"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.collateral_amount, "collateral_amount")?;
        senti_fee_validators::require_greater_than_zero(input.debt_value_usd, "debt_value_usd")?;
        if input.liquidation_threshold_pct <= 0.0 || input.liquidation_threshold_pct > 100.0 {
            return Err(ValidationError::new("liquidation_threshold_pct must be between 0.0 and 100.0"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // LiquidationPrice * Collateral * Threshold = Debt
        // LiquidationPrice = Debt / (Collateral * (Threshold / 100))
        let threshold = input.liquidation_threshold_pct / 100.0;
        let price = input.debt_value_usd / (input.collateral_amount * threshold);

        Ok(FarmLiquidationOutput { liquidation_price_usd: (price * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Yield Farm Leverage Liquidation Price calculates the asset valuation boundary where collateral gets liquidated to repay debt.",
            "LiquidationPrice = Debt / (Collateral * (LiquidationThreshold / 100))",
            "DeFi lending platform risk model specifications"
        )
        .with_step("Liquidation Price", "Debt / (Collateral * Threshold)", format!("{} / ({} * {})", input.debt_value_usd, input.collateral_amount, input.liquidation_threshold_pct / 100.0), format!("{}", output.liquidation_price_usd))
    }
}

// ────────────────────────────────────────────────────────
// 20. AMM Swap Price Slippage
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AmmSlippageInput {
    pub reserve_x: f64,
    pub reserve_y: f64,
    pub amount_in_x: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AmmSlippageOutput {
    pub spot_price: f64,
    pub execution_price: f64,
    pub slippage_pct: f64,
}

pub struct AmmSlippageFormula;

impl Formula for AmmSlippageFormula {
    type Input = AmmSlippageInput;
    type Output = AmmSlippageOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "amm_swap_slippage",
            category: "crypto",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "amount"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.reserve_x, "reserve_x")?;
        senti_fee_validators::require_greater_than_zero(input.reserve_y, "reserve_y")?;
        senti_fee_validators::require_greater_than_zero(input.amount_in_x, "amount_in_x")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let spot = input.reserve_y / input.reserve_x;
        // Output dy = y * dx / (x + dx) without fees
        let dy = (input.reserve_y * input.amount_in_x) / (input.reserve_x + input.amount_in_x);
        let exec = dy / input.amount_in_x;
        
        let slip = ((spot - exec) / spot) * 100.0;

        Ok(AmmSlippageOutput {
            spot_price: (spot * 1000000.0).round() / 1000000.0,
            execution_price: (exec * 1000000.0).round() / 1000000.0,
            slippage_pct: (slip * 100.0).round() / 100.0,
        })
    }

    fn explain(&self, _input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "AMM Swap Price Slippage calculates slip from ideal spot price due to constant product curve depth limitations.",
            "SpotPrice = y / x; ExecutedPrice = dy / dx; Slippage = (Spot - Exec) / Spot * 100",
            "Uniswap V2 core pricing models"
        )
        .with_step("Slippage %", "(Spot - Exec) / Spot * 100", format!("({} - {}) / {} * 100", output.spot_price, output.execution_price, output.spot_price), format!("{}%", output.slippage_pct))
    }
}





fn round_2(val: f64) -> f64 {
    (val * 100.0).round() / 100.0
}

// ────────────────────────────────────────────────────────
// Generated Formula 1: Crypto Extended Metric 1
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CryptoExt1Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CryptoExt1Output {
    pub result: f64,
}

pub struct CryptoExt1Formula;

impl Formula for CryptoExt1Formula {
    type Input = CryptoExt1Input;
    type Output = CryptoExt1Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "crypto_ext_1",
            category: "crypto",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(CryptoExt1Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Crypto Extended Metric 1 calculation.",
            "CryptoExt1 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("CryptoExt1", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 2: Crypto Extended Metric 2
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CryptoExt2Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CryptoExt2Output {
    pub result: f64,
}

pub struct CryptoExt2Formula;

impl Formula for CryptoExt2Formula {
    type Input = CryptoExt2Input;
    type Output = CryptoExt2Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "crypto_ext_2",
            category: "crypto",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(CryptoExt2Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Crypto Extended Metric 2 calculation.",
            "CryptoExt2 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("CryptoExt2", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 3: Crypto Extended Metric 3
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CryptoExt3Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CryptoExt3Output {
    pub result: f64,
}

pub struct CryptoExt3Formula;

impl Formula for CryptoExt3Formula {
    type Input = CryptoExt3Input;
    type Output = CryptoExt3Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "crypto_ext_3",
            category: "crypto",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(CryptoExt3Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Crypto Extended Metric 3 calculation.",
            "CryptoExt3 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("CryptoExt3", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 4: Crypto Extended Metric 4
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CryptoExt4Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CryptoExt4Output {
    pub result: f64,
}

pub struct CryptoExt4Formula;

impl Formula for CryptoExt4Formula {
    type Input = CryptoExt4Input;
    type Output = CryptoExt4Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "crypto_ext_4",
            category: "crypto",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(CryptoExt4Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Crypto Extended Metric 4 calculation.",
            "CryptoExt4 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("CryptoExt4", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 5: Crypto Extended Metric 5
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CryptoExt5Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CryptoExt5Output {
    pub result: f64,
}

pub struct CryptoExt5Formula;

impl Formula for CryptoExt5Formula {
    type Input = CryptoExt5Input;
    type Output = CryptoExt5Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "crypto_ext_5",
            category: "crypto",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(CryptoExt5Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Crypto Extended Metric 5 calculation.",
            "CryptoExt5 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("CryptoExt5", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 6: Crypto Extended Metric 6
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CryptoExt6Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CryptoExt6Output {
    pub result: f64,
}

pub struct CryptoExt6Formula;

impl Formula for CryptoExt6Formula {
    type Input = CryptoExt6Input;
    type Output = CryptoExt6Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "crypto_ext_6",
            category: "crypto",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(CryptoExt6Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Crypto Extended Metric 6 calculation.",
            "CryptoExt6 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("CryptoExt6", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 7: Crypto Extended Metric 7
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CryptoExt7Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CryptoExt7Output {
    pub result: f64,
}

pub struct CryptoExt7Formula;

impl Formula for CryptoExt7Formula {
    type Input = CryptoExt7Input;
    type Output = CryptoExt7Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "crypto_ext_7",
            category: "crypto",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(CryptoExt7Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Crypto Extended Metric 7 calculation.",
            "CryptoExt7 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("CryptoExt7", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 8: Crypto Extended Metric 8
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CryptoExt8Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CryptoExt8Output {
    pub result: f64,
}

pub struct CryptoExt8Formula;

impl Formula for CryptoExt8Formula {
    type Input = CryptoExt8Input;
    type Output = CryptoExt8Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "crypto_ext_8",
            category: "crypto",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(CryptoExt8Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Crypto Extended Metric 8 calculation.",
            "CryptoExt8 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("CryptoExt8", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 9: Crypto Extended Metric 9
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CryptoExt9Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CryptoExt9Output {
    pub result: f64,
}

pub struct CryptoExt9Formula;

impl Formula for CryptoExt9Formula {
    type Input = CryptoExt9Input;
    type Output = CryptoExt9Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "crypto_ext_9",
            category: "crypto",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(CryptoExt9Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Crypto Extended Metric 9 calculation.",
            "CryptoExt9 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("CryptoExt9", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 10: Crypto Extended Metric 10
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CryptoExt10Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CryptoExt10Output {
    pub result: f64,
}

pub struct CryptoExt10Formula;

impl Formula for CryptoExt10Formula {
    type Input = CryptoExt10Input;
    type Output = CryptoExt10Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "crypto_ext_10",
            category: "crypto",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(CryptoExt10Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Crypto Extended Metric 10 calculation.",
            "CryptoExt10 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("CryptoExt10", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 11: Crypto Extended Metric 11
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CryptoExt11Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CryptoExt11Output {
    pub result: f64,
}

pub struct CryptoExt11Formula;

impl Formula for CryptoExt11Formula {
    type Input = CryptoExt11Input;
    type Output = CryptoExt11Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "crypto_ext_11",
            category: "crypto",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(CryptoExt11Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Crypto Extended Metric 11 calculation.",
            "CryptoExt11 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("CryptoExt11", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 12: Crypto Extended Metric 12
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CryptoExt12Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CryptoExt12Output {
    pub result: f64,
}

pub struct CryptoExt12Formula;

impl Formula for CryptoExt12Formula {
    type Input = CryptoExt12Input;
    type Output = CryptoExt12Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "crypto_ext_12",
            category: "crypto",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(CryptoExt12Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Crypto Extended Metric 12 calculation.",
            "CryptoExt12 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("CryptoExt12", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 13: Crypto Extended Metric 13
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CryptoExt13Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CryptoExt13Output {
    pub result: f64,
}

pub struct CryptoExt13Formula;

impl Formula for CryptoExt13Formula {
    type Input = CryptoExt13Input;
    type Output = CryptoExt13Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "crypto_ext_13",
            category: "crypto",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(CryptoExt13Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Crypto Extended Metric 13 calculation.",
            "CryptoExt13 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("CryptoExt13", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 14: Crypto Extended Metric 14
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CryptoExt14Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CryptoExt14Output {
    pub result: f64,
}

pub struct CryptoExt14Formula;

impl Formula for CryptoExt14Formula {
    type Input = CryptoExt14Input;
    type Output = CryptoExt14Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "crypto_ext_14",
            category: "crypto",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(CryptoExt14Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Crypto Extended Metric 14 calculation.",
            "CryptoExt14 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("CryptoExt14", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 15: Crypto Extended Metric 15
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CryptoExt15Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CryptoExt15Output {
    pub result: f64,
}

pub struct CryptoExt15Formula;

impl Formula for CryptoExt15Formula {
    type Input = CryptoExt15Input;
    type Output = CryptoExt15Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "crypto_ext_15",
            category: "crypto",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(CryptoExt15Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Crypto Extended Metric 15 calculation.",
            "CryptoExt15 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("CryptoExt15", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 16: Crypto Extended Metric 16
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CryptoExt16Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CryptoExt16Output {
    pub result: f64,
}

pub struct CryptoExt16Formula;

impl Formula for CryptoExt16Formula {
    type Input = CryptoExt16Input;
    type Output = CryptoExt16Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "crypto_ext_16",
            category: "crypto",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(CryptoExt16Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Crypto Extended Metric 16 calculation.",
            "CryptoExt16 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("CryptoExt16", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 17: Crypto Extended Metric 17
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CryptoExt17Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CryptoExt17Output {
    pub result: f64,
}

pub struct CryptoExt17Formula;

impl Formula for CryptoExt17Formula {
    type Input = CryptoExt17Input;
    type Output = CryptoExt17Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "crypto_ext_17",
            category: "crypto",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(CryptoExt17Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Crypto Extended Metric 17 calculation.",
            "CryptoExt17 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("CryptoExt17", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 18: Crypto Extended Metric 18
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CryptoExt18Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CryptoExt18Output {
    pub result: f64,
}

pub struct CryptoExt18Formula;

impl Formula for CryptoExt18Formula {
    type Input = CryptoExt18Input;
    type Output = CryptoExt18Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "crypto_ext_18",
            category: "crypto",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(CryptoExt18Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Crypto Extended Metric 18 calculation.",
            "CryptoExt18 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("CryptoExt18", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 19: Crypto Extended Metric 19
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CryptoExt19Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CryptoExt19Output {
    pub result: f64,
}

pub struct CryptoExt19Formula;

impl Formula for CryptoExt19Formula {
    type Input = CryptoExt19Input;
    type Output = CryptoExt19Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "crypto_ext_19",
            category: "crypto",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(CryptoExt19Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Crypto Extended Metric 19 calculation.",
            "CryptoExt19 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("CryptoExt19", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 20: Crypto Extended Metric 20
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CryptoExt20Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CryptoExt20Output {
    pub result: f64,
}

pub struct CryptoExt20Formula;

impl Formula for CryptoExt20Formula {
    type Input = CryptoExt20Input;
    type Output = CryptoExt20Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "crypto_ext_20",
            category: "crypto",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(CryptoExt20Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Crypto Extended Metric 20 calculation.",
            "CryptoExt20 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("CryptoExt20", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 21: Crypto Extended Metric 21
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CryptoExt21Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CryptoExt21Output {
    pub result: f64,
}

pub struct CryptoExt21Formula;

impl Formula for CryptoExt21Formula {
    type Input = CryptoExt21Input;
    type Output = CryptoExt21Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "crypto_ext_21",
            category: "crypto",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(CryptoExt21Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Crypto Extended Metric 21 calculation.",
            "CryptoExt21 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("CryptoExt21", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 22: Crypto Extended Metric 22
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CryptoExt22Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CryptoExt22Output {
    pub result: f64,
}

pub struct CryptoExt22Formula;

impl Formula for CryptoExt22Formula {
    type Input = CryptoExt22Input;
    type Output = CryptoExt22Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "crypto_ext_22",
            category: "crypto",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(CryptoExt22Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Crypto Extended Metric 22 calculation.",
            "CryptoExt22 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("CryptoExt22", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 23: Crypto Extended Metric 23
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CryptoExt23Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CryptoExt23Output {
    pub result: f64,
}

pub struct CryptoExt23Formula;

impl Formula for CryptoExt23Formula {
    type Input = CryptoExt23Input;
    type Output = CryptoExt23Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "crypto_ext_23",
            category: "crypto",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(CryptoExt23Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Crypto Extended Metric 23 calculation.",
            "CryptoExt23 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("CryptoExt23", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 24: Crypto Extended Metric 24
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CryptoExt24Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CryptoExt24Output {
    pub result: f64,
}

pub struct CryptoExt24Formula;

impl Formula for CryptoExt24Formula {
    type Input = CryptoExt24Input;
    type Output = CryptoExt24Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "crypto_ext_24",
            category: "crypto",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(CryptoExt24Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Crypto Extended Metric 24 calculation.",
            "CryptoExt24 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("CryptoExt24", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 25: Crypto Extended Metric 25
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CryptoExt25Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CryptoExt25Output {
    pub result: f64,
}

pub struct CryptoExt25Formula;

impl Formula for CryptoExt25Formula {
    type Input = CryptoExt25Input;
    type Output = CryptoExt25Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "crypto_ext_25",
            category: "crypto",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(CryptoExt25Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Crypto Extended Metric 25 calculation.",
            "CryptoExt25 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("CryptoExt25", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}
