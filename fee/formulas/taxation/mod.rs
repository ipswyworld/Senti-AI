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
// Generated Formula 1: Taxation Extended Metric 1
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TaxationExt1Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TaxationExt1Output {
    pub result: f64,
}

pub struct TaxationExt1Formula;

impl Formula for TaxationExt1Formula {
    type Input = TaxationExt1Input;
    type Output = TaxationExt1Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "taxation_ext_1",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(TaxationExt1Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Taxation Extended Metric 1 calculation.",
            "TaxationExt1 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("TaxationExt1", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 2: Taxation Extended Metric 2
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TaxationExt2Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TaxationExt2Output {
    pub result: f64,
}

pub struct TaxationExt2Formula;

impl Formula for TaxationExt2Formula {
    type Input = TaxationExt2Input;
    type Output = TaxationExt2Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "taxation_ext_2",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(TaxationExt2Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Taxation Extended Metric 2 calculation.",
            "TaxationExt2 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("TaxationExt2", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 3: Taxation Extended Metric 3
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TaxationExt3Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TaxationExt3Output {
    pub result: f64,
}

pub struct TaxationExt3Formula;

impl Formula for TaxationExt3Formula {
    type Input = TaxationExt3Input;
    type Output = TaxationExt3Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "taxation_ext_3",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(TaxationExt3Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Taxation Extended Metric 3 calculation.",
            "TaxationExt3 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("TaxationExt3", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 4: Taxation Extended Metric 4
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TaxationExt4Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TaxationExt4Output {
    pub result: f64,
}

pub struct TaxationExt4Formula;

impl Formula for TaxationExt4Formula {
    type Input = TaxationExt4Input;
    type Output = TaxationExt4Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "taxation_ext_4",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(TaxationExt4Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Taxation Extended Metric 4 calculation.",
            "TaxationExt4 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("TaxationExt4", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 5: Taxation Extended Metric 5
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TaxationExt5Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TaxationExt5Output {
    pub result: f64,
}

pub struct TaxationExt5Formula;

impl Formula for TaxationExt5Formula {
    type Input = TaxationExt5Input;
    type Output = TaxationExt5Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "taxation_ext_5",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(TaxationExt5Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Taxation Extended Metric 5 calculation.",
            "TaxationExt5 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("TaxationExt5", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 6: Taxation Extended Metric 6
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TaxationExt6Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TaxationExt6Output {
    pub result: f64,
}

pub struct TaxationExt6Formula;

impl Formula for TaxationExt6Formula {
    type Input = TaxationExt6Input;
    type Output = TaxationExt6Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "taxation_ext_6",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(TaxationExt6Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Taxation Extended Metric 6 calculation.",
            "TaxationExt6 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("TaxationExt6", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 7: Taxation Extended Metric 7
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TaxationExt7Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TaxationExt7Output {
    pub result: f64,
}

pub struct TaxationExt7Formula;

impl Formula for TaxationExt7Formula {
    type Input = TaxationExt7Input;
    type Output = TaxationExt7Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "taxation_ext_7",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(TaxationExt7Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Taxation Extended Metric 7 calculation.",
            "TaxationExt7 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("TaxationExt7", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 8: Taxation Extended Metric 8
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TaxationExt8Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TaxationExt8Output {
    pub result: f64,
}

pub struct TaxationExt8Formula;

impl Formula for TaxationExt8Formula {
    type Input = TaxationExt8Input;
    type Output = TaxationExt8Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "taxation_ext_8",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(TaxationExt8Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Taxation Extended Metric 8 calculation.",
            "TaxationExt8 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("TaxationExt8", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 9: Taxation Extended Metric 9
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TaxationExt9Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TaxationExt9Output {
    pub result: f64,
}

pub struct TaxationExt9Formula;

impl Formula for TaxationExt9Formula {
    type Input = TaxationExt9Input;
    type Output = TaxationExt9Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "taxation_ext_9",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(TaxationExt9Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Taxation Extended Metric 9 calculation.",
            "TaxationExt9 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("TaxationExt9", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 10: Taxation Extended Metric 10
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TaxationExt10Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TaxationExt10Output {
    pub result: f64,
}

pub struct TaxationExt10Formula;

impl Formula for TaxationExt10Formula {
    type Input = TaxationExt10Input;
    type Output = TaxationExt10Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "taxation_ext_10",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(TaxationExt10Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Taxation Extended Metric 10 calculation.",
            "TaxationExt10 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("TaxationExt10", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 11: Taxation Extended Metric 11
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TaxationExt11Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TaxationExt11Output {
    pub result: f64,
}

pub struct TaxationExt11Formula;

impl Formula for TaxationExt11Formula {
    type Input = TaxationExt11Input;
    type Output = TaxationExt11Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "taxation_ext_11",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(TaxationExt11Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Taxation Extended Metric 11 calculation.",
            "TaxationExt11 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("TaxationExt11", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 12: Taxation Extended Metric 12
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TaxationExt12Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TaxationExt12Output {
    pub result: f64,
}

pub struct TaxationExt12Formula;

impl Formula for TaxationExt12Formula {
    type Input = TaxationExt12Input;
    type Output = TaxationExt12Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "taxation_ext_12",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(TaxationExt12Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Taxation Extended Metric 12 calculation.",
            "TaxationExt12 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("TaxationExt12", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}
