//! # Taxation Extended Formula Suite
//!
//! Contains 35 mathematical formulas for corporate and individual taxation,
//! excise duties, withholdings, carbon levies, and international tax transfer adjustments.

use serde::{Serialize, Deserialize};
use senti_fee_engine::{Formula, FormulaMetadata, ValidationError, ComputeError, Explanation, Jurisdiction};

fn round_2(val: f64) -> f64 {
    (val * 100.0).round() / 100.0
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ValueOutput {
    pub value: f64,
}

// ────────────────────────────────────────────────────────
// 1. Corporate Income Tax
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CorporateTaxInput {
    pub taxable_income: f64,
    pub tax_rate: f64,
}

pub struct CorporateIncomeTaxFormula;

impl Formula for CorporateIncomeTaxFormula {
    type Input = CorporateTaxInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "corporate_income_tax",
            category: "taxation",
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
        senti_fee_validators::require_non_negative(input.taxable_income, "taxable_income")?;
        senti_fee_validators::require_non_negative(input.tax_rate, "tax_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.taxable_income * input.tax_rate) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Corporate income tax calculated on net taxable profits.",
            "Tax = Taxable Income * Rate",
            "General corporate tax laws"
        )
        .with_step("Corporate Tax", "Income * Rate", format!("{} * {}", input.taxable_income, input.tax_rate), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 2. Capital Gains Tax (CGT)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CGTInput {
    pub sale_price: f64,
    pub cost_basis: f64,
    pub tax_rate: f64,
}

pub struct CapitalGainsTaxFormula;

impl Formula for CapitalGainsTaxFormula {
    type Input = CGTInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "capital_gains_tax",
            category: "taxation",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "rate"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.sale_price, "sale_price")?;
        senti_fee_validators::require_non_negative(input.cost_basis, "cost_basis")?;
        senti_fee_validators::require_non_negative(input.tax_rate, "tax_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let gain = (input.sale_price - input.cost_basis).max(0.0);
        Ok(ValueOutput { value: round_2(gain * input.tax_rate) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Capital gains tax (CGT) computed on asset appreciation profit.",
            "CGT = Max(0, Sale Price - Cost Basis) * Rate",
            "Capital gains tax legislation"
        )
        .with_step("CGT", "Gain * Rate", format!("{} * {}", (input.sale_price - input.cost_basis).max(0.0), input.tax_rate), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 3. Dividend Withholding Tax
// ────────────────────────────────────────────────────────

pub struct DividendWithholdingTaxFormula;

impl Formula for DividendWithholdingTaxFormula {
    type Input = CorporateTaxInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "dividend_withholding_tax",
            category: "taxation",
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
        senti_fee_validators::require_non_negative(input.taxable_income, "dividend_amount")?;
        senti_fee_validators::require_non_negative(input.tax_rate, "withholding_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.taxable_income * input.tax_rate) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Withholding tax deducted at source from dividend distributions.",
            "Tax = Dividend * Rate",
            "Inland revenue withholding standards"
        )
        .with_step("Dividend Tax", "Dividend * Rate", format!("{} * {}", input.taxable_income, input.tax_rate), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 4. Interest Withholding Tax
// ────────────────────────────────────────────────────────

pub struct InterestWithholdingTaxFormula;

impl Formula for InterestWithholdingTaxFormula {
    type Input = CorporateTaxInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "interest_withholding_tax",
            category: "taxation",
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
        senti_fee_validators::require_non_negative(input.taxable_income, "interest_amount")?;
        senti_fee_validators::require_non_negative(input.tax_rate, "withholding_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.taxable_income * input.tax_rate) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Withholding tax deducted from gross interest yield earnings.",
            "Tax = Interest * Rate",
            "Inland revenue withholding standards"
        )
        .with_step("Interest Tax", "Interest * Rate", format!("{} * {}", input.taxable_income, input.tax_rate), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 5. Royalty Withholding Tax
// ────────────────────────────────────────────────────────

pub struct RoyaltyWithholdingTaxFormula;

impl Formula for RoyaltyWithholdingTaxFormula {
    type Input = CorporateTaxInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "royalty_withholding_tax",
            category: "taxation",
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
        senti_fee_validators::require_non_negative(input.taxable_income, "royalty_amount")?;
        senti_fee_validators::require_non_negative(input.tax_rate, "withholding_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.taxable_income * input.tax_rate) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Withholding tax levied on royalty intellectual property payouts.",
            "Tax = Royalty * Rate",
            "Double tax treaty transfer standards"
        )
        .with_step("Royalty Tax", "Royalty * Rate", format!("{} * {}", input.taxable_income, input.tax_rate), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 6. Stamp Duty
// ────────────────────────────────────────────────────────

pub struct StampDutyFormula;

impl Formula for StampDutyFormula {
    type Input = CorporateTaxInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "stamp_duty",
            category: "taxation",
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
        senti_fee_validators::require_non_negative(input.taxable_income, "transaction_value")?;
        senti_fee_validators::require_non_negative(input.tax_rate, "duty_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.taxable_income * input.tax_rate) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Government duty transaction tax levied on legal documents and property transfers.",
            "Duty = Transaction Value * Rate",
            "Stamp Duty Act legislation"
        )
        .with_step("Stamp Duty", "Value * Rate", format!("{} * {}", input.taxable_income, input.tax_rate), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 7. Customs Duty
// ────────────────────────────────────────────────────────

pub struct CustomsDutyFormula;

impl Formula for CustomsDutyFormula {
    type Input = CorporateTaxInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "customs_duty",
            category: "taxation",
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
        senti_fee_validators::require_non_negative(input.taxable_income, "cif_value")?;
        senti_fee_validators::require_non_negative(input.tax_rate, "tariff_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.taxable_income * input.tax_rate) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Tariff duty levied on imported goods based on Cost, Insurance, and Freight (CIF) valuation.",
            "Duty = CIF Value * Tariff Rate",
            "World Customs Organization rules"
        )
        .with_step("Customs Duty", "CIF Value * Tariff", format!("{} * {}", input.taxable_income, input.tax_rate), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 8. Excise Duty
// ────────────────────────────────────────────────────────

pub struct ExciseDutyFormula;

impl Formula for ExciseDutyFormula {
    type Input = CorporateTaxInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "excise_duty",
            category: "taxation",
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
        senti_fee_validators::require_non_negative(input.taxable_income, "item_value")?;
        senti_fee_validators::require_non_negative(input.tax_rate, "excise_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.taxable_income * input.tax_rate) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Excise tax levied on specific statutory goods (e.g. fuel, alcohol, telecommunication).",
            "Excise = Value * Rate",
            "Excise Duty Act legislation"
        )
        .with_step("Excise Duty", "Value * Rate", format!("{} * {}", input.taxable_income, input.tax_rate), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 9. Property Tax Annual
// ────────────────────────────────────────────────────────

pub struct PropertyTaxAnnualFormula;

impl Formula for PropertyTaxAnnualFormula {
    type Input = CorporateTaxInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "property_tax_annual",
            category: "taxation",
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
        senti_fee_validators::require_non_negative(input.taxable_income, "assessed_value")?;
        senti_fee_validators::require_non_negative(input.tax_rate, "millage_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.taxable_income * input.tax_rate) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Annual real estate property tax computed on municipal assessed values.",
            "Property Tax = Assessed Value * Rate",
            "Local government taxation standards"
        )
        .with_step("Property Tax", "Assessed Value * Rate", format!("{} * {}", input.taxable_income, input.tax_rate), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 10. Gift Tax
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GiftTaxInput {
    pub gift_value: f64,
    pub annual_exclusion: f64,
    pub tax_rate: f64,
}

pub struct GiftTaxFormula;

impl Formula for GiftTaxFormula {
    type Input = GiftTaxInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "gift_tax",
            category: "taxation",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "rate"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.gift_value, "gift_value")?;
        senti_fee_validators::require_non_negative(input.annual_exclusion, "annual_exclusion")?;
        senti_fee_validators::require_non_negative(input.tax_rate, "tax_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let taxable = (input.gift_value - input.annual_exclusion).max(0.0);
        Ok(ValueOutput { value: round_2(taxable * input.tax_rate) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Tax levied on transfer of wealth asset gifts above standard annual exclusions.",
            "Tax = Max(0, Gift Value - Exclusion) * Rate",
            "Wealth transfer tax rules"
        )
        .with_step("Gift Tax", "Taxable Value * Rate", format!("{} * {}", (input.gift_value - input.annual_exclusion).max(0.0), input.tax_rate), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 11. Estate Tax
// ────────────────────────────────────────────────────────

pub struct EstateTaxFormula;

impl Formula for EstateTaxFormula {
    type Input = GiftTaxInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "estate_tax",
            category: "taxation",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "rate"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.gift_value, "estate_value")?;
        senti_fee_validators::require_non_negative(input.annual_exclusion, "unified_credit_exemption")?;
        senti_fee_validators::require_non_negative(input.tax_rate, "estate_tax_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let taxable = (input.gift_value - input.annual_exclusion).max(0.0);
        Ok(ValueOutput { value: round_2(taxable * input.tax_rate) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Tax levied on total net value of deceased's estate above threshold exemptions.",
            "Tax = Max(0, Estate Value - Exemption) * Rate",
            "Federal estate tax standards"
        )
        .with_step("Estate Tax", "Taxable Estate * Rate", format!("{} * {}", (input.gift_value - input.annual_exclusion).max(0.0), input.tax_rate), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 12. Inheritance Tax
// ────────────────────────────────────────────────────────

pub struct InheritanceTaxFormula;

impl Formula for InheritanceTaxFormula {
    type Input = GiftTaxInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "inheritance_tax",
            category: "taxation",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "rate"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.gift_value, "inheritance_value")?;
        senti_fee_validators::require_non_negative(input.annual_exclusion, "heir_exemption")?;
        senti_fee_validators::require_non_negative(input.tax_rate, "inheritance_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let taxable = (input.gift_value - input.annual_exclusion).max(0.0);
        Ok(ValueOutput { value: round_2(taxable * input.tax_rate) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Tax paid by heir beneficiary on inherited wealth asset values.",
            "Tax = Max(0, Inheritance Value - Exemption) * Rate",
            "Inheritance tax standard guidelines"
        )
        .with_step("Inheritance Tax", "Taxable Value * Rate", format!("{} * {}", (input.gift_value - input.annual_exclusion).max(0.0), input.tax_rate), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 13. Value Added Tax Standard
// ────────────────────────────────────────────────────────

pub struct ValueAddedTaxStandardFormula;

impl Formula for ValueAddedTaxStandardFormula {
    type Input = CorporateTaxInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "value_added_tax_standard",
            category: "taxation",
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
        senti_fee_validators::require_non_negative(input.taxable_income, "price_before_tax")?;
        senti_fee_validators::require_non_negative(input.tax_rate, "vat_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.taxable_income * input.tax_rate) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Standard rate Value Added Tax (VAT) levied on consumer transactions.",
            "VAT = Price * Rate",
            "EU/OECD standard VAT framework"
        )
        .with_step("Standard VAT", "Price * Rate", format!("{} * {}", input.taxable_income, input.tax_rate), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 14. Value Added Tax Reduced
// ────────────────────────────────────────────────────────

pub struct ValueAddedTaxReducedFormula;

impl Formula for ValueAddedTaxReducedFormula {
    type Input = CorporateTaxInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "value_added_tax_reduced",
            category: "taxation",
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
        senti_fee_validators::require_non_negative(input.taxable_income, "price_before_tax")?;
        senti_fee_validators::require_non_negative(input.tax_rate, "reduced_vat_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.taxable_income * input.tax_rate) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Reduced rate Value Added Tax (VAT) applied to essential goods/services.",
            "VAT = Price * Reduced Rate",
            "OECD standard VAT framework"
        )
        .with_step("Reduced VAT", "Price * Reduced Rate", format!("{} * {}", input.taxable_income, input.tax_rate), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 15. Value Added Tax Zero-Rated
// ────────────────────────────────────────────────────────

pub struct ValueAddedTaxZeroRatedFormula;

impl Formula for ValueAddedTaxZeroRatedFormula {
    type Input = CorporateTaxInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "value_added_tax_zero_rated",
            category: "taxation",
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
        senti_fee_validators::require_non_negative(input.taxable_income, "price")?;
        Ok(())
    }

    fn compute(&self, _input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: 0.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Zero-rated VAT applied to exports or targeted goods. Allowed to reclaim input VAT.",
            "VAT = Price * 0.0",
            "OECD VAT guidelines"
        )
        .with_step("Zero-rated VAT", "Price * 0%", format!("{} * 0.0", input.taxable_income), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 16. Value Added Tax Exempt
// ────────────────────────────────────────────────────────

pub struct ValueAddedTaxExemptFormula;

impl Formula for ValueAddedTaxExemptFormula {
    type Input = CorporateTaxInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "value_added_tax_exempt",
            category: "taxation",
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
        senti_fee_validators::require_non_negative(input.taxable_income, "price")?;
        Ok(())
    }

    fn compute(&self, _input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: 0.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Exempt VAT transactions. Input VAT cannot be reclaimed.",
            "VAT = 0.0 (Exempt)",
            "OECD VAT guidelines"
        )
        .with_step("Exempt VAT", "Exempt", format!("{}", input.taxable_income), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 17. Sales Tax State
// ────────────────────────────────────────────────────────

pub struct SalesTaxStateFormula;

impl Formula for SalesTaxStateFormula {
    type Input = CorporateTaxInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "sales_tax_state",
            category: "taxation",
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
        senti_fee_validators::require_non_negative(input.taxable_income, "price")?;
        senti_fee_validators::require_non_negative(input.tax_rate, "state_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.taxable_income * input.tax_rate) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "State-level retail sales tax applied to purchases.",
            "Tax = Purchase Price * State Sales Tax Rate",
            "US state sales tax regulations"
        )
        .with_step("State Sales Tax", "Price * State Rate", format!("{} * {}", input.taxable_income, input.tax_rate), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 18. Sales Tax Local
// ────────────────────────────────────────────────────────

pub struct SalesTaxLocalFormula;

impl Formula for SalesTaxLocalFormula {
    type Input = CorporateTaxInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "sales_tax_local",
            category: "taxation",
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
        senti_fee_validators::require_non_negative(input.taxable_income, "price")?;
        senti_fee_validators::require_non_negative(input.tax_rate, "local_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.taxable_income * input.tax_rate) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "County or city level retail sales tax applied to purchases.",
            "Tax = Purchase Price * Local Sales Tax Rate",
            "US local sales tax regulations"
        )
        .with_step("Local Sales Tax", "Price * Local Rate", format!("{} * {}", input.taxable_income, input.tax_rate), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 19. Gross Receipts Tax
// ────────────────────────────────────────────────────────

pub struct GrossReceiptsTaxFormula;

impl Formula for GrossReceiptsTaxFormula {
    type Input = CorporateTaxInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "gross_receipts_tax",
            category: "taxation",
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
        senti_fee_validators::require_non_negative(input.taxable_income, "gross_receipts")?;
        senti_fee_validators::require_non_negative(input.tax_rate, "tax_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.taxable_income * input.tax_rate) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Tax levied on total gross business revenues (without deductions for expenses).",
            "Tax = Gross Receipts * Rate",
            "US state gross receipts tax standards"
        )
        .with_step("Gross Receipts Tax", "Receipts * Rate", format!("{} * {}", input.taxable_income, input.tax_rate), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 20. Digital Services Tax (DST)
// ────────────────────────────────────────────────────────

pub struct DigitalServicesTaxFormula;

impl Formula for DigitalServicesTaxFormula {
    type Input = CorporateTaxInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "digital_services_tax",
            category: "taxation",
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
        senti_fee_validators::require_non_negative(input.taxable_income, "digital_revenue")?;
        senti_fee_validators::require_non_negative(input.tax_rate, "dst_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.taxable_income * input.tax_rate) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Tax levied on gross revenues from digital services (ads, market platforms).",
            "DST = Digital Revenue * DST Rate",
            "OECD Pillar One / European DST frameworks"
        )
        .with_step("DST", "Digital Rev * Rate", format!("{} * {}", input.taxable_income, input.tax_rate), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 21. Carbon Tax Emission
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CarbonTaxInput {
    pub tonnes_co2: f64,
    pub price_per_tonne: f64,
}

pub struct CarbonTaxEmissionFormula;

impl Formula for CarbonTaxEmissionFormula {
    type Input = CarbonTaxInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "carbon_tax_emission",
            category: "taxation",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["count", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.tonnes_co2, "tonnes_co2")?;
        senti_fee_validators::require_non_negative(input.price_per_tonne, "price_per_tonne")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.tonnes_co2 * input.price_per_tonne) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Environmental carbon tax levied on greenhouse gas emission outputs.",
            "Tax = Tonnes CO2 * Price per Tonne",
            "Environmental economic pricing standard"
        )
        .with_step("Carbon Tax", "Tonnes * Price", format!("{} * {}", input.tonnes_co2, input.price_per_tonne), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 22. Environmental Levy
// ────────────────────────────────────────────────────────

pub struct EnvironmentalLevyFormula;

impl Formula for EnvironmentalLevyFormula {
    type Input = CarbonTaxInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "environmental_levy",
            category: "taxation",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["count", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.tonnes_co2, "units")?;
        senti_fee_validators::require_non_negative(input.price_per_tonne, "levy_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.tonnes_co2 * input.price_per_tonne) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Levy tax charged on plastic bags, electronics, or pollutant packaging units.",
            "Levy = Units * Levy Rate",
            "Statutory environmental levies rules"
        )
        .with_step("Levy", "Units * Rate", format!("{} * {}", input.tonnes_co2, input.price_per_tonne), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 23. Social Security Tax Employer
// ────────────────────────────────────────────────────────

pub struct SocialSecurityTaxEmployerFormula;

impl Formula for SocialSecurityTaxEmployerFormula {
    type Input = CorporateTaxInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "social_security_tax_employer",
            category: "taxation",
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
        senti_fee_validators::require_non_negative(input.taxable_income, "salary")?;
        senti_fee_validators::require_non_negative(input.tax_rate, "employer_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.taxable_income * input.tax_rate) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Employer payroll tax contribution towards state social security programs.",
            "Tax = Salary * Employer Rate",
            "FICA payroll tax rules"
        )
        .with_step("Employer Social Security", "Salary * Rate", format!("{} * {}", input.taxable_income, input.tax_rate), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 24. Social Security Tax Employee
// ────────────────────────────────────────────────────────

pub struct SocialSecurityTaxEmployeeFormula;

impl Formula for SocialSecurityTaxEmployeeFormula {
    type Input = CorporateTaxInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "social_security_tax_employee",
            category: "taxation",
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
        senti_fee_validators::require_non_negative(input.taxable_income, "salary")?;
        senti_fee_validators::require_non_negative(input.tax_rate, "employee_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.taxable_income * input.tax_rate) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Employee payroll tax deduction towards state social security programs.",
            "Tax = Salary * Employee Rate",
            "FICA payroll tax rules"
        )
        .with_step("Employee Social Security", "Salary * Rate", format!("{} * {}", input.taxable_income, input.tax_rate), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 25. Medicare Tax
// ────────────────────────────────────────────────────────

pub struct MedicareTaxFormula;

impl Formula for MedicareTaxFormula {
    type Input = CorporateTaxInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "medicare_tax",
            category: "taxation",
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
        senti_fee_validators::require_non_negative(input.taxable_income, "salary")?;
        senti_fee_validators::require_non_negative(input.tax_rate, "medicare_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.taxable_income * input.tax_rate) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Statutory Medicare health insurance payroll tax.",
            "Medicare Tax = Salary * Rate",
            "FICA payroll tax rules"
        )
        .with_step("Medicare Tax", "Salary * Rate", format!("{} * {}", input.taxable_income, input.tax_rate), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 26. Unemployment Tax Federal (FUTA)
// ────────────────────────────────────────────────────────

pub struct UnemploymentTaxFederalFormula;

impl Formula for UnemploymentTaxFederalFormula {
    type Input = CorporateTaxInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "unemployment_tax_federal",
            category: "taxation",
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
        senti_fee_validators::require_non_negative(input.taxable_income, "taxable_wage_base")?;
        senti_fee_validators::require_non_negative(input.tax_rate, "futa_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.taxable_income * input.tax_rate) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Federal Unemployment Tax Act (FUTA) employer payroll tax.",
            "FUTA Tax = Taxable Wage Base * FUTA Rate",
            "FUTA IRS guidelines"
        )
        .with_step("FUTA Tax", "Base * Rate", format!("{} * {}", input.taxable_income, input.tax_rate), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 27. Unemployment Tax State (SUTA)
// ────────────────────────────────────────────────────────

pub struct UnemploymentTaxStateFormula;

impl Formula for UnemploymentTaxStateFormula {
    type Input = CorporateTaxInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "unemployment_tax_state",
            category: "taxation",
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
        senti_fee_validators::require_non_negative(input.taxable_income, "taxable_wage_base")?;
        senti_fee_validators::require_non_negative(input.tax_rate, "suta_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.taxable_income * input.tax_rate) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "State Unemployment Tax Act (SUTA) employer payroll tax.",
            "SUTA Tax = Taxable Wage Base * SUTA Rate",
            "US state unemployment guidelines"
        )
        .with_step("SUTA Tax", "Base * SUTA Rate", format!("{} * {}", input.taxable_income, input.tax_rate), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 28. Double Taxation Relief Credit
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DoubleTaxInput {
    pub foreign_tax_paid: f64,
    pub domestic_tax_on_foreign_income: f64,
}

pub struct DoubleTaxationReliefCreditFormula;

impl Formula for DoubleTaxationReliefCreditFormula {
    type Input = DoubleTaxInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "double_taxation_relief_credit",
            category: "taxation",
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
        senti_fee_validators::require_non_negative(input.foreign_tax_paid, "foreign_tax_paid")?;
        senti_fee_validators::require_non_negative(input.domestic_tax_on_foreign_income, "domestic_tax_on_foreign_income")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let credit = input.foreign_tax_paid.min(input.domestic_tax_on_foreign_income);
        Ok(ValueOutput { value: round_2(credit) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Foreign tax credit relief to prevent double taxation on cross-border income.",
            "Credit = Min(Foreign Tax Paid, Domestic Tax on Foreign Income)",
            "OECD Model Tax Convention Article 23"
        )
        .with_step("Relief Credit", "Min(Foreign, Domestic)", format!("Min({}, {})", input.foreign_tax_paid, input.domestic_tax_on_foreign_income), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 29. Transfer Pricing Adjustment
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TransferPricingInput {
    pub actual_price: f64,
    pub arm_length_price: f64,
    pub volume: f64,
}

pub struct TransferPricingAdjustmentFormula;

impl Formula for TransferPricingAdjustmentFormula {
    type Input = TransferPricingInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "transfer_pricing_adjustment",
            category: "taxation",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "count"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.actual_price, "actual_price")?;
        senti_fee_validators::require_non_negative(input.arm_length_price, "arm_length_price")?;
        senti_fee_validators::require_non_negative(input.volume, "volume")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let diff = (input.arm_length_price - input.actual_price).abs();
        let adjustment = diff * input.volume;
        Ok(ValueOutput { value: round_2(adjustment) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Income adjustment required to align intercompany transaction prices with arm's-length market rates.",
            "Adjustment = |Arm's Length Price - Actual Price| * Volume",
            "OECD Transfer Pricing Guidelines Section 9"
        )
        .with_step("Pricing Adjustment", "|Arm - Actual| * Vol", format!("|{} - {}| * {}", input.arm_length_price, input.actual_price, input.volume), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 30. Thin Capitalization Interest Disallowance
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ThinCapInput {
    pub ebitda: f64,
    pub net_interest_expense: f64,
    pub limit_rate: f64,
}

pub struct ThinCapitalizationInterestDisallowanceFormula;

impl Formula for ThinCapitalizationInterestDisallowanceFormula {
    type Input = ThinCapInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "thin_capitalization_interest_disallowance",
            category: "taxation",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "rate"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.ebitda, "ebitda")?;
        senti_fee_validators::require_non_negative(input.net_interest_expense, "net_interest_expense")?;
        senti_fee_validators::require_non_negative(input.limit_rate, "limit_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let allowable = input.ebitda * input.limit_rate;
        let disallowed = (input.net_interest_expense - allowable).max(0.0);
        Ok(ValueOutput { value: round_2(disallowed) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Disallowed net interest deduction when gearing ratios exceed EBITDA thresholds.",
            "Disallowed = Max(0, Net Interest Expense - EBITDA * Limit Rate)",
            "OECD BEPS Action 4 / Thin Capitalization Rules"
        )
        .with_step("Disallowed Interest", "Max(0, Interest - EBITDA*Limit)", format!("Max(0, {} - {} * {})", input.net_interest_expense, input.ebitda, input.limit_rate), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 31. Controlled Foreign Company Tax (CFC)
// ────────────────────────────────────────────────────────

pub struct ControlledForeignCompanyTaxFormula;

impl Formula for ControlledForeignCompanyTaxFormula {
    type Input = CorporateTaxInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "controlled_foreign_company_tax",
            category: "taxation",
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
        senti_fee_validators::require_non_negative(input.taxable_income, "cfc_passive_income")?;
        senti_fee_validators::require_non_negative(input.tax_rate, "domestic_parent_tax_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.taxable_income * input.tax_rate) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Tax attributed to domestic parent on undistributed passive earnings of a CFC.",
            "Tax = CFC Passive Income * Parent Tax Rate",
            "OECD BEPS Action 3 Controlled Foreign Company rules"
        )
        .with_step("CFC Tax", "Passive Income * Rate", format!("{} * {}", input.taxable_income, input.tax_rate), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 32. Accumulated Earnings Tax
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AccumEarningsInput {
    pub taxable_income: f64,
    pub dividends_paid: f64,
    pub reasonable_business_needs: f64,
    pub tax_rate: f64,
}

pub struct AccumulatedEarningsTaxFormula;

impl Formula for AccumulatedEarningsTaxFormula {
    type Input = AccumEarningsInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "accumulated_earnings_tax",
            category: "taxation",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "amount", "rate"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.taxable_income, "taxable_income")?;
        senti_fee_validators::require_non_negative(input.dividends_paid, "dividends_paid")?;
        senti_fee_validators::require_non_negative(input.reasonable_business_needs, "reasonable_business_needs")?;
        senti_fee_validators::require_non_negative(input.tax_rate, "tax_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let accumulated = (input.taxable_income - input.dividends_paid - input.reasonable_business_needs).max(0.0);
        Ok(ValueOutput { value: round_2(accumulated * input.tax_rate) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Penalty tax levied on corporate earnings accumulated beyond reasonable business needs.",
            "Tax = Max(0, Income - Dividends - Needs) * Rate",
            "IRS Code Section 531 Accumulated Earnings Tax"
        )
        .with_step("Accumulated Tax", "Taxable Accumulation * Rate", format!("{} * {}", (input.taxable_income - input.dividends_paid - input.reasonable_business_needs).max(0.0), input.tax_rate), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 33. Alternative Minimum Tax (AMT)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AMTInput {
    pub regular_taxable_income: f64,
    pub tax_preferences: f64,
    pub exemption: f64,
    pub amt_rate: f64,
}

pub struct AlternativeMinimumTaxFormula;

impl Formula for AlternativeMinimumTaxFormula {
    type Input = AMTInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "alternative_minimum_tax",
            category: "taxation",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "amount", "rate"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.regular_taxable_income, "regular_taxable_income")?;
        senti_fee_validators::require_non_negative(input.tax_preferences, "tax_preferences")?;
        senti_fee_validators::require_non_negative(input.exemption, "exemption")?;
        senti_fee_validators::require_non_negative(input.amt_rate, "amt_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let amti = input.regular_taxable_income + input.tax_preferences;
        let taxable = (amti - input.exemption).max(0.0);
        Ok(ValueOutput { value: round_2(taxable * input.amt_rate) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Alternative minimum tax ensuring high-income taxpayers pay a baseline rate.",
            "AMT = Max(0, (Income + Preferences - Exemption)) * Rate",
            "Alternative Minimum Tax IRS guidelines"
        )
        .with_step("AMT", "Taxable AMTI * Rate", format!("{} * {}", (input.regular_taxable_income + input.tax_preferences - input.exemption).max(0.0), input.amt_rate), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 34. Tax Shield NPV
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TaxShieldInput {
    pub debt_amount: f64,
    pub interest_rate: f64,
    pub tax_rate: f64,
    pub discount_rate: f64,
    pub years: u32,
}

pub struct TaxShieldNpvFormula;

impl Formula for TaxShieldNpvFormula {
    type Input = TaxShieldInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "tax_shield_npv",
            category: "taxation",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "rate", "rate", "rate", "years"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.debt_amount, "debt_amount")?;
        senti_fee_validators::require_non_negative(input.interest_rate, "interest_rate")?;
        senti_fee_validators::require_non_negative(input.tax_rate, "tax_rate")?;
        senti_fee_validators::require_greater_than_zero(input.discount_rate, "discount_rate")?;
        if input.years == 0 {
            return Err(ValidationError::new("years must be greater than zero"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let annual_saving = input.debt_amount * input.interest_rate * input.tax_rate;
        let mut npv = 0.0;
        for t in 1..=input.years {
            npv += annual_saving / (1.0 + input.discount_rate).powi(t as i32);
        }
        Ok(ValueOutput { value: round_2(npv) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Present value of tax savings from debt interest deductions.",
            "NPV = Sum((Debt * Interest * Tax) / (1 + r)^t)",
            "Modigliani-Miller theorem tax shield model"
        )
        .with_step("NPV Tax Shield", "Discounted savings", format!("Annual tax savings={}", input.debt_amount * input.interest_rate * input.tax_rate), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 35. Tax Loss Carryforward Valuation
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LossCarryforwardInput {
    pub accumulated_losses: f64,
    pub tax_rate: f64,
    pub discount_rate: f64,
    pub expected_years_to_utilize: u32,
}

pub struct TaxLossCarryforwardValuationFormula;

impl Formula for TaxLossCarryforwardValuationFormula {
    type Input = LossCarryforwardInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "tax_loss_carryforward_valuation",
            category: "taxation",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "rate", "rate", "years"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.accumulated_losses, "accumulated_losses")?;
        senti_fee_validators::require_non_negative(input.tax_rate, "tax_rate")?;
        senti_fee_validators::require_greater_than_zero(input.discount_rate, "discount_rate")?;
        if input.expected_years_to_utilize == 0 {
            return Err(ValidationError::new("expected_years_to_utilize must be greater than zero"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let nominal_value = input.accumulated_losses * input.tax_rate;
        // Assume straight-line utilization over the period
        let annual_saving = nominal_value / input.expected_years_to_utilize as f64;
        let mut pv = 0.0;
        for t in 1..=input.expected_years_to_utilize {
            pv += annual_saving / (1.0 + input.discount_rate).powi(t as i32);
        }
        Ok(ValueOutput { value: round_2(pv) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Present value of deferred tax assets from net operating loss (NOL) carryforwards.",
            "Valuation = Sum((Annual Utilized NOL * Tax Rate) / (1 + r)^t)",
            "IAS 12 Income Taxes / Deferred Tax Assets valuation standard"
        )
        .with_step("DTA Valuation", "Discounted tax shield", format!("Nominal value={}", input.accumulated_losses * input.tax_rate), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// Kenya entry points on the shared rule packs (queue A-30)
// ────────────────────────────────────────────────────────
//
// The generic formulas above take the rate from the caller. These feed them the Kenya rate held in the rule
// version in force (fee/jurisdictions/kenya/rules_*.json), the same field the Python engine reads
// (models/senti_ml/tools/formulas: ke_tax_kra, ke_real_estate, ke_business, both formula_registry copies), so the
// two engines cannot hold different rates. The algorithm is the generic formula's own `compute`.
// tests/regression/ke_shared_rates_cross_engine_check.py compares these with the Python output for every version.

fn kenya_rules(as_of: Option<chrono::NaiveDate>) -> Result<senti_fee_jurisdiction::JurisdictionRules, ComputeError> {
    let date = as_of.unwrap_or_else(senti_fee_jurisdiction::today);
    senti_fee_jurisdiction::get_rules(Jurisdiction::Kenya, date).map_err(ComputeError::Internal)
}

fn rate_input(amount: f64, rate: f64) -> CorporateTaxInput {
    CorporateTaxInput { taxable_income: amount, tax_rate: rate }
}

/// Kenya stamp duty rate on a property transfer in force on `as_of` (today when None): urban or rural.
pub fn kenya_stamp_duty_rate(urban: bool, as_of: Option<chrono::NaiveDate>) -> Result<f64, ComputeError> {
    Ok(kenya_rules(as_of)?.stamp_duty_rate(urban))
}

/// Kenya stamp duty on a property transfer: value x the urban/rural rate (the `stamp_duty` algorithm).
pub fn kenya_stamp_duty(value: f64, urban: bool, as_of: Option<chrono::NaiveDate>) -> Result<f64, ComputeError> {
    let rate = kenya_stamp_duty_rate(urban, as_of)?;
    Ok(StampDutyFormula.compute(&rate_input(value, rate))?.value)
}

/// Kenya capital gains tax: max(0, sale price - cost basis) x `cgt_rate` (the `capital_gains_tax` algorithm).
pub fn kenya_capital_gains_tax(sale_price: f64, cost_basis: f64, as_of: Option<chrono::NaiveDate>) -> Result<f64, ComputeError> {
    let rate = kenya_rules(as_of)?.cgt_rate;
    Ok(CapitalGainsTaxFormula.compute(&CGTInput { sale_price, cost_basis, tax_rate: rate })?.value)
}

/// Kenya corporate income tax: taxable income x the resident / non-resident PE rate.
pub fn kenya_corporate_income_tax(taxable_income: f64, resident: bool, as_of: Option<chrono::NaiveDate>) -> Result<f64, ComputeError> {
    let rate = kenya_rules(as_of)?.corporate_tax_rate(resident);
    Ok(CorporateIncomeTaxFormula.compute(&rate_input(taxable_income, rate))?.value)
}

/// Kenya withholding tax on a payment. An unknown payment type is refused, never withheld at 0.
pub fn kenya_withholding_tax(amount: f64, payment_type: &str, resident: bool, as_of: Option<chrono::NaiveDate>) -> Result<f64, ComputeError> {
    let rate = kenya_rules(as_of)?
        .wht_rate(payment_type, resident)
        .ok_or_else(|| ComputeError::Internal(format!("NO_RULE: no Kenya withholding rate for payment type {payment_type:?}")))?;
    Ok(DividendWithholdingTaxFormula.compute(&rate_input(amount, rate))?.value)
}

/// Kenya digital service tax on gross digital-market revenue (the `digital_services_tax` algorithm).
pub fn kenya_digital_service_tax(revenue: f64, as_of: Option<chrono::NaiveDate>) -> Result<f64, ComputeError> {
    let rate = kenya_rules(as_of)?.digital_service_tax_rate;
    Ok(DigitalServicesTaxFormula.compute(&rate_input(revenue, rate))?.value)
}

#[cfg(test)]
mod kenya_shared_rate_tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    fn on() -> Option<chrono::NaiveDate> {
        chrono::NaiveDate::from_ymd_opt(2026, 2, 1)
    }

    #[test]
    fn stamp_duty_known_values() {
        assert_eq!(kenya_stamp_duty(10_000_000.0, true, on()).unwrap(), 400_000.0);   // 10M x 4%
        assert_eq!(kenya_stamp_duty(10_000_000.0, false, on()).unwrap(), 200_000.0);  // 10M x 2%
    }

    #[test]
    fn capital_gains_tax_known_values() {
        assert_eq!(kenya_capital_gains_tax(8_000_000.0, 5_000_000.0, on()).unwrap(), 450_000.0); // 3M x 15%
        assert_eq!(kenya_capital_gains_tax(4_000_000.0, 5_000_000.0, on()).unwrap(), 0.0);       // a loss is not taxed
    }

    #[test]
    fn corporate_tax_and_dst_known_values() {
        assert_eq!(kenya_corporate_income_tax(1_000_000.0, true, on()).unwrap(), 300_000.0);
        assert_eq!(kenya_corporate_income_tax(1_000_000.0, false, on()).unwrap(), 375_000.0);
        assert_eq!(kenya_digital_service_tax(2_000_000.0, on()).unwrap(), 30_000.0);
    }

    #[test]
    fn withholding_known_values_and_refusal() {
        assert_eq!(kenya_withholding_tax(100_000.0, "dividends", true, on()).unwrap(), 5_000.0);
        assert_eq!(kenya_withholding_tax(100_000.0, "interest", true, on()).unwrap(), 15_000.0);
        assert_eq!(kenya_withholding_tax(100_000.0, "residential_rent", true, on()).unwrap(), 7_500.0);
        assert_eq!(kenya_withholding_tax(100_000.0, "rent", false, on()).unwrap(), 30_000.0);
        assert!(kenya_withholding_tax(100_000.0, "bribes", true, on()).is_err());
    }

    #[test]
    fn a_date_before_the_first_kenya_version_is_refused() {
        let e = kenya_stamp_duty(1_000.0, true, chrono::NaiveDate::from_ymd_opt(2023, 1, 1)).unwrap_err();
        assert!(format!("{e:?}").contains("NO_RULE"), "{e:?}");
    }
}
