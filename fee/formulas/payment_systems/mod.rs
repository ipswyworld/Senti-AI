//! # Payment Systems Formula Suite
//! 
//! Contains 15 mathematical models for payment processing, interchange pricing,
//! routing optimization, settlement reserves, and terminal leasing costs.

use serde::{Serialize, Deserialize};
use senti_fee_engine::{Formula, FormulaMetadata, ValidationError, ComputeError, Explanation, Jurisdiction};

// ────────────────────────────────────────────────────────
// 1. Interchange Fee
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InterchangeInput {
    pub transaction_amount: f64,
    pub interchange_rate_pct: f64,
    pub interchange_flat: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InterchangeOutput {
    pub interchange_fee: f64,
}

pub struct InterchangeFormula;

impl Formula for InterchangeFormula {
    type Input = InterchangeInput;
    type Output = InterchangeOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "interchange_fee",
            category: "payment_systems",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "percent", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.transaction_amount, "transaction_amount")?;
        senti_fee_validators::require_non_negative(input.interchange_rate_pct, "interchange_rate_pct")?;
        senti_fee_validators::require_non_negative(input.interchange_flat, "interchange_flat")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let fee = input.transaction_amount * (input.interchange_rate_pct / 100.0) + input.interchange_flat;
        Ok(InterchangeOutput { interchange_fee: (fee * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Interchange Fee calculates the fee paid to card issuing bank for processing a transaction.",
            "InterchangeFee = TransactionAmount * InterchangeRatePct + InterchangeFlat",
            "Card network interchange standards"
        )
        .with_step("Interchange Fee", "Amount * Rate + Flat", format!("{} * {}% + {}", input.transaction_amount, input.interchange_rate_pct, input.interchange_flat), format!("{}", output.interchange_fee))
    }
}

// ────────────────────────────────────────────────────────
// 2. Assessment Fee
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AssessmentInput {
    pub transaction_amount: f64,
    pub network_rate_pct: f64,
    pub network_flat: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AssessmentOutput {
    pub assessment_fee: f64,
}

pub struct AssessmentFormula;

impl Formula for AssessmentFormula {
    type Input = AssessmentInput;
    type Output = AssessmentOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "card_network_assessment_fee",
            category: "payment_systems",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "percent", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.transaction_amount, "transaction_amount")?;
        senti_fee_validators::require_non_negative(input.network_rate_pct, "network_rate_pct")?;
        senti_fee_validators::require_non_negative(input.network_flat, "network_flat")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let fee = input.transaction_amount * (input.network_rate_pct / 100.0) + input.network_flat;
        Ok(AssessmentOutput { assessment_fee: (fee * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Assessment Fee is paid directly to card networks (Visa/Mastercard) for network usage.",
            "AssessmentFee = TransactionAmount * NetworkRatePct + NetworkFlat",
            "Card network assessment billing standard"
        )
        .with_step("Assessment Fee", "Amount * Rate + Flat", format!("{} * {}% + {}", input.transaction_amount, input.network_rate_pct, input.network_flat), format!("{}", output.assessment_fee))
    }
}

// ────────────────────────────────────────────────────────
// 3. Interchange Plus Plus (IC+) Pricing
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InterchangePlusInput {
    pub transaction_amount: f64,
    pub interchange_fee: f64,
    pub assessment_fee: f64,
    pub markup_rate_pct: f64,
    pub markup_flat: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InterchangePlusOutput {
    pub total_fee: f64,
    pub processor_margin: f64,
}

pub struct InterchangePlusFormula;

impl Formula for InterchangePlusFormula {
    type Input = InterchangePlusInput;
    type Output = InterchangePlusOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "interchange_plus_pricing",
            category: "payment_systems",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "amount", "percent", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.transaction_amount, "transaction_amount")?;
        senti_fee_validators::require_non_negative(input.interchange_fee, "interchange_fee")?;
        senti_fee_validators::require_non_negative(input.assessment_fee, "assessment_fee")?;
        senti_fee_validators::require_non_negative(input.markup_rate_pct, "markup_rate_pct")?;
        senti_fee_validators::require_non_negative(input.markup_flat, "markup_flat")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let margin = input.transaction_amount * (input.markup_rate_pct / 100.0) + input.markup_flat;
        let total = input.interchange_fee + input.assessment_fee + margin;

        Ok(InterchangePlusOutput {
            total_fee: (total * 100.0).round() / 100.0,
            processor_margin: (margin * 100.0).round() / 100.0,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Interchange Plus pricing passes through interchange and assessment costs directly, adding a transparent processor markup.",
            "TotalFee = InterchangeFee + AssessmentFee + (TransactionAmount * MarkupRatePct + MarkupFlat)",
            "Acquirer pricing transparency standard"
        )
        .with_step("Processor Margin", "Amount * MarkupRate + MarkupFlat", format!("{} * {}% + {}", input.transaction_amount, input.markup_rate_pct, input.markup_flat), format!("{}", output.processor_margin))
        .with_step("Total Processing Fee", "Interchange + Assessment + Margin", format!("{} + {} + {}", input.interchange_fee, input.assessment_fee, output.processor_margin), format!("{}", output.total_fee))
    }
}

// ────────────────────────────────────────────────────────
// 4. Merchant Discount Rate (MDR)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MdrInput {
    pub transaction_amount: f64,
    pub mdr_rate_pct: f64,
    pub mdr_flat: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MdrOutput {
    pub mdr_fee: f64,
    pub net_payout: f64,
}

pub struct MdrFormula;

impl Formula for MdrFormula {
    type Input = MdrInput;
    type Output = MdrOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "merchant_discount_rate",
            category: "payment_systems",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "percent", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.transaction_amount, "transaction_amount")?;
        senti_fee_validators::require_non_negative(input.mdr_rate_pct, "mdr_rate_pct")?;
        senti_fee_validators::require_non_negative(input.mdr_flat, "mdr_flat")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let fee = input.transaction_amount * (input.mdr_rate_pct / 100.0) + input.mdr_flat;
        let net = input.transaction_amount - fee;

        Ok(MdrOutput {
            mdr_fee: (fee * 100.0).round() / 100.0,
            net_payout: (net * 100.0).round() / 100.0,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Merchant Discount Rate (MDR) represents flat pricing fee charged to merchant for processing.",
            "MdrFee = TransactionAmount * MdrRatePct + MdrFlat; NetPayout = TransactionAmount - MdrFee",
            "Acquirer flat pricing standard"
        )
        .with_step("MDR Processing Fee", "Amount * Rate + Flat", format!("{} * {}% + {}", input.transaction_amount, input.mdr_rate_pct, input.mdr_flat), format!("{}", output.mdr_fee))
        .with_step("Merchant Payout", "Amount - Fee", format!("{} - {}", input.transaction_amount, output.mdr_fee), format!("{}", output.net_payout))
    }
}

// ────────────────────────────────────────────────────────
// 5. Routing Optimization Score
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RoutingScoreInput {
    pub cost_bps: f64,
    pub auth_success_pct: f64,
    pub latency_ms: f64,
    pub cost_weight: f64,
    pub success_weight: f64,
    pub latency_weight: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RoutingScoreOutput {
    pub final_routing_score: f64, // 0 to 100 (higher is better)
}

pub struct RoutingScoreFormula;

impl Formula for RoutingScoreFormula {
    type Input = RoutingScoreInput;
    type Output = RoutingScoreOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "payment_routing_score",
            category: "payment_systems",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["bps", "percent", "number", "number", "number", "number"],
            output_unit: "number",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        let sum = input.cost_weight + input.success_weight + input.latency_weight;
        if (sum - 1.0).abs() > 0.01 {
            return Err(ValidationError::new("weights must sum to 1.0"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // Normalize cost: 0 bps -> 100, 300 bps or more -> 0
        let cost_score = (100.0 - (input.cost_bps / 3.0)).max(0.0);
        // Success rate is already 0 to 100
        let success_score = input.auth_success_pct;
        // Normalize latency: 100ms -> 100, 2000ms or more -> 0
        let latency_score = (100.0 - ((input.latency_ms - 100.0) / 19.0)).clamp(0.0, 100.0);

        let final_score = cost_score * input.cost_weight
            + success_score * input.success_weight
            + latency_score * input.latency_weight;

        Ok(RoutingScoreOutput { final_routing_score: (final_score * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Routing Optimization Score ranks processing routes by cost efficiency, success rate, and network response latency.",
            "Score = CostScore * W_cost + SuccessScore * W_success + LatencyScore * W_latency",
            "Gateway routing optimization algorithm"
        )
        .with_step("Routing Score", "Weighted performance metrics", format!("({} * {}) + ({} * {}) + (NormalizedLatency * {})", (100.0 - (input.cost_bps / 3.0)).max(0.0), input.cost_weight, input.auth_success_pct, input.success_weight, input.latency_weight), format!("{}", output.final_routing_score))
    }
}

// ────────────────────────────────────────────────────────
// 6. Authorization Success Rate
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AuthSuccessInput {
    pub approved_transactions: u32,
    pub total_attempted_transactions: u32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AuthSuccessOutput {
    pub success_rate_pct: f64,
}

pub struct AuthSuccessFormula;

impl Formula for AuthSuccessFormula {
    type Input = AuthSuccessInput;
    type Output = AuthSuccessOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "auth_success_rate",
            category: "payment_systems",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["number", "number"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        if input.total_attempted_transactions == 0 {
            return Err(ValidationError::new("total_attempted_transactions must be greater than zero"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let rate = (input.approved_transactions as f64 / input.total_attempted_transactions as f64) * 100.0;
        Ok(AuthSuccessOutput { success_rate_pct: (rate * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Authorization Success Rate monitors the reliability and approval ratios of transactions on a gateway.",
            "SuccessRate = (Approved / Attempted) * 100",
            "Payment processor KPI standards"
        )
        .with_step("Auth Success %", "Approved / Attempted", format!("{} / {}", input.approved_transactions, input.total_attempted_transactions), format!("{}%", output.success_rate_pct))
    }
}

// ────────────────────────────────────────────────────────
// 7. Transaction Latency Average
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LatencyAverageInput {
    pub total_latency_ms: f64,
    pub total_transactions: u32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LatencyAverageOutput {
    pub average_latency_ms: f64,
}

pub struct LatencyAverageFormula;

impl Formula for LatencyAverageFormula {
    type Input = LatencyAverageInput;
    type Output = LatencyAverageOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "average_transaction_latency",
            category: "payment_systems",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["number", "number"],
            output_unit: "number",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        if input.total_transactions == 0 {
            return Err(ValidationError::new("total_transactions must be greater than zero"));
        }
        senti_fee_validators::require_non_negative(input.total_latency_ms, "total_latency_ms")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let avg = input.total_latency_ms / input.total_transactions as f64;
        Ok(LatencyAverageOutput { average_latency_ms: (avg * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Transaction Latency Average tracks response delay metrics from gateway/network.",
            "AverageLatency = TotalLatencyMs / TotalTransactions",
            "Payment response performance KPI"
        )
        .with_step("Average Latency (ms)", "Total / Count", format!("{} / {}", input.total_latency_ms, input.total_transactions), format!("{} ms", output.average_latency_ms))
    }
}

// ────────────────────────────────────────────────────────
// 8. Declined Transaction Loss
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DeclinedLossInput {
    pub declined_transactions_count: u32,
    pub false_decline_rate_pct: f64, // estimated % of declines that are false declines
    pub average_order_value: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DeclinedLossOutput {
    pub estimated_lost_sales: f64,
}

pub struct DeclinedLossFormula;

impl Formula for DeclinedLossFormula {
    type Input = DeclinedLossInput;
    type Output = DeclinedLossOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "declined_transaction_loss",
            category: "payment_systems",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["number", "percent", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.false_decline_rate_pct, "false_decline_rate_pct")?;
        senti_fee_validators::require_non_negative(input.average_order_value, "average_order_value")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let loss = (input.declined_transactions_count as f64)
            * (input.false_decline_rate_pct / 100.0)
            * input.average_order_value;

        Ok(DeclinedLossOutput { estimated_lost_sales: (loss * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Declined Transaction Loss estimates revenue leakage due to false transaction declines.",
            "LostSales = DeclinedCount * FalseDeclineRate * AverageOrderValue",
            "E-commerce fraud prevention standards"
        )
        .with_step("Lost Revenue", "DeclinedCount * FalseDeclineRate * AOV", format!("{} * {}% * {}", input.declined_transactions_count, input.false_decline_rate_pct, input.average_order_value), format!("{}", output.estimated_lost_sales))
    }
}

// ────────────────────────────────────────────────────────
// 9. Settlement Delay Date Calculator
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SettlementDelayInput {
    pub transaction_epoch_days: u32, // day index from baseline
    pub delay_days_n: u32,           // e.g., T+2
    pub include_weekends: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SettlementDelayOutput {
    pub payout_epoch_days: u32,
}

pub struct SettlementDelayFormula;

impl Formula for SettlementDelayFormula {
    type Input = SettlementDelayInput;
    type Output = SettlementDelayOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "settlement_delay_payout",
            category: "payment_systems",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["days", "days", "boolean"],
            output_unit: "days",
            requires: &[],
        }
    }

    fn validate(&self, _input: &Self::Input) -> Result<(), ValidationError> {
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let mut days = input.transaction_epoch_days;
        let mut added = 0;

        while added < input.delay_days_n {
            days += 1;
            if !input.include_weekends {
                let day_of_week = (days + 4) % 7; // assuming epoch day 0 is a Thursday/Jan 1, 1970
                if day_of_week == 0 || day_of_week == 6 {
                    continue; // skip Saturday/Sunday
                }
            }
            added += 1;
        }

        // if payout day lands on weekend and weekends are excluded, nudge to next business day (Monday)
        if !input.include_weekends {
            let mut day_of_week = (days + 4) % 7;
            while day_of_week == 0 || day_of_week == 6 {
                days += 1;
                day_of_week = (days + 4) % 7;
            }
        }

        Ok(SettlementDelayOutput { payout_epoch_days: days })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Settlement Delay payout date calculates the settlement epoch day index incorporating business days and weekends.",
            "PayoutDate = TransactionDate + BusinessDaysOffset",
            "Acquirer settlement standard"
        )
        .with_step("Payout Day Index", "Epoch business day calculation", format!("Transaction {} + T+{} (exclude weekends: {})", input.transaction_epoch_days, input.delay_days_n, !input.include_weekends), format!("Day {}", output.payout_epoch_days))
    }
}

// ────────────────────────────────────────────────────────
// 10. Chargeback Rate
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ChargebackRateInput {
    pub chargeback_count: u32,
    pub total_transactions_count: u32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ChargebackRateOutput {
    pub chargeback_rate_pct: f64,
}

pub struct ChargebackRateFormula;

impl Formula for ChargebackRateFormula {
    type Input = ChargebackRateInput;
    type Output = ChargebackRateOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "chargeback_rate",
            category: "payment_systems",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["number", "number"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        if input.total_transactions_count == 0 {
            return Err(ValidationError::new("total_transactions_count must be greater than zero"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let rate = (input.chargeback_count as f64 / input.total_transactions_count as f64) * 100.0;
        Ok(ChargebackRateOutput { chargeback_rate_pct: (rate * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Chargeback Rate measures merchant transaction health; high rates lead to card brand monitoring programs.",
            "ChargebackRate = (ChargebackCount / TotalTransactions) * 100",
            "Visa/Mastercard chargeback monitoring thresholds"
        )
        .with_step("Chargeback Rate %", "Chargebacks / Transactions", format!("{} / {}", input.chargeback_count, input.total_transactions_count), format!("{}%", output.chargeback_rate_pct))
    }
}

// ────────────────────────────────────────────────────────
// 11. Chargeback Reserve Requirement
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ChargebackReserveInput {
    pub rolling_sales_amount: f64,
    pub historical_chargeback_rate_pct: f64,
    pub risk_multiplier: f64, // e.g., 2.0 to cover volatility
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ChargebackReserveOutput {
    pub reserve_amount: f64,
}

pub struct ChargebackReserveFormula;

impl Formula for ChargebackReserveFormula {
    type Input = ChargebackReserveInput;
    type Output = ChargebackReserveOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "chargeback_reserve_requirement",
            category: "payment_systems",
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
        senti_fee_validators::require_non_negative(input.rolling_sales_amount, "rolling_sales_amount")?;
        senti_fee_validators::require_non_negative(input.historical_chargeback_rate_pct, "historical_chargeback_rate_pct")?;
        senti_fee_validators::require_greater_than_zero(input.risk_multiplier, "risk_multiplier")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let rate = input.historical_chargeback_rate_pct / 100.0;
        let reserve = input.rolling_sales_amount * rate * input.risk_multiplier;
        Ok(ChargebackReserveOutput { reserve_amount: (reserve * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Chargeback Reserve Requirement calculates card processor reserves held to cover merchant risk exposure.",
            "ReserveAmount = RollingSales * ChargebackRate * RiskMultiplier",
            "Acquirer merchant risk reserve standards"
        )
        .with_step("Reserve Held", "Sales * Rate * Multiplier", format!("{} * {}% * {}", input.rolling_sales_amount, input.historical_chargeback_rate_pct, input.risk_multiplier), format!("{}", output.reserve_amount))
    }
}

// ────────────────────────────────────────────────────────
// 12. Payout Net Settlement
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NetSettlementInput {
    pub gross_sales: f64,
    pub refunds: f64,
    pub chargebacks: f64,
    pub processing_fees: f64,
    pub reserve_withheld: f64,
    pub reserve_released: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NetSettlementOutput {
    pub net_settlement_amount: f64,
}

pub struct NetSettlementFormula;

impl Formula for NetSettlementFormula {
    type Input = NetSettlementInput;
    type Output = NetSettlementOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "payout_net_settlement",
            category: "payment_systems",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "amount", "amount", "amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.gross_sales, "gross_sales")?;
        senti_fee_validators::require_non_negative(input.refunds, "refunds")?;
        senti_fee_validators::require_non_negative(input.chargebacks, "chargebacks")?;
        senti_fee_validators::require_non_negative(input.processing_fees, "processing_fees")?;
        senti_fee_validators::require_non_negative(input.reserve_withheld, "reserve_withheld")?;
        senti_fee_validators::require_non_negative(input.reserve_released, "reserve_released")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let net = input.gross_sales
            - input.refunds
            - input.chargebacks
            - input.processing_fees
            - input.reserve_withheld
            + input.reserve_released;

        Ok(NetSettlementOutput { net_settlement_amount: (net * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Payout Net Settlement calculates merchant cash payout after adjusting for operational fees, refunds, and reserves.",
            "NetSettlement = GrossSales - Refunds - Chargebacks - Fees - ReserveWithheld + ReserveReleased",
            "Acquirer settlement standard"
        )
        .with_step("Net Settlement Payout", "Sales - Debits - Reserves", format!("{} - {} - {} - {} - {} + {}", input.gross_sales, input.refunds, input.chargebacks, input.processing_fees, input.reserve_withheld, input.reserve_released), format!("{}", output.net_settlement_amount))
    }
}

// ────────────────────────────────────────────────────────
// 13. POS Terminal Amortization Cost
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TerminalAmortizationInput {
    pub purchase_cost: f64,
    pub lifetime_months: u32,
    pub monthly_maintenance_fee: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TerminalAmortizationOutput {
    pub monthly_amortized_cost: f64,
}

pub struct TerminalAmortizationFormula;

impl Formula for TerminalAmortizationFormula {
    type Input = TerminalAmortizationInput;
    type Output = TerminalAmortizationOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "pos_terminal_amortization",
            category: "payment_systems",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "number", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.purchase_cost, "purchase_cost")?;
        if input.lifetime_months == 0 {
            return Err(ValidationError::new("lifetime_months must be greater than zero"));
        }
        senti_fee_validators::require_non_negative(input.monthly_maintenance_fee, "monthly_maintenance_fee")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let monthly = (input.purchase_cost / input.lifetime_months as f64) + input.monthly_maintenance_fee;
        Ok(TerminalAmortizationOutput { monthly_amortized_cost: (monthly * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "POS Terminal Amortization calculates the monthly operating cost of a terminal over its useful lifetime.",
            "MonthlyCost = (PurchaseCost / LifetimeMonths) + MaintenanceFee",
            "POS terminal management standard"
        )
        .with_step("Monthly Cost", "(Purchase / Lifetime) + Maintenance", format!("({} / {}) + {}", input.purchase_cost, input.lifetime_months, input.monthly_maintenance_fee), format!("{}", output.monthly_amortized_cost))
    }
}

// ────────────────────────────────────────────────────────
// 14. POS Route Markup Fee
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PosRouteMarkupInput {
    pub transaction_amount: f64,
    pub base_routing_cost: f64,
    pub markup_pct: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PosRouteMarkupOutput {
    pub total_routing_cost: f64,
}

pub struct PosRouteMarkupFormula;

impl Formula for PosRouteMarkupFormula {
    type Input = PosRouteMarkupInput;
    type Output = PosRouteMarkupOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "pos_route_markup_fee",
            category: "payment_systems",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "percent"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.transaction_amount, "transaction_amount")?;
        senti_fee_validators::require_non_negative(input.base_routing_cost, "base_routing_cost")?;
        senti_fee_validators::require_non_negative(input.markup_pct, "markup_pct")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let markup = input.transaction_amount * (input.markup_pct / 100.0);
        let total = input.base_routing_cost + markup;
        Ok(PosRouteMarkupOutput { total_routing_cost: (total * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "POS Route Markup Fee calculates total cost of routing terminal transactions through premium pathways.",
            "TotalRoutingCost = BaseRoutingCost + TransactionAmount * MarkupPct",
            "POS network routing standards"
        )
        .with_step("Total Routing Cost", "Base + (Amount * MarkupRate)", format!("{} + ({} * {}%)", input.base_routing_cost, input.transaction_amount, input.markup_pct), format!("{}", output.total_routing_cost))
    }
}

// ────────────────────────────────────────────────────────
// 15. Merchant Cash Advance Payback Rate
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct McaPaybackInput {
    pub transaction_amount: f64,
    pub withhold_rate_pct: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct McaPaybackOutput {
    pub mca_payment_withheld: f64,
    pub merchant_retained_payout: f64,
}

pub struct McaPaybackFormula;

impl Formula for McaPaybackFormula {
    type Input = McaPaybackInput;
    type Output = McaPaybackOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "mca_payback_withholding",
            category: "payment_systems",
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
        senti_fee_validators::require_greater_than_zero(input.transaction_amount, "transaction_amount")?;
        if input.withhold_rate_pct <= 0.0 || input.withhold_rate_pct > 100.0 {
            return Err(ValidationError::new("withhold_rate_pct must be between 0.0 and 100.0"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let withheld = input.transaction_amount * (input.withhold_rate_pct / 100.0);
        let retained = input.transaction_amount - withheld;

        Ok(McaPaybackOutput {
            mca_payment_withheld: (withheld * 100.0).round() / 100.0,
            merchant_retained_payout: (retained * 100.0).round() / 100.0,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Merchant Cash Advance (MCA) Payback Rate calculates amount split from processing transaction to repay advance.",
            "WithheldAmount = TransactionAmount * WithholdRatePct; RetainedAmount = TransactionAmount - Withheld",
            "Alternative financing payback standard"
        )
        .with_step("Payment Split Withheld", "Amount * SplitRate", format!("{} * {}%", input.transaction_amount, input.withhold_rate_pct), format!("{}", output.mca_payment_withheld))
        .with_step("Retained Merchant Payout", "Amount - Withheld", format!("{} - {}", input.transaction_amount, output.mca_payment_withheld), format!("{}", output.merchant_retained_payout))
    }
}





fn round_2(val: f64) -> f64 {
    (val * 100.0).round() / 100.0
}
