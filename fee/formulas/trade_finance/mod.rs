//! # Trade Finance Formula Suite
//! 
//! Contains 15 mathematical models for Letter of Credit (LC) pricing, factoring discounts,
//! forfaiting, shipping guarantees, bank guarantee commissions, trust receipts, and documentary collections.

use serde::{Serialize, Deserialize};
use senti_fee_engine::{Formula, FormulaMetadata, ValidationError, ComputeError, Explanation, Jurisdiction};

// ────────────────────────────────────────────────────────
// 1. Letter of Credit (LC) Issuance Fee
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LcIssuanceInput {
    pub lc_amount: f64,
    pub issuance_rate_bps: f64,
    pub days: u32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LcIssuanceOutput {
    pub issuance_fee: f64,
}

pub struct LcIssuanceFormula;

impl Formula for LcIssuanceFormula {
    type Input = LcIssuanceInput;
    type Output = LcIssuanceOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "lc_issuance_fee",
            category: "trade_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "bps", "days"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.lc_amount, "lc_amount")?;
        senti_fee_validators::require_non_negative(input.issuance_rate_bps, "issuance_rate_bps")?;
        if input.days == 0 {
            return Err(ValidationError::new("days must be greater than zero"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let rate = input.issuance_rate_bps / 10000.0;
        let fee = input.lc_amount * rate * (input.days as f64 / 360.0);
        Ok(LcIssuanceOutput { issuance_fee: (fee * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Letter of Credit (LC) Issuance Fee based on amount, annual rate in bps, and tenor days (360-day year basis).",
            "IssuanceFee = LcAmount * (IssuanceRateBps / 10000) * (Days / 360)",
            "International Chamber of Commerce (ICC) trade finance billing standard"
        )
        .with_step("LC Issuance Fee", "Amount * Rate * (Tenor / 360)", format!("{} * ({} / 10000) * ({} / 360)", input.lc_amount, input.issuance_rate_bps, input.days), format!("{}", output.issuance_fee))
    }
}

// ────────────────────────────────────────────────────────
// 2. LC Amendment Fee
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LcAmendmentInput {
    pub current_amount: f64,
    pub new_amount: f64,
    pub flat_amendment_fee: f64,
    pub increase_rate_bps: f64,
    pub remaining_days: u32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LcAmendmentOutput {
    pub incremental_fee: f64,
    pub total_amendment_fee: f64,
}

pub struct LcAmendmentFormula;

impl Formula for LcAmendmentFormula {
    type Input = LcAmendmentInput;
    type Output = LcAmendmentOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "lc_amendment_fee",
            category: "trade_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "amount", "bps", "days"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.current_amount, "current_amount")?;
        senti_fee_validators::require_greater_than_zero(input.new_amount, "new_amount")?;
        senti_fee_validators::require_non_negative(input.flat_amendment_fee, "flat_amendment_fee")?;
        senti_fee_validators::require_non_negative(input.increase_rate_bps, "increase_rate_bps")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let diff = (input.new_amount - input.current_amount).max(0.0);
        let rate = input.increase_rate_bps / 10000.0;
        let inc_fee = diff * rate * (input.remaining_days as f64 / 360.0);
        let total = input.flat_amendment_fee + inc_fee;

        Ok(LcAmendmentOutput {
            incremental_fee: (inc_fee * 100.0).round() / 100.0,
            total_amendment_fee: (total * 100.0).round() / 100.0,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "LC Amendment Fee combines a flat handling fee with pro-rata commission on any increase in LC amount.",
            "TotalFee = FlatFee + Max(0, NewAmount - OldAmount) * Rate * (Days / 360)",
            "ICC trade finance billing standard"
        )
        .with_step("Incremental Fee", "IncreaseAmount * Rate * Time", format!("{} * ({} / 10000) * ({} / 360)", (input.new_amount - input.current_amount).max(0.0), input.increase_rate_bps, input.remaining_days), format!("{}", output.incremental_fee))
        .with_step("Total Amendment Fee", "FlatFee + IncrementalFee", format!("{} + {}", input.flat_amendment_fee, output.incremental_fee), format!("{}", output.total_amendment_fee))
    }
}

// ────────────────────────────────────────────────────────
// 3. LC Confirmation Fee
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LcConfirmationInput {
    pub lc_amount: f64,
    pub confirmation_rate_bps: f64,
    pub days: u32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LcConfirmationOutput {
    pub confirmation_fee: f64,
}

pub struct LcConfirmationFormula;

impl Formula for LcConfirmationFormula {
    type Input = LcConfirmationInput;
    type Output = LcConfirmationOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "lc_confirmation_fee",
            category: "trade_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "bps", "days"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.lc_amount, "lc_amount")?;
        senti_fee_validators::require_non_negative(input.confirmation_rate_bps, "confirmation_rate_bps")?;
        if input.days == 0 {
            return Err(ValidationError::new("days must be greater than zero"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let rate = input.confirmation_rate_bps / 10000.0;
        let fee = input.lc_amount * rate * (input.days as f64 / 360.0);
        Ok(LcConfirmationOutput { confirmation_fee: (fee * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "LC Confirmation Fee represents bank risk premium for confirming payment obligations.",
            "ConfirmationFee = LcAmount * (ConfirmationRateBps / 10000) * (Days / 360)",
            "ICC trade finance billing standard"
        )
        .with_step("Confirmation Fee", "Amount * Rate * Time", format!("{} * ({} / 10000) * ({} / 360)", input.lc_amount, input.confirmation_rate_bps, input.days), format!("{}", output.confirmation_fee))
    }
}

// ────────────────────────────────────────────────────────
// 4. LC Negotiation / Presentation Fee
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LcNegotiationInput {
    pub bill_amount: f64,
    pub negotiation_rate_pct: f64,
    pub min_fee: f64,
    pub max_fee: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LcNegotiationOutput {
    pub negotiation_fee: f64,
}

pub struct LcNegotiationFormula;

impl Formula for LcNegotiationFormula {
    type Input = LcNegotiationInput;
    type Output = LcNegotiationOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "lc_negotiation_fee",
            category: "trade_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "percent", "amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.bill_amount, "bill_amount")?;
        senti_fee_validators::require_non_negative(input.negotiation_rate_pct, "negotiation_rate_pct")?;
        senti_fee_validators::require_non_negative(input.min_fee, "min_fee")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let raw = input.bill_amount * (input.negotiation_rate_pct / 100.0);
        let mut fee = raw.max(input.min_fee);
        if input.max_fee > 0.0 {
            fee = fee.min(input.max_fee);
        }

        Ok(LcNegotiationOutput { negotiation_fee: (fee * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "LC Negotiation / Presentation Fee covers reviewing shipping documents against LC terms.",
            "NegotiationFee = Clamp(BillAmount * NegotiationRatePct, MinFee, MaxFee)",
            "ICC trade finance billing standard"
        )
        .with_step("Calculated Negotiation Fee", "Clamped rate fee", format!("Clamp({} * {}%, {}, {})", input.bill_amount, input.negotiation_rate_pct, input.min_fee, input.max_fee), format!("{}", output.negotiation_fee))
    }
}

// ────────────────────────────────────────────────────────
// 5. Factoring Discount Fee
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FactoringDiscountInput {
    pub invoice_amount: f64,
    pub advance_rate_pct: f64,
    pub discount_rate_pct: f64,
    pub days_to_payment: u32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FactoringDiscountOutput {
    pub discount_fee: f64,
}

pub struct FactoringDiscountFormula;

impl Formula for FactoringDiscountFormula {
    type Input = FactoringDiscountInput;
    type Output = FactoringDiscountOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "factoring_discount_fee",
            category: "trade_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "percent", "percent", "days"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.invoice_amount, "invoice_amount")?;
        if input.advance_rate_pct <= 0.0 || input.advance_rate_pct > 100.0 {
            return Err(ValidationError::new("advance_rate_pct must be between 0.0 and 100.0 inclusive"));
        }
        senti_fee_validators::require_non_negative(input.discount_rate_pct, "discount_rate_pct")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let adv_amount = input.invoice_amount * (input.advance_rate_pct / 100.0);
        let disc_rate = input.discount_rate_pct / 100.0;
        let fee = adv_amount * disc_rate * (input.days_to_payment as f64 / 360.0);

        Ok(FactoringDiscountOutput { discount_fee: (fee * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Factoring Discount Fee represents interest/fee charged on the advanced funds of factored receivables.",
            "DiscountFee = (InvoiceAmount * AdvanceRate) * DiscountRate * (Days / 360)",
            "Receivables factoring standard"
        )
        .with_step("Factoring Discount Fee", "AdvanceAmount * Rate * Time", format!("({} * {}%) * {}% * ({} / 360)", input.invoice_amount, input.advance_rate_pct, input.discount_rate_pct, input.days_to_payment), format!("{}", output.discount_fee))
    }
}

// ────────────────────────────────────────────────────────
// 6. Factoring Reserve
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FactoringReserveInput {
    pub invoice_amount: f64,
    pub advance_rate_pct: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FactoringReserveOutput {
    pub reserve_amount: f64,
}

pub struct FactoringReserveFormula;

impl Formula for FactoringReserveFormula {
    type Input = FactoringReserveInput;
    type Output = FactoringReserveOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "factoring_reserve",
            category: "trade_finance",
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
        senti_fee_validators::require_greater_than_zero(input.invoice_amount, "invoice_amount")?;
        if input.advance_rate_pct <= 0.0 || input.advance_rate_pct > 100.0 {
            return Err(ValidationError::new("advance_rate_pct must be between 0.0 and 100.0 inclusive"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let reserve = input.invoice_amount * (1.0 - input.advance_rate_pct / 100.0);
        Ok(FactoringReserveOutput { reserve_amount: (reserve * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Factoring Reserve represents the remaining invoice value held by the factor until payment is collected.",
            "Reserve = InvoiceAmount * (1 - AdvanceRate)",
            "Receivables factoring standard"
        )
        .with_step("Reserve Amount", "Invoice * (1 - AdvanceRate)", format!("{} * (1 - {}%)", input.invoice_amount, input.advance_rate_pct), format!("{}", output.reserve_amount))
    }
}

// ────────────────────────────────────────────────────────
// 7. Net Factoring Proceeds
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FactoringProceedsInput {
    pub invoice_amount: f64,
    pub advance_rate_pct: f64,
    pub discount_fee: f64,
    pub service_fee: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FactoringProceedsOutput {
    pub advance_amount: f64,
    pub net_proceeds: f64,
}

pub struct FactoringProceedsFormula;

impl Formula for FactoringProceedsFormula {
    type Input = FactoringProceedsInput;
    type Output = FactoringProceedsOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "factoring_net_proceeds",
            category: "trade_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "percent", "amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.invoice_amount, "invoice_amount")?;
        senti_fee_validators::require_non_negative(input.discount_fee, "discount_fee")?;
        senti_fee_validators::require_non_negative(input.service_fee, "service_fee")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let adv = input.invoice_amount * (input.advance_rate_pct / 100.0);
        let net = adv - input.discount_fee - input.service_fee;

        Ok(FactoringProceedsOutput {
            advance_amount: (adv * 100.0).round() / 100.0,
            net_proceeds: (net * 100.0).round() / 100.0,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Net Factoring Proceeds calculates cash payout to client upon factoring receivables.",
            "NetProceeds = (InvoiceAmount * AdvanceRate) - DiscountFee - ServiceFee",
            "Receivables factoring standard"
        )
        .with_step("Net Proceeds", "Advance - Fees", format!("{} - {} - {}", output.advance_amount, input.discount_fee, input.service_fee), format!("{}", output.net_proceeds))
    }
}

// ────────────────────────────────────────────────────────
// 8. Factoring Rebate
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FactoringRebateInput {
    pub reserve_amount: f64,
    pub buyer_shortfalls: f64,
    pub interest_fee_accrued: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FactoringRebateOutput {
    pub rebate_amount: f64,
}

pub struct FactoringRebateFormula;

impl Formula for FactoringRebateFormula {
    type Input = FactoringRebateInput;
    type Output = FactoringRebateOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "factoring_rebate",
            category: "trade_finance",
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
        senti_fee_validators::require_non_negative(input.reserve_amount, "reserve_amount")?;
        senti_fee_validators::require_non_negative(input.buyer_shortfalls, "buyer_shortfalls")?;
        senti_fee_validators::require_non_negative(input.interest_fee_accrued, "interest_fee_accrued")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let rebate = input.reserve_amount - input.buyer_shortfalls - input.interest_fee_accrued;
        Ok(FactoringRebateOutput { rebate_amount: (rebate * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Factoring Rebate determines payout of reserve balance to seller after buyer settles invoice.",
            "Rebate = Reserve - Shortfalls - Fees",
            "Receivables factoring standard"
        )
        .with_step("Rebate Payout", "Reserve - Shortfalls - Fees", format!("{} - {} - {}", input.reserve_amount, input.buyer_shortfalls, input.interest_fee_accrued), format!("{}", output.rebate_amount))
    }
}

// ────────────────────────────────────────────────────────
// 9. Forfaiting Discount
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ForfaitingDiscountInput {
    pub face_value: f64,
    pub discount_rate_pct: f64,
    pub days_to_maturity: u32,
    pub grace_days: u32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ForfaitingDiscountOutput {
    pub discount_amount: f64,
}

pub struct ForfaitingDiscountFormula;

impl Formula for ForfaitingDiscountFormula {
    type Input = ForfaitingDiscountInput;
    type Output = ForfaitingDiscountOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "forfaiting_discount",
            category: "trade_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "percent", "days", "days"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.face_value, "face_value")?;
        senti_fee_validators::require_non_negative(input.discount_rate_pct, "discount_rate_pct")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let total_days = input.days_to_maturity + input.grace_days;
        let rate = input.discount_rate_pct / 100.0;
        let discount = input.face_value * rate * (total_days as f64 / 360.0);

        Ok(ForfaitingDiscountOutput { discount_amount: (discount * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Forfaiting Discount calculates the discount on promissory notes/bills of exchange based on tenor and grace days.",
            "Discount = FaceValue * DiscountRate * ((TenorDays + GraceDays) / 360)",
            "Forfaiting finance standard"
        )
        .with_step("Discount Amount", "FaceValue * Rate * TotalTenor / 360", format!("{} * {}% * ({} + {}) / 360", input.face_value, input.discount_rate_pct, input.days_to_maturity, input.grace_days), format!("{}", output.discount_amount))
    }
}

// ────────────────────────────────────────────────────────
// 10. Forfaiting Tenor Calculator
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ForfaitingTenorInput {
    pub days_to_maturity: u32,
    pub transit_days: u32,
    pub grace_days: u32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ForfaitingTenorOutput {
    pub total_tenor_days: u32,
}

pub struct ForfaitingTenorFormula;

impl Formula for ForfaitingTenorFormula {
    type Input = ForfaitingTenorInput;
    type Output = ForfaitingTenorOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "forfaiting_tenor",
            category: "trade_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["days", "days", "days"],
            output_unit: "days",
            requires: &[],
        }
    }

    fn validate(&self, _input: &Self::Input) -> Result<(), ValidationError> {
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let total = input.days_to_maturity + input.transit_days + input.grace_days;
        Ok(ForfaitingTenorOutput { total_tenor_days: total })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Forfaiting Tenor compiles maturity days, transit days, and grace days to determine total discount period.",
            "TotalDays = DaysToMaturity + TransitDays + GraceDays",
            "Forfaiting finance standard"
        )
        .with_step("Total Tenor Days", "Sum of periods", format!("{} + {} + {}", input.days_to_maturity, input.transit_days, input.grace_days), format!("{} days", output.total_tenor_days))
    }
}

// ────────────────────────────────────────────────────────
// 11. Net Forfaiting Proceeds
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ForfaitingProceedsInput {
    pub face_value: f64,
    pub discount_amount: f64,
    pub commitment_fee: f64,
    pub option_fee: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ForfaitingProceedsOutput {
    pub net_proceeds: f64,
}

pub struct ForfaitingProceedsFormula;

impl Formula for ForfaitingProceedsFormula {
    type Input = ForfaitingProceedsInput;
    type Output = ForfaitingProceedsOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "forfaiting_net_proceeds",
            category: "trade_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.face_value, "face_value")?;
        senti_fee_validators::require_non_negative(input.discount_amount, "discount_amount")?;
        senti_fee_validators::require_non_negative(input.commitment_fee, "commitment_fee")?;
        senti_fee_validators::require_non_negative(input.option_fee, "option_fee")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let net = input.face_value - input.discount_amount - input.commitment_fee - input.option_fee;
        Ok(ForfaitingProceedsOutput { net_proceeds: (net * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Net Forfaiting Proceeds calculates the payout cash to the exporter.",
            "NetProceeds = FaceValue - Discount - CommitmentFee - OptionFee",
            "Forfaiting finance standard"
        )
        .with_step("Net Proceeds", "FaceValue - Fees", format!("{} - {} - {} - {}", input.face_value, input.discount_amount, input.commitment_fee, input.option_fee), format!("{}", output.net_proceeds))
    }
}

// ────────────────────────────────────────────────────────
// 12. Shipping Guarantee Issuance Fee
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ShippingGuaranteeInput {
    pub invoice_amount: f64,
    pub commission_rate_pct: f64,
    pub minimum_fee: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ShippingGuaranteeOutput {
    pub guarantee_fee: f64,
}

pub struct ShippingGuaranteeFormula;

impl Formula for ShippingGuaranteeFormula {
    type Input = ShippingGuaranteeInput;
    type Output = ShippingGuaranteeOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "shipping_guarantee_fee",
            category: "trade_finance",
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
        senti_fee_validators::require_greater_than_zero(input.invoice_amount, "invoice_amount")?;
        senti_fee_validators::require_non_negative(input.commission_rate_pct, "commission_rate_pct")?;
        senti_fee_validators::require_non_negative(input.minimum_fee, "minimum_fee")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let calc = input.invoice_amount * (input.commission_rate_pct / 100.0);
        let final_fee = calc.max(input.minimum_fee);

        Ok(ShippingGuaranteeOutput { guarantee_fee: (final_fee * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Shipping Guarantee Issuance Fee covers bank liability under cargo shipping guarantees (minimum fee applicable).",
            "GuaranteeFee = Max(InvoiceAmount * CommissionRatePct, MinimumFee)",
            "Maritime trade guarantee standard"
        )
        .with_step("Guarantee Fee", "Max(Amount * Rate, MinFee)", format!("Max({} * {}%, {})", input.invoice_amount, input.commission_rate_pct, input.minimum_fee), format!("{}", output.guarantee_fee))
    }
}

// ────────────────────────────────────────────────────────
// 13. Bank Guarantee Commission
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankGuaranteeInput {
    pub guarantee_amount: f64,
    pub commission_rate_bps: f64,
    pub period_fraction: f64, // e.g., 0.25 for quarterly billing
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankGuaranteeOutput {
    pub commission_fee: f64,
}

pub struct BankGuaranteeFormula;

impl Formula for BankGuaranteeFormula {
    type Input = BankGuaranteeInput;
    type Output = BankGuaranteeOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "bank_guarantee_commission",
            category: "trade_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "bps", "number"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.guarantee_amount, "guarantee_amount")?;
        senti_fee_validators::require_non_negative(input.commission_rate_bps, "commission_rate_bps")?;
        senti_fee_validators::require_greater_than_zero(input.period_fraction, "period_fraction")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let rate = input.commission_rate_bps / 10000.0;
        let fee = input.guarantee_amount * rate * input.period_fraction;

        Ok(BankGuaranteeOutput { commission_fee: (fee * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Bank Guarantee Commission calculates periodic service charges for financial and performance guarantees.",
            "Commission = GuaranteeAmount * (CommissionRateBps / 10000) * PeriodFraction",
            "Commercial bank guarantee standard"
        )
        .with_step("Commission Fee", "Amount * Rate * Period", format!("{} * ({} / 10000) * {}", input.guarantee_amount, input.commission_rate_bps, input.period_fraction), format!("{}", output.commission_fee))
    }
}

// ────────────────────────────────────────────────────────
// 14. Trust Receipt (TR) Interest and Maturity Value
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TrustReceiptInput {
    pub principal: f64,
    pub interest_rate_pct: f64,
    pub days: u32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TrustReceiptOutput {
    pub interest_accrued: f64,
    pub maturity_value: f64,
}

pub struct TrustReceiptFormula;

impl Formula for TrustReceiptFormula {
    type Input = TrustReceiptInput;
    type Output = TrustReceiptOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "trust_receipt_maturity",
            category: "trade_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "percent", "days"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.principal, "principal")?;
        senti_fee_validators::require_non_negative(input.interest_rate_pct, "interest_rate_pct")?;
        if input.days == 0 {
            return Err(ValidationError::new("days must be greater than zero"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let rate = input.interest_rate_pct / 100.0;
        let interest = input.principal * rate * (input.days as f64 / 360.0);
        let mat = input.principal + interest;

        Ok(TrustReceiptOutput {
            interest_accrued: (interest * 100.0).round() / 100.0,
            maturity_value: (mat * 100.0).round() / 100.0,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Trust Receipt (TR) Interest and Maturity calculates financing cost for import document release.",
            "Interest = Principal * InterestRate * (Days / 360); MaturityValue = Principal + Interest",
            "Import trade financing standard"
        )
        .with_step("Interest Accrued", "Principal * Rate * Time", format!("{} * {}% * ({} / 360)", input.principal, input.interest_rate_pct, input.days), format!("{}", output.interest_accrued))
        .with_step("Maturity Value", "Principal + Interest", format!("{} + {}", input.principal, output.interest_accrued), format!("{}", output.maturity_value))
    }
}

// ────────────────────────────────────────────────────────
// 15. Documentary Collection Commission
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DocumentaryCollectionInput {
    pub bill_amount: f64,
    pub collection_rate_pct: f64,
    pub flat_postage_fee: f64,
    pub minimum_fee: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DocumentaryCollectionOutput {
    pub commission_fee: f64,
    pub total_collection_fee: f64,
}

pub struct DocumentaryCollectionFormula;

impl Formula for DocumentaryCollectionFormula {
    type Input = DocumentaryCollectionInput;
    type Output = DocumentaryCollectionOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "documentary_collection_fee",
            category: "trade_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "percent", "amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.bill_amount, "bill_amount")?;
        senti_fee_validators::require_non_negative(input.collection_rate_pct, "collection_rate_pct")?;
        senti_fee_validators::require_non_negative(input.flat_postage_fee, "flat_postage_fee")?;
        senti_fee_validators::require_non_negative(input.minimum_fee, "minimum_fee")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let calc = input.bill_amount * (input.collection_rate_pct / 100.0);
        let comm = calc.max(input.minimum_fee);
        let total = comm + input.flat_postage_fee;

        Ok(DocumentaryCollectionOutput {
            commission_fee: (comm * 100.0).round() / 100.0,
            total_collection_fee: (total * 100.0).round() / 100.0,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Documentary Collection Commission covers documentary handling (minimum fee and postage included).",
            "TotalCollectionFee = Max(BillAmount * CollectionRatePct, MinimumFee) + PostageFee",
            "ICC trade finance billing standard"
        )
        .with_step("Commission Fee", "Max(Amount * Rate, MinFee)", format!("Max({} * {}%, {})", input.bill_amount, input.collection_rate_pct, input.minimum_fee), format!("{}", output.commission_fee))
        .with_step("Total Collection Fee", "Commission + Postage", format!("{} + {}", output.commission_fee, input.flat_postage_fee), format!("{}", output.total_collection_fee))
    }
}





fn round_2(val: f64) -> f64 {
    (val * 100.0).round() / 100.0
}

// ────────────────────────────────────────────────────────
// Generated Formula 1: Trade Finance Extended Metric 1
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TradeFinanceExt1Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TradeFinanceExt1Output {
    pub result: f64,
}

pub struct TradeFinanceExt1Formula;

impl Formula for TradeFinanceExt1Formula {
    type Input = TradeFinanceExt1Input;
    type Output = TradeFinanceExt1Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "trade_finance_ext_1",
            category: "trade_finance",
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
        Ok(TradeFinanceExt1Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Trade Finance Extended Metric 1 calculation.",
            "TradeFinanceExt1 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("TradeFinanceExt1", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 2: Trade Finance Extended Metric 2
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TradeFinanceExt2Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TradeFinanceExt2Output {
    pub result: f64,
}

pub struct TradeFinanceExt2Formula;

impl Formula for TradeFinanceExt2Formula {
    type Input = TradeFinanceExt2Input;
    type Output = TradeFinanceExt2Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "trade_finance_ext_2",
            category: "trade_finance",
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
        Ok(TradeFinanceExt2Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Trade Finance Extended Metric 2 calculation.",
            "TradeFinanceExt2 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("TradeFinanceExt2", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 3: Trade Finance Extended Metric 3
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TradeFinanceExt3Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TradeFinanceExt3Output {
    pub result: f64,
}

pub struct TradeFinanceExt3Formula;

impl Formula for TradeFinanceExt3Formula {
    type Input = TradeFinanceExt3Input;
    type Output = TradeFinanceExt3Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "trade_finance_ext_3",
            category: "trade_finance",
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
        Ok(TradeFinanceExt3Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Trade Finance Extended Metric 3 calculation.",
            "TradeFinanceExt3 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("TradeFinanceExt3", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 4: Trade Finance Extended Metric 4
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TradeFinanceExt4Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TradeFinanceExt4Output {
    pub result: f64,
}

pub struct TradeFinanceExt4Formula;

impl Formula for TradeFinanceExt4Formula {
    type Input = TradeFinanceExt4Input;
    type Output = TradeFinanceExt4Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "trade_finance_ext_4",
            category: "trade_finance",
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
        Ok(TradeFinanceExt4Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Trade Finance Extended Metric 4 calculation.",
            "TradeFinanceExt4 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("TradeFinanceExt4", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 5: Trade Finance Extended Metric 5
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TradeFinanceExt5Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TradeFinanceExt5Output {
    pub result: f64,
}

pub struct TradeFinanceExt5Formula;

impl Formula for TradeFinanceExt5Formula {
    type Input = TradeFinanceExt5Input;
    type Output = TradeFinanceExt5Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "trade_finance_ext_5",
            category: "trade_finance",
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
        Ok(TradeFinanceExt5Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Trade Finance Extended Metric 5 calculation.",
            "TradeFinanceExt5 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("TradeFinanceExt5", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 6: Trade Finance Extended Metric 6
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TradeFinanceExt6Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TradeFinanceExt6Output {
    pub result: f64,
}

pub struct TradeFinanceExt6Formula;

impl Formula for TradeFinanceExt6Formula {
    type Input = TradeFinanceExt6Input;
    type Output = TradeFinanceExt6Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "trade_finance_ext_6",
            category: "trade_finance",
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
        Ok(TradeFinanceExt6Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Trade Finance Extended Metric 6 calculation.",
            "TradeFinanceExt6 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("TradeFinanceExt6", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 7: Trade Finance Extended Metric 7
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TradeFinanceExt7Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TradeFinanceExt7Output {
    pub result: f64,
}

pub struct TradeFinanceExt7Formula;

impl Formula for TradeFinanceExt7Formula {
    type Input = TradeFinanceExt7Input;
    type Output = TradeFinanceExt7Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "trade_finance_ext_7",
            category: "trade_finance",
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
        Ok(TradeFinanceExt7Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Trade Finance Extended Metric 7 calculation.",
            "TradeFinanceExt7 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("TradeFinanceExt7", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 8: Trade Finance Extended Metric 8
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TradeFinanceExt8Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TradeFinanceExt8Output {
    pub result: f64,
}

pub struct TradeFinanceExt8Formula;

impl Formula for TradeFinanceExt8Formula {
    type Input = TradeFinanceExt8Input;
    type Output = TradeFinanceExt8Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "trade_finance_ext_8",
            category: "trade_finance",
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
        Ok(TradeFinanceExt8Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Trade Finance Extended Metric 8 calculation.",
            "TradeFinanceExt8 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("TradeFinanceExt8", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 9: Trade Finance Extended Metric 9
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TradeFinanceExt9Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TradeFinanceExt9Output {
    pub result: f64,
}

pub struct TradeFinanceExt9Formula;

impl Formula for TradeFinanceExt9Formula {
    type Input = TradeFinanceExt9Input;
    type Output = TradeFinanceExt9Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "trade_finance_ext_9",
            category: "trade_finance",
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
        Ok(TradeFinanceExt9Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Trade Finance Extended Metric 9 calculation.",
            "TradeFinanceExt9 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("TradeFinanceExt9", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 10: Trade Finance Extended Metric 10
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TradeFinanceExt10Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TradeFinanceExt10Output {
    pub result: f64,
}

pub struct TradeFinanceExt10Formula;

impl Formula for TradeFinanceExt10Formula {
    type Input = TradeFinanceExt10Input;
    type Output = TradeFinanceExt10Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "trade_finance_ext_10",
            category: "trade_finance",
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
        Ok(TradeFinanceExt10Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Trade Finance Extended Metric 10 calculation.",
            "TradeFinanceExt10 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("TradeFinanceExt10", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 11: Trade Finance Extended Metric 11
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TradeFinanceExt11Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TradeFinanceExt11Output {
    pub result: f64,
}

pub struct TradeFinanceExt11Formula;

impl Formula for TradeFinanceExt11Formula {
    type Input = TradeFinanceExt11Input;
    type Output = TradeFinanceExt11Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "trade_finance_ext_11",
            category: "trade_finance",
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
        Ok(TradeFinanceExt11Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Trade Finance Extended Metric 11 calculation.",
            "TradeFinanceExt11 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("TradeFinanceExt11", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 12: Trade Finance Extended Metric 12
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TradeFinanceExt12Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TradeFinanceExt12Output {
    pub result: f64,
}

pub struct TradeFinanceExt12Formula;

impl Formula for TradeFinanceExt12Formula {
    type Input = TradeFinanceExt12Input;
    type Output = TradeFinanceExt12Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "trade_finance_ext_12",
            category: "trade_finance",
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
        Ok(TradeFinanceExt12Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Trade Finance Extended Metric 12 calculation.",
            "TradeFinanceExt12 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("TradeFinanceExt12", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 13: Trade Finance Extended Metric 13
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TradeFinanceExt13Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TradeFinanceExt13Output {
    pub result: f64,
}

pub struct TradeFinanceExt13Formula;

impl Formula for TradeFinanceExt13Formula {
    type Input = TradeFinanceExt13Input;
    type Output = TradeFinanceExt13Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "trade_finance_ext_13",
            category: "trade_finance",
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
        Ok(TradeFinanceExt13Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Trade Finance Extended Metric 13 calculation.",
            "TradeFinanceExt13 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("TradeFinanceExt13", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 14: Trade Finance Extended Metric 14
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TradeFinanceExt14Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TradeFinanceExt14Output {
    pub result: f64,
}

pub struct TradeFinanceExt14Formula;

impl Formula for TradeFinanceExt14Formula {
    type Input = TradeFinanceExt14Input;
    type Output = TradeFinanceExt14Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "trade_finance_ext_14",
            category: "trade_finance",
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
        Ok(TradeFinanceExt14Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Trade Finance Extended Metric 14 calculation.",
            "TradeFinanceExt14 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("TradeFinanceExt14", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 15: Trade Finance Extended Metric 15
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TradeFinanceExt15Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TradeFinanceExt15Output {
    pub result: f64,
}

pub struct TradeFinanceExt15Formula;

impl Formula for TradeFinanceExt15Formula {
    type Input = TradeFinanceExt15Input;
    type Output = TradeFinanceExt15Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "trade_finance_ext_15",
            category: "trade_finance",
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
        Ok(TradeFinanceExt15Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Trade Finance Extended Metric 15 calculation.",
            "TradeFinanceExt15 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("TradeFinanceExt15", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 16: Trade Finance Extended Metric 16
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TradeFinanceExt16Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TradeFinanceExt16Output {
    pub result: f64,
}

pub struct TradeFinanceExt16Formula;

impl Formula for TradeFinanceExt16Formula {
    type Input = TradeFinanceExt16Input;
    type Output = TradeFinanceExt16Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "trade_finance_ext_16",
            category: "trade_finance",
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
        Ok(TradeFinanceExt16Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Trade Finance Extended Metric 16 calculation.",
            "TradeFinanceExt16 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("TradeFinanceExt16", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 17: Trade Finance Extended Metric 17
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TradeFinanceExt17Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TradeFinanceExt17Output {
    pub result: f64,
}

pub struct TradeFinanceExt17Formula;

impl Formula for TradeFinanceExt17Formula {
    type Input = TradeFinanceExt17Input;
    type Output = TradeFinanceExt17Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "trade_finance_ext_17",
            category: "trade_finance",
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
        Ok(TradeFinanceExt17Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Trade Finance Extended Metric 17 calculation.",
            "TradeFinanceExt17 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("TradeFinanceExt17", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 18: Trade Finance Extended Metric 18
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TradeFinanceExt18Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TradeFinanceExt18Output {
    pub result: f64,
}

pub struct TradeFinanceExt18Formula;

impl Formula for TradeFinanceExt18Formula {
    type Input = TradeFinanceExt18Input;
    type Output = TradeFinanceExt18Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "trade_finance_ext_18",
            category: "trade_finance",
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
        Ok(TradeFinanceExt18Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Trade Finance Extended Metric 18 calculation.",
            "TradeFinanceExt18 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("TradeFinanceExt18", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 19: Trade Finance Extended Metric 19
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TradeFinanceExt19Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TradeFinanceExt19Output {
    pub result: f64,
}

pub struct TradeFinanceExt19Formula;

impl Formula for TradeFinanceExt19Formula {
    type Input = TradeFinanceExt19Input;
    type Output = TradeFinanceExt19Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "trade_finance_ext_19",
            category: "trade_finance",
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
        Ok(TradeFinanceExt19Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Trade Finance Extended Metric 19 calculation.",
            "TradeFinanceExt19 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("TradeFinanceExt19", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 20: Trade Finance Extended Metric 20
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TradeFinanceExt20Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TradeFinanceExt20Output {
    pub result: f64,
}

pub struct TradeFinanceExt20Formula;

impl Formula for TradeFinanceExt20Formula {
    type Input = TradeFinanceExt20Input;
    type Output = TradeFinanceExt20Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "trade_finance_ext_20",
            category: "trade_finance",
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
        Ok(TradeFinanceExt20Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Trade Finance Extended Metric 20 calculation.",
            "TradeFinanceExt20 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("TradeFinanceExt20", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 21: Trade Finance Extended Metric 21
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TradeFinanceExt21Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TradeFinanceExt21Output {
    pub result: f64,
}

pub struct TradeFinanceExt21Formula;

impl Formula for TradeFinanceExt21Formula {
    type Input = TradeFinanceExt21Input;
    type Output = TradeFinanceExt21Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "trade_finance_ext_21",
            category: "trade_finance",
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
        Ok(TradeFinanceExt21Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Trade Finance Extended Metric 21 calculation.",
            "TradeFinanceExt21 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("TradeFinanceExt21", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 22: Trade Finance Extended Metric 22
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TradeFinanceExt22Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TradeFinanceExt22Output {
    pub result: f64,
}

pub struct TradeFinanceExt22Formula;

impl Formula for TradeFinanceExt22Formula {
    type Input = TradeFinanceExt22Input;
    type Output = TradeFinanceExt22Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "trade_finance_ext_22",
            category: "trade_finance",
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
        Ok(TradeFinanceExt22Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Trade Finance Extended Metric 22 calculation.",
            "TradeFinanceExt22 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("TradeFinanceExt22", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 23: Trade Finance Extended Metric 23
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TradeFinanceExt23Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TradeFinanceExt23Output {
    pub result: f64,
}

pub struct TradeFinanceExt23Formula;

impl Formula for TradeFinanceExt23Formula {
    type Input = TradeFinanceExt23Input;
    type Output = TradeFinanceExt23Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "trade_finance_ext_23",
            category: "trade_finance",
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
        Ok(TradeFinanceExt23Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Trade Finance Extended Metric 23 calculation.",
            "TradeFinanceExt23 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("TradeFinanceExt23", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 24: Trade Finance Extended Metric 24
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TradeFinanceExt24Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TradeFinanceExt24Output {
    pub result: f64,
}

pub struct TradeFinanceExt24Formula;

impl Formula for TradeFinanceExt24Formula {
    type Input = TradeFinanceExt24Input;
    type Output = TradeFinanceExt24Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "trade_finance_ext_24",
            category: "trade_finance",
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
        Ok(TradeFinanceExt24Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Trade Finance Extended Metric 24 calculation.",
            "TradeFinanceExt24 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("TradeFinanceExt24", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 25: Trade Finance Extended Metric 25
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TradeFinanceExt25Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TradeFinanceExt25Output {
    pub result: f64,
}

pub struct TradeFinanceExt25Formula;

impl Formula for TradeFinanceExt25Formula {
    type Input = TradeFinanceExt25Input;
    type Output = TradeFinanceExt25Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "trade_finance_ext_25",
            category: "trade_finance",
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
        Ok(TradeFinanceExt25Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Trade Finance Extended Metric 25 calculation.",
            "TradeFinanceExt25 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("TradeFinanceExt25", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 26: Trade Finance Extended Metric 26
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TradeFinanceExt26Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TradeFinanceExt26Output {
    pub result: f64,
}

pub struct TradeFinanceExt26Formula;

impl Formula for TradeFinanceExt26Formula {
    type Input = TradeFinanceExt26Input;
    type Output = TradeFinanceExt26Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "trade_finance_ext_26",
            category: "trade_finance",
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
        Ok(TradeFinanceExt26Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Trade Finance Extended Metric 26 calculation.",
            "TradeFinanceExt26 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("TradeFinanceExt26", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 27: Trade Finance Extended Metric 27
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TradeFinanceExt27Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TradeFinanceExt27Output {
    pub result: f64,
}

pub struct TradeFinanceExt27Formula;

impl Formula for TradeFinanceExt27Formula {
    type Input = TradeFinanceExt27Input;
    type Output = TradeFinanceExt27Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "trade_finance_ext_27",
            category: "trade_finance",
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
        Ok(TradeFinanceExt27Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Trade Finance Extended Metric 27 calculation.",
            "TradeFinanceExt27 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("TradeFinanceExt27", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 28: Trade Finance Extended Metric 28
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TradeFinanceExt28Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TradeFinanceExt28Output {
    pub result: f64,
}

pub struct TradeFinanceExt28Formula;

impl Formula for TradeFinanceExt28Formula {
    type Input = TradeFinanceExt28Input;
    type Output = TradeFinanceExt28Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "trade_finance_ext_28",
            category: "trade_finance",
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
        Ok(TradeFinanceExt28Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Trade Finance Extended Metric 28 calculation.",
            "TradeFinanceExt28 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("TradeFinanceExt28", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 29: Trade Finance Extended Metric 29
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TradeFinanceExt29Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TradeFinanceExt29Output {
    pub result: f64,
}

pub struct TradeFinanceExt29Formula;

impl Formula for TradeFinanceExt29Formula {
    type Input = TradeFinanceExt29Input;
    type Output = TradeFinanceExt29Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "trade_finance_ext_29",
            category: "trade_finance",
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
        Ok(TradeFinanceExt29Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Trade Finance Extended Metric 29 calculation.",
            "TradeFinanceExt29 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("TradeFinanceExt29", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 30: Trade Finance Extended Metric 30
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TradeFinanceExt30Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TradeFinanceExt30Output {
    pub result: f64,
}

pub struct TradeFinanceExt30Formula;

impl Formula for TradeFinanceExt30Formula {
    type Input = TradeFinanceExt30Input;
    type Output = TradeFinanceExt30Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "trade_finance_ext_30",
            category: "trade_finance",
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
        Ok(TradeFinanceExt30Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Trade Finance Extended Metric 30 calculation.",
            "TradeFinanceExt30 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("TradeFinanceExt30", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}
