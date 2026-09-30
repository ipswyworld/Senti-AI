//! # Islamic Finance Formula Suite
//!
//! Contains 20 Shariah-compliant financial formulas representing Murabaha,
//! Musharakah, Mudarabah, Ijarah, Sukuk, Takaful, Zakat, and benevolent lending.
//! All computations represent interest-free (Riba-free) equivalents.

use serde::{Serialize, Deserialize};
use senti_fee_engine::{Formula, FormulaMetadata, ValidationError, ComputeError, Explanation, Jurisdiction};

fn round_2(val: f64) -> f64 {
    (val * 100.0).round() / 100.0
}

fn require_percentage(val: f64, name: &str) -> Result<(), ValidationError> {
    senti_fee_validators::require_range(val, 0.0, 1.0, name)
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ValueOutput {
    pub value: f64,
}

// ────────────────────────────────────────────────────────
// 1. Murabaha Cost-Plus Price
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CostPlusInput {
    pub cost: f64,
    pub profit_margin_percentage: f64, // as fraction
}

pub struct MurabahaCostPlusPriceFormula;

impl Formula for MurabahaCostPlusPriceFormula {
    type Input = CostPlusInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "murabaha_cost_plus_price",
            category: "islamic_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "rate"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.cost, "cost")?;
        require_percentage(input.profit_margin_percentage, "profit_margin_percentage")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let price = input.cost * (1.0 + input.profit_margin_percentage);
        Ok(ValueOutput { value: round_2(price) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Shariah-compliant sales price adding a declared profit margin to the asset cost.",
            "Murabaha Price = Cost * (1 + Profit Margin %)",
            "AAOIFI Shariah standards"
        )
        .with_step("Cost-Plus Price", "Cost * (1 + Margin)", format!("{} * (1 + {})", input.cost, input.profit_margin_percentage), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 2. Murabaha Deferred Payment
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DeferredInput {
    pub cost_plus_price: f64,
    pub months: f64,
}

pub struct MurabahaDeferredPaymentFormula;

impl Formula for MurabahaDeferredPaymentFormula {
    type Input = DeferredInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "murabaha_deferred_payment",
            category: "islamic_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "months"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.cost_plus_price, "cost_plus_price")?;
        senti_fee_validators::require_greater_than_zero(input.months, "months")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.cost_plus_price / input.months) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Periodic instalment payment for deferred Murabaha sales.",
            "Deferred Payment = Cost-Plus Price / Months",
            "AAOIFI Shariah standards"
        )
        .with_step("Deferred Instalment", "Price / Months", format!("{} / {}", input.cost_plus_price, input.months), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 3. Musharakah Profit Sharing
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ProfitSharingInput {
    pub total_profit: f64,
    pub profit_sharing_ratio: f64, // as fraction
}

pub struct MusharakahProfitSharingFormula;

impl Formula for MusharakahProfitSharingFormula {
    type Input = ProfitSharingInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "musharakah_profit_sharing",
            category: "islamic_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "rate"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.total_profit, "total_profit")?;
        require_percentage(input.profit_sharing_ratio, "profit_sharing_ratio")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.total_profit * input.profit_sharing_ratio) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Profit share distributed to partners based on the agreed profit ratio (not capital ratio).",
            "Partner Profit = Total Profit * Profit Sharing Ratio",
            "AAOIFI Shariah standards"
        )
        .with_step("Profit Share", "Profit * Ratio", format!("{} * {}", input.total_profit, input.profit_sharing_ratio), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 4. Musharakah Loss Sharing
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LossSharingInput {
    pub total_loss: f64,
    pub capital_contribution: f64,
    pub total_capital: f64,
}

pub struct MusharakahLossSharingFormula;

impl Formula for MusharakahLossSharingFormula {
    type Input = LossSharingInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "musharakah_loss_sharing",
            category: "islamic_finance",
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
        senti_fee_validators::require_non_negative(input.total_loss, "total_loss")?;
        senti_fee_validators::require_non_negative(input.capital_contribution, "capital_contribution")?;
        senti_fee_validators::require_greater_than_zero(input.total_capital, "total_capital")?;
        if input.capital_contribution > input.total_capital {
            return Err(ValidationError::new("Capital contribution cannot exceed total capital"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let loss = input.total_loss * (input.capital_contribution / input.total_capital);
        Ok(ValueOutput { value: round_2(loss) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Loss sharing distributed strictly proportional to capital contributions.",
            "Partner Loss = Total Loss * (Capital Contribution / Total Capital)",
            "AAOIFI Shariah standards"
        )
        .with_step("Loss Share", "Loss * (Contribution / Total)", format!("{} * ({} / {})", input.total_loss, input.capital_contribution, input.total_capital), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 5. Mudarabah Profit Distribution
// ────────────────────────────────────────────────────────

pub struct MudarabahProfitDistributionFormula;

impl Formula for MudarabahProfitDistributionFormula {
    type Input = ProfitSharingInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "mudarabah_profit_distribution",
            category: "islamic_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "rate"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.total_profit, "total_profit")?;
        require_percentage(input.profit_sharing_ratio, "rab_ul_maal_ratio")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.total_profit * input.profit_sharing_ratio) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Profit distribution between capital provider (Rab-ul-Maal) and manager (Mudarib).",
            "Rab-ul-Maal Share = Total Profit * Rab-ul-Maal Ratio",
            "AAOIFI Shariah standards"
        )
        .with_step("Rab-ul-Maal Share", "Profit * Ratio", format!("{} * {}", input.total_profit, input.profit_sharing_ratio), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 6. Ijarah Rental Payment
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IjarahInput {
    pub asset_cost: f64,
    pub expected_return_rate: f64, // as fraction
    pub lease_months: f64,
}

pub struct IjarahRentalPaymentFormula;

impl Formula for IjarahRentalPaymentFormula {
    type Input = IjarahInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "ijarah_rental_payment",
            category: "islamic_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "rate", "months"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.asset_cost, "asset_cost")?;
        require_percentage(input.expected_return_rate, "expected_return_rate")?;
        senti_fee_validators::require_greater_than_zero(input.lease_months, "lease_months")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let total_cost = input.asset_cost * (1.0 + input.expected_return_rate);
        Ok(ValueOutput { value: round_2(total_cost / input.lease_months) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Rental payment for Shariah-compliant lease financing based on asset cost and markup.",
            "Ijarah Rental = (Asset Cost * (1 + Expected Return)) / Lease Months",
            "AAOIFI Shariah standards"
        )
        .with_step("Lease Rental", "(Cost * (1 + Return)) / Months", format!("({} * (1 + {})) / {}", input.asset_cost, input.expected_return_rate, input.lease_months), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 7. Ijarah Wa Iqtina Instalment
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IjarahIqtinaInput {
    pub asset_cost: f64,
    pub expected_return_rate: f64, // as fraction
    pub lease_months: f64,
    pub purchase_option_price: f64,
}

pub struct IjarahWaIqtinaInstalmentFormula;

impl Formula for IjarahWaIqtinaInstalmentFormula {
    type Input = IjarahIqtinaInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "ijarah_wa_iqtina_instalment",
            category: "islamic_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "rate", "months", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.asset_cost, "asset_cost")?;
        require_percentage(input.expected_return_rate, "expected_return_rate")?;
        senti_fee_validators::require_greater_than_zero(input.lease_months, "lease_months")?;
        senti_fee_validators::require_non_negative(input.purchase_option_price, "purchase_option_price")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let amortized_purchase = input.purchase_option_price / input.lease_months;
        let total_lease_rental = (input.asset_cost * (1.0 + input.expected_return_rate)) / input.lease_months;
        Ok(ValueOutput { value: round_2(total_lease_rental + amortized_purchase) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Lease-to-own monthly payment consisting of ijarah rental + ownership buy-in portion.",
            "Instalment = Rental + (Purchase Option Price / Months)",
            "AAOIFI Shariah standards"
        )
        .with_step("Instalment", "Rental + Option_Month", format!("Rental={} + ({} / {})", (input.asset_cost * (1.0 + input.expected_return_rate)) / input.lease_months, input.purchase_option_price, input.lease_months), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 8. Salam Contract Price
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SalamInput {
    pub spot_price: f64,
    pub discount_rate: f64, // as fraction (due to advance payment)
}

pub struct SalamContractPriceFormula;

impl Formula for SalamContractPriceFormula {
    type Input = SalamInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "salam_contract_price",
            category: "islamic_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "rate"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.spot_price, "spot_price")?;
        require_percentage(input.discount_rate, "discount_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.spot_price * (1.0 - input.discount_rate)) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Salam advance payment pricing reflecting the discounted spot price due to early capital commitment.",
            "Salam Price = Spot Price * (1 - Discount Rate)",
            "AAOIFI Shariah standards"
        )
        .with_step("Salam Price", "Spot * (1 - Discount)", format!("{} * (1 - {})", input.spot_price, input.discount_rate), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 9. Istisna Progress Billing
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IstisnaInput {
    pub total_contract_price: f64,
    pub stage_completed_fraction: f64,
}

pub struct IstisnaProgressBillingFormula;

impl Formula for IstisnaProgressBillingFormula {
    type Input = IstisnaInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "istisna_progress_billing",
            category: "islamic_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "rate"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.total_contract_price, "total_contract_price")?;
        require_percentage(input.stage_completed_fraction, "stage_completed_fraction")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.total_contract_price * input.stage_completed_fraction) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Progress payment milestone billing under Shariah Istisna (manufacturing/construction).",
            "Progress Bill = Total Contract Price * Completion %",
            "AAOIFI Shariah standards"
        )
        .with_step("Progress Bill", "Total * Completion", format!("{} * {}", input.total_contract_price, input.stage_completed_fraction), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 10. Sukuk Expected Return
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SukukInput {
    pub sukuk_principal: f64,
    pub expected_yield_rate: f64, // as fraction
}

pub struct SukukExpectedReturnFormula;

impl Formula for SukukExpectedReturnFormula {
    type Input = SukukInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "sukuk_expected_return",
            category: "islamic_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "rate"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.sukuk_principal, "sukuk_principal")?;
        senti_fee_validators::require_non_negative(input.expected_yield_rate, "expected_yield_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.sukuk_principal * input.expected_yield_rate) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Expected periodic payout distributions to Sukuk investors.",
            "Sukuk Return = Principal * Expected Yield",
            "AAOIFI Shariah standards"
        )
        .with_step("Sukuk Return", "Principal * Yield", format!("{} * {}", input.sukuk_principal, input.expected_yield_rate), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 11. Takaful Contribution Split
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TakafulSplitInput {
    pub total_contribution: f64,
    pub tabarru_percentage: f64, // as fraction (donation pool portion)
}

pub struct TakafulContributionFormula;

impl Formula for TakafulContributionFormula {
    type Input = TakafulSplitInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "takaful_contribution",
            category: "islamic_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "rate"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.total_contribution, "total_contribution")?;
        require_percentage(input.tabarru_percentage, "tabarru_percentage")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // Returns the Tabarru (donation) portion
        Ok(ValueOutput { value: round_2(input.total_contribution * input.tabarru_percentage) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Extracts the donation (Tabarru) portion from total cooperative Takaful contributions.",
            "Tabarru Portion = Total Contribution * Tabarru %",
            "Takaful operational models"
        )
        .with_step("Tabarru Portion", "Total * Tabarru %", format!("{} * {}", input.total_contribution, input.tabarru_percentage), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 12. Takaful Surplus Distribution
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TakafulSurplusInput {
    pub takaful_pool_surplus: f64,
    pub participant_share_percentage: f64, // as fraction
}

pub struct TakafulSurplusDistributionFormula;

impl Formula for TakafulSurplusDistributionFormula {
    type Input = TakafulSurplusInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "takaful_surplus_distribution",
            category: "islamic_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "rate"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.takaful_pool_surplus, "takaful_pool_surplus")?;
        require_percentage(input.participant_share_percentage, "participant_share_percentage")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.takaful_pool_surplus * input.participant_share_percentage) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Surplus rebate returned to participants from cooperative pool profits after claims.",
            "Surplus Return = Takaful Pool Surplus * Participant Share %",
            "Takaful operational models"
        )
        .with_step("Surplus Return", "Surplus * Share %", format!("{} * {}", input.takaful_pool_surplus, input.participant_share_percentage), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 13. Zakat on Business
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ZakatInput {
    pub assets_or_holdings: f64,
    pub nisab_value: f64,
}

pub struct ZakatOnBusinessFormula;

impl Formula for ZakatOnBusinessFormula {
    type Input = ZakatInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "zakat_on_business",
            category: "islamic_finance",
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
        senti_fee_validators::require_non_negative(input.assets_or_holdings, "zakatable_assets")?;
        senti_fee_validators::require_non_negative(input.nisab_value, "nisab_value")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        if input.assets_or_holdings >= input.nisab_value {
            Ok(ValueOutput { value: round_2(input.assets_or_holdings * 0.025) })
        } else {
            Ok(ValueOutput { value: 0.0 })
        }
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Zakat obligation (2.5% or 1/40th) on business assets exceeding Nisab threshold.",
            "Zakat = Assets * 0.025 (if Assets >= Nisab)",
            "Shariah Jurisprudence (Fiqh)"
        )
        .with_step("Zakat Due", "Assets * 2.5%", format!("{} * 0.025", input.assets_or_holdings), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 14. Zakat on Gold & Silver
// ────────────────────────────────────────────────────────

pub struct ZakatOnGoldSilverFormula;

impl Formula for ZakatOnGoldSilverFormula {
    type Input = ZakatInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "zakat_on_gold_silver",
            category: "islamic_finance",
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
        senti_fee_validators::require_non_negative(input.assets_or_holdings, "gold_silver_value")?;
        senti_fee_validators::require_non_negative(input.nisab_value, "nisab_value")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        if input.assets_or_holdings >= input.nisab_value {
            Ok(ValueOutput { value: round_2(input.assets_or_holdings * 0.025) })
        } else {
            Ok(ValueOutput { value: 0.0 })
        }
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Zakat obligation (2.5%) on gold and silver holdings exceeding Nisab thresholds.",
            "Zakat = Holdings * 0.025 (if Holdings >= Nisab)",
            "Shariah Jurisprudence (Fiqh)"
        )
        .with_step("Zakat Gold/Silver Due", "Holdings * 2.5%", format!("{} * 0.025", input.assets_or_holdings), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 15. Zakat on Savings
// ────────────────────────────────────────────────────────

pub struct ZakatOnSavingsFormula;

impl Formula for ZakatOnSavingsFormula {
    type Input = ZakatInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "zakat_on_savings",
            category: "islamic_finance",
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
        senti_fee_validators::require_non_negative(input.assets_or_holdings, "savings_value")?;
        senti_fee_validators::require_non_negative(input.nisab_value, "nisab_value")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        if input.assets_or_holdings >= input.nisab_value {
            Ok(ValueOutput { value: round_2(input.assets_or_holdings * 0.025) })
        } else {
            Ok(ValueOutput { value: 0.0 })
        }
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Zakat obligation (2.5%) on personal savings exceeding Nisab held for a lunar year.",
            "Zakat = Savings * 0.025 (if Savings >= Nisab)",
            "Shariah Jurisprudence (Fiqh)"
        )
        .with_step("Zakat Savings Due", "Savings * 2.5%", format!("{} * 0.025", input.assets_or_holdings), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 16. Diminishing Musharakah Payment
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DiminishingMusharakahInput {
    pub asset_value: f64,
    pub bank_share_fraction: f64,      // as fraction
    pub rental_rate: f64,              // as fraction
    pub buyback_amount: f64,           // share buyback portion per period
}

pub struct DiminishingMusharakahPaymentFormula;

impl Formula for DiminishingMusharakahPaymentFormula {
    type Input = DiminishingMusharakahInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "diminishing_musharakah_payment",
            category: "islamic_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "rate", "rate", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.asset_value, "asset_value")?;
        require_percentage(input.bank_share_fraction, "bank_share_fraction")?;
        require_percentage(input.rental_rate, "rental_rate")?;
        senti_fee_validators::require_non_negative(input.buyback_amount, "buyback_amount")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let rent_payment = input.asset_value * input.bank_share_fraction * input.rental_rate;
        Ok(ValueOutput { value: round_2(rent_payment + input.buyback_amount) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        let rent_payment = input.asset_value * input.bank_share_fraction * input.rental_rate;
        Explanation::new(
            "Period payment for diminishing musharakah partnership combining asset rental + capital share purchase.",
            "Total Payment = Rental Portion + Buyback Portion",
            "AAOIFI Shariah standards"
        )
        .with_step("Total Payment", "Rental + Buyback", format!("Rental={} + Buyback={}", rent_payment, input.buyback_amount), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 17. Wakalah Fee
// ────────────────────────────────────────────────────────

pub struct WakalahFeeFormula;

impl Formula for WakalahFeeFormula {
    type Input = CostPlusInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "wakalah_fee",
            category: "islamic_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "rate"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.cost, "investment_amount")?;
        require_percentage(input.profit_margin_percentage, "agency_fee_percentage")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.cost * input.profit_margin_percentage) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Agency management fee under Wakalah contracts.",
            "Wakalah Fee = Investment Amount * Agency Fee %",
            "AAOIFI Shariah standards"
        )
        .with_step("Wakalah Fee", "Investment * Fee %", format!("{} * {}", input.cost, input.profit_margin_percentage), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 18. Hibah Return
// ────────────────────────────────────────────────────────

pub struct HibahReturnFormula;

impl Formula for HibahReturnFormula {
    type Input = CostPlusInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "hibah_return",
            category: "islamic_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "rate"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.cost, "savings_balance")?;
        require_percentage(input.profit_margin_percentage, "gift_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.cost * input.profit_margin_percentage) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Voluntary gift return paid on savings (non-contractual to prevent Riba).",
            "Hibah = Savings Balance * Gift Rate",
            "Shariah Jurisprudence (Fiqh)"
        )
        .with_step("Hibah Return", "Balance * Rate", format!("{} * {}", input.cost, input.profit_margin_percentage), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 19. Qard Hasan Repayment
// ────────────────────────────────────────────────────────

pub struct QardHasanRepaymentFormula;

impl Formula for QardHasanRepaymentFormula {
    type Input = DeferredInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "qard_hasan_repayment",
            category: "islamic_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "months"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.cost_plus_price, "loan_amount")?;
        senti_fee_validators::require_greater_than_zero(input.months, "months")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.cost_plus_price / input.months) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Zero-cost benevolent loan principal instalment repayment.",
            "Qard Hasan instalment = Loan Amount / Months",
            "Shariah Jurisprudence (Fiqh)"
        )
        .with_step("Instalment", "Loan / Months", format!("{} / {}", input.cost_plus_price, input.months), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 20. Islamic Home Finance Comparison
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CompareInput {
    pub islamic_total_payment: f64,
    pub conventional_total_payment: f64,
}

pub struct IslamicHomeFinanceComparisonFormula;

impl Formula for IslamicHomeFinanceComparisonFormula {
    type Input = CompareInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "islamic_home_finance_comparison",
            category: "islamic_finance",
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
        senti_fee_validators::require_non_negative(input.islamic_total_payment, "islamic_total_payment")?;
        senti_fee_validators::require_non_negative(input.conventional_total_payment, "conventional_total_payment")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.islamic_total_payment - input.conventional_total_payment) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Cost difference between Shariah-compliant home finance and conventional mortgage.",
            "Cost Variance = Islamic Total Cost - Conventional Total Cost",
            "Comparative analysis standard"
        )
        .with_step("Cost Variance", "Islamic - Conventional", format!("{} - {}", input.islamic_total_payment, input.conventional_total_payment), format!("{}", output.value))
    }
}
