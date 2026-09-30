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
