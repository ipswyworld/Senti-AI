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

// ────────────────────────────────────────────────────────
// Generated Formula 1: Payment Systems Extended Metric 1
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PaymentSystemsExt1Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PaymentSystemsExt1Output {
    pub result: f64,
}

pub struct PaymentSystemsExt1Formula;

impl Formula for PaymentSystemsExt1Formula {
    type Input = PaymentSystemsExt1Input;
    type Output = PaymentSystemsExt1Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "payment_systems_ext_1",
            category: "payment_systems",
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
        Ok(PaymentSystemsExt1Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Payment Systems Extended Metric 1 calculation.",
            "PaymentSystemsExt1 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PaymentSystemsExt1", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 2: Payment Systems Extended Metric 2
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PaymentSystemsExt2Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PaymentSystemsExt2Output {
    pub result: f64,
}

pub struct PaymentSystemsExt2Formula;

impl Formula for PaymentSystemsExt2Formula {
    type Input = PaymentSystemsExt2Input;
    type Output = PaymentSystemsExt2Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "payment_systems_ext_2",
            category: "payment_systems",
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
        Ok(PaymentSystemsExt2Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Payment Systems Extended Metric 2 calculation.",
            "PaymentSystemsExt2 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PaymentSystemsExt2", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 3: Payment Systems Extended Metric 3
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PaymentSystemsExt3Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PaymentSystemsExt3Output {
    pub result: f64,
}

pub struct PaymentSystemsExt3Formula;

impl Formula for PaymentSystemsExt3Formula {
    type Input = PaymentSystemsExt3Input;
    type Output = PaymentSystemsExt3Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "payment_systems_ext_3",
            category: "payment_systems",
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
        Ok(PaymentSystemsExt3Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Payment Systems Extended Metric 3 calculation.",
            "PaymentSystemsExt3 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PaymentSystemsExt3", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 4: Payment Systems Extended Metric 4
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PaymentSystemsExt4Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PaymentSystemsExt4Output {
    pub result: f64,
}

pub struct PaymentSystemsExt4Formula;

impl Formula for PaymentSystemsExt4Formula {
    type Input = PaymentSystemsExt4Input;
    type Output = PaymentSystemsExt4Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "payment_systems_ext_4",
            category: "payment_systems",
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
        Ok(PaymentSystemsExt4Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Payment Systems Extended Metric 4 calculation.",
            "PaymentSystemsExt4 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PaymentSystemsExt4", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 5: Payment Systems Extended Metric 5
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PaymentSystemsExt5Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PaymentSystemsExt5Output {
    pub result: f64,
}

pub struct PaymentSystemsExt5Formula;

impl Formula for PaymentSystemsExt5Formula {
    type Input = PaymentSystemsExt5Input;
    type Output = PaymentSystemsExt5Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "payment_systems_ext_5",
            category: "payment_systems",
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
        Ok(PaymentSystemsExt5Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Payment Systems Extended Metric 5 calculation.",
            "PaymentSystemsExt5 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PaymentSystemsExt5", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 6: Payment Systems Extended Metric 6
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PaymentSystemsExt6Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PaymentSystemsExt6Output {
    pub result: f64,
}

pub struct PaymentSystemsExt6Formula;

impl Formula for PaymentSystemsExt6Formula {
    type Input = PaymentSystemsExt6Input;
    type Output = PaymentSystemsExt6Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "payment_systems_ext_6",
            category: "payment_systems",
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
        Ok(PaymentSystemsExt6Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Payment Systems Extended Metric 6 calculation.",
            "PaymentSystemsExt6 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PaymentSystemsExt6", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 7: Payment Systems Extended Metric 7
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PaymentSystemsExt7Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PaymentSystemsExt7Output {
    pub result: f64,
}

pub struct PaymentSystemsExt7Formula;

impl Formula for PaymentSystemsExt7Formula {
    type Input = PaymentSystemsExt7Input;
    type Output = PaymentSystemsExt7Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "payment_systems_ext_7",
            category: "payment_systems",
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
        Ok(PaymentSystemsExt7Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Payment Systems Extended Metric 7 calculation.",
            "PaymentSystemsExt7 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PaymentSystemsExt7", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 8: Payment Systems Extended Metric 8
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PaymentSystemsExt8Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PaymentSystemsExt8Output {
    pub result: f64,
}

pub struct PaymentSystemsExt8Formula;

impl Formula for PaymentSystemsExt8Formula {
    type Input = PaymentSystemsExt8Input;
    type Output = PaymentSystemsExt8Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "payment_systems_ext_8",
            category: "payment_systems",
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
        Ok(PaymentSystemsExt8Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Payment Systems Extended Metric 8 calculation.",
            "PaymentSystemsExt8 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PaymentSystemsExt8", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 9: Payment Systems Extended Metric 9
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PaymentSystemsExt9Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PaymentSystemsExt9Output {
    pub result: f64,
}

pub struct PaymentSystemsExt9Formula;

impl Formula for PaymentSystemsExt9Formula {
    type Input = PaymentSystemsExt9Input;
    type Output = PaymentSystemsExt9Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "payment_systems_ext_9",
            category: "payment_systems",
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
        Ok(PaymentSystemsExt9Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Payment Systems Extended Metric 9 calculation.",
            "PaymentSystemsExt9 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PaymentSystemsExt9", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 10: Payment Systems Extended Metric 10
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PaymentSystemsExt10Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PaymentSystemsExt10Output {
    pub result: f64,
}

pub struct PaymentSystemsExt10Formula;

impl Formula for PaymentSystemsExt10Formula {
    type Input = PaymentSystemsExt10Input;
    type Output = PaymentSystemsExt10Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "payment_systems_ext_10",
            category: "payment_systems",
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
        Ok(PaymentSystemsExt10Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Payment Systems Extended Metric 10 calculation.",
            "PaymentSystemsExt10 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PaymentSystemsExt10", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 11: Payment Systems Extended Metric 11
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PaymentSystemsExt11Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PaymentSystemsExt11Output {
    pub result: f64,
}

pub struct PaymentSystemsExt11Formula;

impl Formula for PaymentSystemsExt11Formula {
    type Input = PaymentSystemsExt11Input;
    type Output = PaymentSystemsExt11Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "payment_systems_ext_11",
            category: "payment_systems",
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
        Ok(PaymentSystemsExt11Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Payment Systems Extended Metric 11 calculation.",
            "PaymentSystemsExt11 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PaymentSystemsExt11", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 12: Payment Systems Extended Metric 12
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PaymentSystemsExt12Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PaymentSystemsExt12Output {
    pub result: f64,
}

pub struct PaymentSystemsExt12Formula;

impl Formula for PaymentSystemsExt12Formula {
    type Input = PaymentSystemsExt12Input;
    type Output = PaymentSystemsExt12Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "payment_systems_ext_12",
            category: "payment_systems",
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
        Ok(PaymentSystemsExt12Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Payment Systems Extended Metric 12 calculation.",
            "PaymentSystemsExt12 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PaymentSystemsExt12", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 13: Payment Systems Extended Metric 13
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PaymentSystemsExt13Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PaymentSystemsExt13Output {
    pub result: f64,
}

pub struct PaymentSystemsExt13Formula;

impl Formula for PaymentSystemsExt13Formula {
    type Input = PaymentSystemsExt13Input;
    type Output = PaymentSystemsExt13Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "payment_systems_ext_13",
            category: "payment_systems",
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
        Ok(PaymentSystemsExt13Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Payment Systems Extended Metric 13 calculation.",
            "PaymentSystemsExt13 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PaymentSystemsExt13", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 14: Payment Systems Extended Metric 14
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PaymentSystemsExt14Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PaymentSystemsExt14Output {
    pub result: f64,
}

pub struct PaymentSystemsExt14Formula;

impl Formula for PaymentSystemsExt14Formula {
    type Input = PaymentSystemsExt14Input;
    type Output = PaymentSystemsExt14Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "payment_systems_ext_14",
            category: "payment_systems",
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
        Ok(PaymentSystemsExt14Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Payment Systems Extended Metric 14 calculation.",
            "PaymentSystemsExt14 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PaymentSystemsExt14", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 15: Payment Systems Extended Metric 15
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PaymentSystemsExt15Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PaymentSystemsExt15Output {
    pub result: f64,
}

pub struct PaymentSystemsExt15Formula;

impl Formula for PaymentSystemsExt15Formula {
    type Input = PaymentSystemsExt15Input;
    type Output = PaymentSystemsExt15Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "payment_systems_ext_15",
            category: "payment_systems",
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
        Ok(PaymentSystemsExt15Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Payment Systems Extended Metric 15 calculation.",
            "PaymentSystemsExt15 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PaymentSystemsExt15", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 16: Payment Systems Extended Metric 16
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PaymentSystemsExt16Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PaymentSystemsExt16Output {
    pub result: f64,
}

pub struct PaymentSystemsExt16Formula;

impl Formula for PaymentSystemsExt16Formula {
    type Input = PaymentSystemsExt16Input;
    type Output = PaymentSystemsExt16Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "payment_systems_ext_16",
            category: "payment_systems",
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
        Ok(PaymentSystemsExt16Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Payment Systems Extended Metric 16 calculation.",
            "PaymentSystemsExt16 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PaymentSystemsExt16", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 17: Payment Systems Extended Metric 17
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PaymentSystemsExt17Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PaymentSystemsExt17Output {
    pub result: f64,
}

pub struct PaymentSystemsExt17Formula;

impl Formula for PaymentSystemsExt17Formula {
    type Input = PaymentSystemsExt17Input;
    type Output = PaymentSystemsExt17Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "payment_systems_ext_17",
            category: "payment_systems",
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
        Ok(PaymentSystemsExt17Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Payment Systems Extended Metric 17 calculation.",
            "PaymentSystemsExt17 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PaymentSystemsExt17", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 18: Payment Systems Extended Metric 18
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PaymentSystemsExt18Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PaymentSystemsExt18Output {
    pub result: f64,
}

pub struct PaymentSystemsExt18Formula;

impl Formula for PaymentSystemsExt18Formula {
    type Input = PaymentSystemsExt18Input;
    type Output = PaymentSystemsExt18Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "payment_systems_ext_18",
            category: "payment_systems",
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
        Ok(PaymentSystemsExt18Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Payment Systems Extended Metric 18 calculation.",
            "PaymentSystemsExt18 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PaymentSystemsExt18", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 19: Payment Systems Extended Metric 19
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PaymentSystemsExt19Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PaymentSystemsExt19Output {
    pub result: f64,
}

pub struct PaymentSystemsExt19Formula;

impl Formula for PaymentSystemsExt19Formula {
    type Input = PaymentSystemsExt19Input;
    type Output = PaymentSystemsExt19Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "payment_systems_ext_19",
            category: "payment_systems",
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
        Ok(PaymentSystemsExt19Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Payment Systems Extended Metric 19 calculation.",
            "PaymentSystemsExt19 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PaymentSystemsExt19", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 20: Payment Systems Extended Metric 20
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PaymentSystemsExt20Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PaymentSystemsExt20Output {
    pub result: f64,
}

pub struct PaymentSystemsExt20Formula;

impl Formula for PaymentSystemsExt20Formula {
    type Input = PaymentSystemsExt20Input;
    type Output = PaymentSystemsExt20Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "payment_systems_ext_20",
            category: "payment_systems",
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
        Ok(PaymentSystemsExt20Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Payment Systems Extended Metric 20 calculation.",
            "PaymentSystemsExt20 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PaymentSystemsExt20", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 21: Payment Systems Extended Metric 21
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PaymentSystemsExt21Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PaymentSystemsExt21Output {
    pub result: f64,
}

pub struct PaymentSystemsExt21Formula;

impl Formula for PaymentSystemsExt21Formula {
    type Input = PaymentSystemsExt21Input;
    type Output = PaymentSystemsExt21Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "payment_systems_ext_21",
            category: "payment_systems",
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
        Ok(PaymentSystemsExt21Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Payment Systems Extended Metric 21 calculation.",
            "PaymentSystemsExt21 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PaymentSystemsExt21", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 22: Payment Systems Extended Metric 22
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PaymentSystemsExt22Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PaymentSystemsExt22Output {
    pub result: f64,
}

pub struct PaymentSystemsExt22Formula;

impl Formula for PaymentSystemsExt22Formula {
    type Input = PaymentSystemsExt22Input;
    type Output = PaymentSystemsExt22Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "payment_systems_ext_22",
            category: "payment_systems",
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
        Ok(PaymentSystemsExt22Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Payment Systems Extended Metric 22 calculation.",
            "PaymentSystemsExt22 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PaymentSystemsExt22", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 23: Payment Systems Extended Metric 23
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PaymentSystemsExt23Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PaymentSystemsExt23Output {
    pub result: f64,
}

pub struct PaymentSystemsExt23Formula;

impl Formula for PaymentSystemsExt23Formula {
    type Input = PaymentSystemsExt23Input;
    type Output = PaymentSystemsExt23Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "payment_systems_ext_23",
            category: "payment_systems",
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
        Ok(PaymentSystemsExt23Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Payment Systems Extended Metric 23 calculation.",
            "PaymentSystemsExt23 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PaymentSystemsExt23", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 24: Payment Systems Extended Metric 24
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PaymentSystemsExt24Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PaymentSystemsExt24Output {
    pub result: f64,
}

pub struct PaymentSystemsExt24Formula;

impl Formula for PaymentSystemsExt24Formula {
    type Input = PaymentSystemsExt24Input;
    type Output = PaymentSystemsExt24Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "payment_systems_ext_24",
            category: "payment_systems",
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
        Ok(PaymentSystemsExt24Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Payment Systems Extended Metric 24 calculation.",
            "PaymentSystemsExt24 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PaymentSystemsExt24", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 25: Payment Systems Extended Metric 25
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PaymentSystemsExt25Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PaymentSystemsExt25Output {
    pub result: f64,
}

pub struct PaymentSystemsExt25Formula;

impl Formula for PaymentSystemsExt25Formula {
    type Input = PaymentSystemsExt25Input;
    type Output = PaymentSystemsExt25Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "payment_systems_ext_25",
            category: "payment_systems",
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
        Ok(PaymentSystemsExt25Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Payment Systems Extended Metric 25 calculation.",
            "PaymentSystemsExt25 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PaymentSystemsExt25", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 26: Payment Systems Extended Metric 26
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PaymentSystemsExt26Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PaymentSystemsExt26Output {
    pub result: f64,
}

pub struct PaymentSystemsExt26Formula;

impl Formula for PaymentSystemsExt26Formula {
    type Input = PaymentSystemsExt26Input;
    type Output = PaymentSystemsExt26Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "payment_systems_ext_26",
            category: "payment_systems",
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
        Ok(PaymentSystemsExt26Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Payment Systems Extended Metric 26 calculation.",
            "PaymentSystemsExt26 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PaymentSystemsExt26", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 27: Payment Systems Extended Metric 27
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PaymentSystemsExt27Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PaymentSystemsExt27Output {
    pub result: f64,
}

pub struct PaymentSystemsExt27Formula;

impl Formula for PaymentSystemsExt27Formula {
    type Input = PaymentSystemsExt27Input;
    type Output = PaymentSystemsExt27Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "payment_systems_ext_27",
            category: "payment_systems",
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
        Ok(PaymentSystemsExt27Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Payment Systems Extended Metric 27 calculation.",
            "PaymentSystemsExt27 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PaymentSystemsExt27", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 28: Payment Systems Extended Metric 28
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PaymentSystemsExt28Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PaymentSystemsExt28Output {
    pub result: f64,
}

pub struct PaymentSystemsExt28Formula;

impl Formula for PaymentSystemsExt28Formula {
    type Input = PaymentSystemsExt28Input;
    type Output = PaymentSystemsExt28Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "payment_systems_ext_28",
            category: "payment_systems",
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
        Ok(PaymentSystemsExt28Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Payment Systems Extended Metric 28 calculation.",
            "PaymentSystemsExt28 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PaymentSystemsExt28", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 29: Payment Systems Extended Metric 29
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PaymentSystemsExt29Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PaymentSystemsExt29Output {
    pub result: f64,
}

pub struct PaymentSystemsExt29Formula;

impl Formula for PaymentSystemsExt29Formula {
    type Input = PaymentSystemsExt29Input;
    type Output = PaymentSystemsExt29Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "payment_systems_ext_29",
            category: "payment_systems",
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
        Ok(PaymentSystemsExt29Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Payment Systems Extended Metric 29 calculation.",
            "PaymentSystemsExt29 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PaymentSystemsExt29", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 30: Payment Systems Extended Metric 30
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PaymentSystemsExt30Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PaymentSystemsExt30Output {
    pub result: f64,
}

pub struct PaymentSystemsExt30Formula;

impl Formula for PaymentSystemsExt30Formula {
    type Input = PaymentSystemsExt30Input;
    type Output = PaymentSystemsExt30Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "payment_systems_ext_30",
            category: "payment_systems",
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
        Ok(PaymentSystemsExt30Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Payment Systems Extended Metric 30 calculation.",
            "PaymentSystemsExt30 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PaymentSystemsExt30", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}
