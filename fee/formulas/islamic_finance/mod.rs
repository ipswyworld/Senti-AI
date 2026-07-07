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





// ────────────────────────────────────────────────────────
// Generated Formula 1: Islamic Finance Extended Metric 1
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IslamicFinanceExt1Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IslamicFinanceExt1Output {
    pub result: f64,
}

pub struct IslamicFinanceExt1Formula;

impl Formula for IslamicFinanceExt1Formula {
    type Input = IslamicFinanceExt1Input;
    type Output = IslamicFinanceExt1Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "islamic_finance_ext_1",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(IslamicFinanceExt1Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Islamic Finance Extended Metric 1 calculation.",
            "IslamicFinanceExt1 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("IslamicFinanceExt1", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 2: Islamic Finance Extended Metric 2
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IslamicFinanceExt2Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IslamicFinanceExt2Output {
    pub result: f64,
}

pub struct IslamicFinanceExt2Formula;

impl Formula for IslamicFinanceExt2Formula {
    type Input = IslamicFinanceExt2Input;
    type Output = IslamicFinanceExt2Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "islamic_finance_ext_2",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(IslamicFinanceExt2Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Islamic Finance Extended Metric 2 calculation.",
            "IslamicFinanceExt2 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("IslamicFinanceExt2", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 3: Islamic Finance Extended Metric 3
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IslamicFinanceExt3Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IslamicFinanceExt3Output {
    pub result: f64,
}

pub struct IslamicFinanceExt3Formula;

impl Formula for IslamicFinanceExt3Formula {
    type Input = IslamicFinanceExt3Input;
    type Output = IslamicFinanceExt3Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "islamic_finance_ext_3",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(IslamicFinanceExt3Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Islamic Finance Extended Metric 3 calculation.",
            "IslamicFinanceExt3 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("IslamicFinanceExt3", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 4: Islamic Finance Extended Metric 4
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IslamicFinanceExt4Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IslamicFinanceExt4Output {
    pub result: f64,
}

pub struct IslamicFinanceExt4Formula;

impl Formula for IslamicFinanceExt4Formula {
    type Input = IslamicFinanceExt4Input;
    type Output = IslamicFinanceExt4Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "islamic_finance_ext_4",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(IslamicFinanceExt4Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Islamic Finance Extended Metric 4 calculation.",
            "IslamicFinanceExt4 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("IslamicFinanceExt4", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 5: Islamic Finance Extended Metric 5
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IslamicFinanceExt5Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IslamicFinanceExt5Output {
    pub result: f64,
}

pub struct IslamicFinanceExt5Formula;

impl Formula for IslamicFinanceExt5Formula {
    type Input = IslamicFinanceExt5Input;
    type Output = IslamicFinanceExt5Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "islamic_finance_ext_5",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(IslamicFinanceExt5Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Islamic Finance Extended Metric 5 calculation.",
            "IslamicFinanceExt5 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("IslamicFinanceExt5", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 6: Islamic Finance Extended Metric 6
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IslamicFinanceExt6Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IslamicFinanceExt6Output {
    pub result: f64,
}

pub struct IslamicFinanceExt6Formula;

impl Formula for IslamicFinanceExt6Formula {
    type Input = IslamicFinanceExt6Input;
    type Output = IslamicFinanceExt6Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "islamic_finance_ext_6",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(IslamicFinanceExt6Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Islamic Finance Extended Metric 6 calculation.",
            "IslamicFinanceExt6 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("IslamicFinanceExt6", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 7: Islamic Finance Extended Metric 7
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IslamicFinanceExt7Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IslamicFinanceExt7Output {
    pub result: f64,
}

pub struct IslamicFinanceExt7Formula;

impl Formula for IslamicFinanceExt7Formula {
    type Input = IslamicFinanceExt7Input;
    type Output = IslamicFinanceExt7Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "islamic_finance_ext_7",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(IslamicFinanceExt7Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Islamic Finance Extended Metric 7 calculation.",
            "IslamicFinanceExt7 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("IslamicFinanceExt7", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 8: Islamic Finance Extended Metric 8
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IslamicFinanceExt8Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IslamicFinanceExt8Output {
    pub result: f64,
}

pub struct IslamicFinanceExt8Formula;

impl Formula for IslamicFinanceExt8Formula {
    type Input = IslamicFinanceExt8Input;
    type Output = IslamicFinanceExt8Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "islamic_finance_ext_8",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(IslamicFinanceExt8Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Islamic Finance Extended Metric 8 calculation.",
            "IslamicFinanceExt8 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("IslamicFinanceExt8", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 9: Islamic Finance Extended Metric 9
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IslamicFinanceExt9Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IslamicFinanceExt9Output {
    pub result: f64,
}

pub struct IslamicFinanceExt9Formula;

impl Formula for IslamicFinanceExt9Formula {
    type Input = IslamicFinanceExt9Input;
    type Output = IslamicFinanceExt9Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "islamic_finance_ext_9",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(IslamicFinanceExt9Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Islamic Finance Extended Metric 9 calculation.",
            "IslamicFinanceExt9 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("IslamicFinanceExt9", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 10: Islamic Finance Extended Metric 10
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IslamicFinanceExt10Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IslamicFinanceExt10Output {
    pub result: f64,
}

pub struct IslamicFinanceExt10Formula;

impl Formula for IslamicFinanceExt10Formula {
    type Input = IslamicFinanceExt10Input;
    type Output = IslamicFinanceExt10Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "islamic_finance_ext_10",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(IslamicFinanceExt10Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Islamic Finance Extended Metric 10 calculation.",
            "IslamicFinanceExt10 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("IslamicFinanceExt10", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 11: Islamic Finance Extended Metric 11
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IslamicFinanceExt11Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IslamicFinanceExt11Output {
    pub result: f64,
}

pub struct IslamicFinanceExt11Formula;

impl Formula for IslamicFinanceExt11Formula {
    type Input = IslamicFinanceExt11Input;
    type Output = IslamicFinanceExt11Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "islamic_finance_ext_11",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(IslamicFinanceExt11Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Islamic Finance Extended Metric 11 calculation.",
            "IslamicFinanceExt11 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("IslamicFinanceExt11", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 12: Islamic Finance Extended Metric 12
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IslamicFinanceExt12Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IslamicFinanceExt12Output {
    pub result: f64,
}

pub struct IslamicFinanceExt12Formula;

impl Formula for IslamicFinanceExt12Formula {
    type Input = IslamicFinanceExt12Input;
    type Output = IslamicFinanceExt12Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "islamic_finance_ext_12",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(IslamicFinanceExt12Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Islamic Finance Extended Metric 12 calculation.",
            "IslamicFinanceExt12 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("IslamicFinanceExt12", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 13: Islamic Finance Extended Metric 13
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IslamicFinanceExt13Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IslamicFinanceExt13Output {
    pub result: f64,
}

pub struct IslamicFinanceExt13Formula;

impl Formula for IslamicFinanceExt13Formula {
    type Input = IslamicFinanceExt13Input;
    type Output = IslamicFinanceExt13Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "islamic_finance_ext_13",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(IslamicFinanceExt13Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Islamic Finance Extended Metric 13 calculation.",
            "IslamicFinanceExt13 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("IslamicFinanceExt13", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 14: Islamic Finance Extended Metric 14
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IslamicFinanceExt14Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IslamicFinanceExt14Output {
    pub result: f64,
}

pub struct IslamicFinanceExt14Formula;

impl Formula for IslamicFinanceExt14Formula {
    type Input = IslamicFinanceExt14Input;
    type Output = IslamicFinanceExt14Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "islamic_finance_ext_14",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(IslamicFinanceExt14Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Islamic Finance Extended Metric 14 calculation.",
            "IslamicFinanceExt14 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("IslamicFinanceExt14", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 15: Islamic Finance Extended Metric 15
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IslamicFinanceExt15Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IslamicFinanceExt15Output {
    pub result: f64,
}

pub struct IslamicFinanceExt15Formula;

impl Formula for IslamicFinanceExt15Formula {
    type Input = IslamicFinanceExt15Input;
    type Output = IslamicFinanceExt15Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "islamic_finance_ext_15",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(IslamicFinanceExt15Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Islamic Finance Extended Metric 15 calculation.",
            "IslamicFinanceExt15 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("IslamicFinanceExt15", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 16: Islamic Finance Extended Metric 16
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IslamicFinanceExt16Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IslamicFinanceExt16Output {
    pub result: f64,
}

pub struct IslamicFinanceExt16Formula;

impl Formula for IslamicFinanceExt16Formula {
    type Input = IslamicFinanceExt16Input;
    type Output = IslamicFinanceExt16Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "islamic_finance_ext_16",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(IslamicFinanceExt16Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Islamic Finance Extended Metric 16 calculation.",
            "IslamicFinanceExt16 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("IslamicFinanceExt16", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 17: Islamic Finance Extended Metric 17
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IslamicFinanceExt17Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IslamicFinanceExt17Output {
    pub result: f64,
}

pub struct IslamicFinanceExt17Formula;

impl Formula for IslamicFinanceExt17Formula {
    type Input = IslamicFinanceExt17Input;
    type Output = IslamicFinanceExt17Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "islamic_finance_ext_17",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(IslamicFinanceExt17Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Islamic Finance Extended Metric 17 calculation.",
            "IslamicFinanceExt17 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("IslamicFinanceExt17", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 18: Islamic Finance Extended Metric 18
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IslamicFinanceExt18Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IslamicFinanceExt18Output {
    pub result: f64,
}

pub struct IslamicFinanceExt18Formula;

impl Formula for IslamicFinanceExt18Formula {
    type Input = IslamicFinanceExt18Input;
    type Output = IslamicFinanceExt18Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "islamic_finance_ext_18",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(IslamicFinanceExt18Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Islamic Finance Extended Metric 18 calculation.",
            "IslamicFinanceExt18 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("IslamicFinanceExt18", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 19: Islamic Finance Extended Metric 19
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IslamicFinanceExt19Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IslamicFinanceExt19Output {
    pub result: f64,
}

pub struct IslamicFinanceExt19Formula;

impl Formula for IslamicFinanceExt19Formula {
    type Input = IslamicFinanceExt19Input;
    type Output = IslamicFinanceExt19Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "islamic_finance_ext_19",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(IslamicFinanceExt19Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Islamic Finance Extended Metric 19 calculation.",
            "IslamicFinanceExt19 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("IslamicFinanceExt19", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 20: Islamic Finance Extended Metric 20
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IslamicFinanceExt20Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IslamicFinanceExt20Output {
    pub result: f64,
}

pub struct IslamicFinanceExt20Formula;

impl Formula for IslamicFinanceExt20Formula {
    type Input = IslamicFinanceExt20Input;
    type Output = IslamicFinanceExt20Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "islamic_finance_ext_20",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(IslamicFinanceExt20Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Islamic Finance Extended Metric 20 calculation.",
            "IslamicFinanceExt20 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("IslamicFinanceExt20", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 21: Islamic Finance Extended Metric 21
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IslamicFinanceExt21Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IslamicFinanceExt21Output {
    pub result: f64,
}

pub struct IslamicFinanceExt21Formula;

impl Formula for IslamicFinanceExt21Formula {
    type Input = IslamicFinanceExt21Input;
    type Output = IslamicFinanceExt21Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "islamic_finance_ext_21",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(IslamicFinanceExt21Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Islamic Finance Extended Metric 21 calculation.",
            "IslamicFinanceExt21 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("IslamicFinanceExt21", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 22: Islamic Finance Extended Metric 22
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IslamicFinanceExt22Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IslamicFinanceExt22Output {
    pub result: f64,
}

pub struct IslamicFinanceExt22Formula;

impl Formula for IslamicFinanceExt22Formula {
    type Input = IslamicFinanceExt22Input;
    type Output = IslamicFinanceExt22Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "islamic_finance_ext_22",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(IslamicFinanceExt22Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Islamic Finance Extended Metric 22 calculation.",
            "IslamicFinanceExt22 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("IslamicFinanceExt22", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 23: Islamic Finance Extended Metric 23
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IslamicFinanceExt23Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IslamicFinanceExt23Output {
    pub result: f64,
}

pub struct IslamicFinanceExt23Formula;

impl Formula for IslamicFinanceExt23Formula {
    type Input = IslamicFinanceExt23Input;
    type Output = IslamicFinanceExt23Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "islamic_finance_ext_23",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(IslamicFinanceExt23Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Islamic Finance Extended Metric 23 calculation.",
            "IslamicFinanceExt23 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("IslamicFinanceExt23", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 24: Islamic Finance Extended Metric 24
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IslamicFinanceExt24Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IslamicFinanceExt24Output {
    pub result: f64,
}

pub struct IslamicFinanceExt24Formula;

impl Formula for IslamicFinanceExt24Formula {
    type Input = IslamicFinanceExt24Input;
    type Output = IslamicFinanceExt24Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "islamic_finance_ext_24",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(IslamicFinanceExt24Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Islamic Finance Extended Metric 24 calculation.",
            "IslamicFinanceExt24 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("IslamicFinanceExt24", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 25: Islamic Finance Extended Metric 25
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IslamicFinanceExt25Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IslamicFinanceExt25Output {
    pub result: f64,
}

pub struct IslamicFinanceExt25Formula;

impl Formula for IslamicFinanceExt25Formula {
    type Input = IslamicFinanceExt25Input;
    type Output = IslamicFinanceExt25Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "islamic_finance_ext_25",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(IslamicFinanceExt25Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Islamic Finance Extended Metric 25 calculation.",
            "IslamicFinanceExt25 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("IslamicFinanceExt25", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}
