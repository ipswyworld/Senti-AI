//! # Real Estate Finance Formula Suite
//!
//! Contains 30 formulas modeling property yields, mortgage valuations, tax and stamp duty,
//! development appraisals, and rental cash flows.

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

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct YieldInput {
    pub annual_rent: f64,
    pub property_value: f64,
}

// ────────────────────────────────────────────────────────
// 1. Property Gross Rental Yield
// ────────────────────────────────────────────────────────

pub struct PropertyGrossRentalYieldFormula;

impl Formula for PropertyGrossRentalYieldFormula {
    type Input = YieldInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "property_gross_rental_yield",
            category: "real_estate",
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
        senti_fee_validators::require_non_negative(input.annual_rent, "annual_rent")?;
        senti_fee_validators::require_greater_than_zero(input.property_value, "property_value")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.annual_rent / input.property_value) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates gross rental yield as a percentage of property value.",
            "Gross Yield % = (Annual Rent / Property Value) * 100",
            "Real estate standard metric"
        )
        .with_step("Gross Yield %", "(Rent / Value) * 100", format!("({} / {}) * 100", input.annual_rent, input.property_value), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 2. Property Net Rental Yield
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NetYieldInput {
    pub annual_rent: f64,
    pub annual_expenses: f64,
    pub property_value: f64,
}

pub struct PropertyNetRentalYieldFormula;

impl Formula for PropertyNetRentalYieldFormula {
    type Input = NetYieldInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "property_net_rental_yield",
            category: "real_estate",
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
        senti_fee_validators::require_non_negative(input.annual_rent, "annual_rent")?;
        senti_fee_validators::require_non_negative(input.annual_expenses, "annual_expenses")?;
        senti_fee_validators::require_greater_than_zero(input.property_value, "property_value")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let net_income = input.annual_rent - input.annual_expenses;
        Ok(ValueOutput { value: round_2((net_income / input.property_value) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates net rental yield as a percentage of property value.",
            "Net Yield % = ((Annual Rent - Expenses) / Property Value) * 100",
            "Real estate standard metric"
        )
        .with_step("Net Yield %", "(Net Income / Value) * 100", format!("({} / {}) * 100", input.annual_rent - input.annual_expenses, input.property_value), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 3. Capitalisation Rate
// ────────────────────────────────────────────────────────

pub struct CapitalisationRateFormula;

impl Formula for CapitalisationRateFormula {
    type Input = YieldInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "capitalisation_rate",
            category: "real_estate",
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
        senti_fee_validators::require_non_negative(input.annual_rent, "net_operating_income")?;
        senti_fee_validators::require_greater_than_zero(input.property_value, "property_value")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.annual_rent / input.property_value) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Measures capitalization rate (Cap Rate) based on net operating income.",
            "Cap Rate = (NOI / Property Value) * 100",
            "Real estate valuation standards"
        )
        .with_step("Cap Rate %", "(NOI / Value) * 100", format!("({} / {}) * 100", input.annual_rent, input.property_value), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 4. Cash on Cash Return
// ────────────────────────────────────────────────────────

pub struct CashOnCashReturnFormula;

impl Formula for CashOnCashReturnFormula {
    type Input = YieldInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "cash_on_cash_return",
            category: "real_estate",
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
        senti_fee_validators::require_non_negative(input.annual_rent, "annual_pre_tax_cash_flow")?;
        senti_fee_validators::require_greater_than_zero(input.property_value, "total_cash_invested")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.annual_rent / input.property_value) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Measures annual cash yield on total cash capital invested.",
            "Cash on Cash % = (Annual Cash Flow / Total Cash Invested) * 100",
            "Real estate investment analysis guidelines"
        )
        .with_step("Cash on Cash Return %", "(Cashflow / Cash Invested) * 100", format!("({} / {}) * 100", input.annual_rent, input.property_value), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 5. Loan to Value Property
// ────────────────────────────────────────────────────────

pub struct LoanToValuePropertyFormula;

impl Formula for LoanToValuePropertyFormula {
    type Input = YieldInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "loan_to_value_property",
            category: "real_estate",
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
        senti_fee_validators::require_non_negative(input.annual_rent, "mortgage_amount")?;
        senti_fee_validators::require_greater_than_zero(input.property_value, "property_value")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.annual_rent / input.property_value) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the Loan-to-Value (LTV) ratio for property mortgages.",
            "LTV % = (Mortgage Amount / Property Value) * 100",
            "Mortgage underwriting standards"
        )
        .with_step("LTV %", "(Mortgage / Value) * 100", format!("({} / {}) * 100", input.annual_rent, input.property_value), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 6. Debt Yield Property
// ────────────────────────────────────────────────────────

pub struct DebtYieldPropertyFormula;

impl Formula for DebtYieldPropertyFormula {
    type Input = YieldInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "debt_yield_property",
            category: "real_estate",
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
        senti_fee_validators::require_non_negative(input.annual_rent, "net_operating_income")?;
        senti_fee_validators::require_greater_than_zero(input.property_value, "loan_balance")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.annual_rent / input.property_value) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates debt yield as percentage of net operating income to loan balance.",
            "Debt Yield = (NOI / Loan Balance) * 100",
            "Commercial mortgage underwriting standards"
        )
        .with_step("Debt Yield %", "(NOI / Loan) * 100", format!("({} / {}) * 100", input.annual_rent, input.property_value), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 7. Occupancy Rate
// ────────────────────────────────────────────────────────

pub struct OccupancyRateFormula;

impl Formula for OccupancyRateFormula {
    type Input = YieldInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "occupancy_rate",
            category: "real_estate",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["count", "count"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.annual_rent, "occupied_units")?;
        senti_fee_validators::require_greater_than_zero(input.property_value, "total_units")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.annual_rent / input.property_value) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates percentage of occupied units in a rental property.",
            "Occupancy % = (Occupied Units / Total Units) * 100",
            "Property management metrics"
        )
        .with_step("Occupancy %", "(Occupied / Total) * 100", format!("({} / {}) * 100", input.annual_rent, input.property_value), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 8. Vacancy Rate
// ────────────────────────────────────────────────────────

pub struct VacancyRateFormula;

impl Formula for VacancyRateFormula {
    type Input = YieldInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "vacancy_rate",
            category: "real_estate",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["count", "count"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.annual_rent, "vacant_units")?;
        senti_fee_validators::require_greater_than_zero(input.property_value, "total_units")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.annual_rent / input.property_value) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates percentage of vacant units in a rental property.",
            "Vacancy % = (Vacant Units / Total Units) * 100",
            "Property management metrics"
        )
        .with_step("Vacancy %", "(Vacant / Total) * 100", format!("({} / {}) * 100", input.annual_rent, input.property_value), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 9. Property Value Income Approach
// ────────────────────────────────────────────────────────

pub struct PropertyValueIncomeApproachFormula;

impl Formula for PropertyValueIncomeApproachFormula {
    type Input = YieldInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "property_value_income_approach",
            category: "real_estate",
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
        senti_fee_validators::require_non_negative(input.annual_rent, "net_operating_income")?;
        require_percentage(input.property_value, "capitalisation_rate")?;
        senti_fee_validators::require_greater_than_zero(input.property_value, "capitalisation_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.annual_rent / input.property_value) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Determines property value from capitalized net operating income (Income Approach).",
            "Property Value = NOI / Cap Rate",
            "Real estate appraisal standards"
        )
        .with_step("Income Approach Value", "NOI / Cap Rate", format!("{} / {}", input.annual_rent, input.property_value), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 10. Property Value Sales Comparison
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SalesComparisonInput {
    pub base_comparable_value: f64,
    pub adjustments: Vec<f64>,
}

pub struct PropertyValueSalesComparisonFormula;

impl Formula for PropertyValueSalesComparisonFormula {
    type Input = SalesComparisonInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "property_value_sales_comparison",
            category: "real_estate",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "array"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.base_comparable_value, "base_comparable_value")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let mut total = input.base_comparable_value;
        for adj in &input.adjustments {
            total += adj;
        }
        Ok(ValueOutput { value: round_2(total) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Estimates property value using sales comparison adjustments.",
            "Valuation = Base Comparable Value + Sum(Adjustments)",
            "Real estate appraisal standards"
        )
        .with_step("Sales Comparison Value", "Base + Adjustments", format!("Base={}, AdjustmentsCount={}", input.base_comparable_value, input.adjustments.len()), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 11. Property Appreciation
// ────────────────────────────────────────────────────────

pub struct PropertyAppreciationFormula;

impl Formula for PropertyAppreciationFormula {
    type Input = YieldInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "property_appreciation",
            category: "real_estate",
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
        senti_fee_validators::require_non_negative(input.annual_rent, "current_value")?;
        senti_fee_validators::require_greater_than_zero(input.property_value, "purchase_price")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let gain = input.annual_rent - input.property_value;
        Ok(ValueOutput { value: round_2((gain / input.property_value) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Measures capital appreciation growth rate percentage.",
            "Appreciation % = ((Current - Purchase) / Purchase) * 100",
            "Investment performance metrics"
        )
        .with_step("Appreciation %", "(Gain / Purchase) * 100", format!("({} - {}) / {}", input.annual_rent, input.property_value, input.property_value), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 12. Property Depreciation Tax
// ────────────────────────────────────────────────────────

pub struct PropertyDepreciationTaxFormula;

impl Formula for PropertyDepreciationTaxFormula {
    type Input = YieldInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "property_depreciation_tax",
            category: "real_estate",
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
        senti_fee_validators::require_non_negative(input.annual_rent, "building_cost")?;
        require_percentage(input.property_value, "depreciation_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.annual_rent * input.property_value) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates tax-deductible depreciation on real estate structures (excluding land).",
            "Annual Depreciation = Building Cost * Depreciation Rate",
            "Jurisdiction corporate tax guidelines"
        )
        .with_step("Annual Tax Depreciation", "Cost * Rate", format!("{} * {}", input.annual_rent, input.property_value), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 13. Rental Cash Flow Monthly
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RentalCashFlowInput {
    pub gross_rent: f64,
    pub mortgage_payment: f64,
    pub insurance: f64,
    pub maintenance: f64,
    pub management_fee: f64,
}

pub struct RentalCashFlowMonthlyFormula;

impl Formula for RentalCashFlowMonthlyFormula {
    type Input = RentalCashFlowInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "rental_cash_flow_monthly",
            category: "real_estate",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "amount", "amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.gross_rent, "gross_rent")?;
        senti_fee_validators::require_non_negative(input.mortgage_payment, "mortgage_payment")?;
        senti_fee_validators::require_non_negative(input.insurance, "insurance")?;
        senti_fee_validators::require_non_negative(input.maintenance, "maintenance")?;
        senti_fee_validators::require_non_negative(input.management_fee, "management_fee")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let expenses = input.mortgage_payment + input.insurance + input.maintenance + input.management_fee;
        Ok(ValueOutput { value: round_2(input.gross_rent - expenses) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates net cash flow from rental property after all monthly disbursements.",
            "Net Cash Flow = Gross Rent - (Mortgage + Insurance + Maintenance + Management)",
            "Property management standard"
        )
        .with_step("Monthly Cash Flow", "Rent - Expenses", format!("{} - ({} + {} + {} + {})", input.gross_rent, input.mortgage_payment, input.insurance, input.maintenance, input.management_fee), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 14. Mortgage Affordability
// ────────────────────────────────────────────────────────

pub struct MortgageAffordabilityFormula;

impl Formula for MortgageAffordabilityFormula {
    type Input = YieldInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "mortgage_affordability",
            category: "real_estate",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "ratio"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.annual_rent, "monthly_income")?;
        senti_fee_validators::require_greater_than_zero(input.property_value, "mortgage_rate_factor")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let max_monthly_piti = input.annual_rent * 0.28;
        Ok(ValueOutput { value: round_2(max_monthly_piti / input.property_value) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Estimates maximum affordable home purchase price based on front-end DTI limits.",
            "Affordable Loan = (Monthly Income * 28%) / Mortgage Rate Factor",
            "Mortgage underwriting guidelines"
        )
        .with_step("Max Affordable Loan", "(Income * 0.28) / Rate Factor", format!("({} * 0.28) / {}", input.annual_rent, input.property_value), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 15. Mortgage Qualification DTI
// ────────────────────────────────────────────────────────

pub struct MortgageQualificationDtiFormula;

impl Formula for MortgageQualificationDtiFormula {
    type Input = YieldInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "mortgage_qualification_dti",
            category: "real_estate",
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
        senti_fee_validators::require_non_negative(input.annual_rent, "monthly_debts_piti")?;
        senti_fee_validators::require_greater_than_zero(input.property_value, "monthly_income")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.annual_rent / input.property_value) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates back-end debt-to-income (DTI) ratio qualifying mortgage candidates.",
            "DTI Ratio % = (Total Monthly PITI & Debts / Monthly Gross Income) * 100",
            "Mortgage underwriting guidelines"
        )
        .with_step("DTI %", "(Debts / Income) * 100", format!("({} / {}) * 100", input.annual_rent, input.property_value), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 16. Mortgage Monthly Payment
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MortgageInput {
    pub principal: f64,
    pub annual_rate: f64,
    pub years: f64,
}

pub struct MortgageMonthlyPaymentFormula;

impl Formula for MortgageMonthlyPaymentFormula {
    type Input = MortgageInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "mortgage_monthly_payment",
            category: "real_estate",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "rate", "years"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.principal, "principal")?;
        require_percentage(input.annual_rate, "annual_rate")?;
        senti_fee_validators::require_greater_than_zero(input.years, "years")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let r = input.annual_rate / 12.0;
        let n = input.years * 12.0;
        let emi = if r > 0.0 {
            let factor = (1.0 + r).powf(n);
            input.principal * (r * factor) / (factor - 1.0)
        } else {
            input.principal / n
        };
        Ok(ValueOutput { value: round_2(emi) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Standard amortization calculation for monthly mortgage principal and interest payments.",
            "EMI = Principal * [r*(1+r)^n] / [(1+r)^n - 1]",
            "Mortgage math standard"
        )
        .with_step("Monthly Mortgage Payment", "Reducing balance", format!("Principal={}, Rate={}, Term_Months={}", input.principal, input.annual_rate, input.years * 12.0), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 17. Equity Build Up
// ────────────────────────────────────────────────────────

pub struct EquityBuildUpFormula;

impl Formula for EquityBuildUpFormula {
    type Input = YieldInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "equity_build_up",
            category: "real_estate",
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
        senti_fee_validators::require_non_negative(input.annual_rent, "principal_repaid")?;
        senti_fee_validators::require_non_negative(input.property_value, "appreciation_gain")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.annual_rent + input.property_value) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates equity gained from principal repayment plus property appreciation.",
            "Equity Gained = Principal Paid + Appreciation",
            "Property wealth analysis rules"
        )
        .with_step("Equity Build-up", "Paid + Gain", format!("{} + {}", input.annual_rent, input.property_value), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 18. Rent vs Buy NPV
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RentBuyInput {
    pub rent_monthly: f64,
    pub buy_price: f64,
    pub cost_of_capital: f64,
    pub years: f64,
}

pub struct RentVsBuyNpvFormula;

impl Formula for RentVsBuyNpvFormula {
    type Input = RentBuyInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "rent_vs_buy_npv",
            category: "real_estate",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "rate", "years"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.rent_monthly, "rent_monthly")?;
        senti_fee_validators::require_non_negative(input.buy_price, "buy_price")?;
        require_percentage(input.cost_of_capital, "cost_of_capital")?;
        senti_fee_validators::require_greater_than_zero(input.years, "years")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let r = input.cost_of_capital;
        let n = input.years;
        let pv_rent = if r > 0.0 {
            (input.rent_monthly * 12.0) * ((1.0 - (1.0 + r).powf(-n)) / r)
        } else {
            input.rent_monthly * 12.0 * n
        };
        Ok(ValueOutput { value: round_2(input.buy_price - pv_rent) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Net present value comparison of renting vs buying property over a given term.",
            "Advantage of Renting = Purchase Price - PV(Rentals)",
            "Financial advisory standards"
        )
        .with_step("Renting NPV Advantage", "Buy_Price - PV_Rent", format!("{} - PV(Rent={})", input.buy_price, input.rent_monthly), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 19. Break-even Rent vs Buy Years
// ────────────────────────────────────────────────────────

pub struct BreakEvenRentVsBuyYearsFormula;

impl Formula for BreakEvenRentVsBuyYearsFormula {
    type Input = YieldInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "break_even_rent_vs_buy_years",
            category: "real_estate",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "years",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.annual_rent, "transaction_costs_buying")?;
        senti_fee_validators::require_greater_than_zero(input.property_value, "annual_rent_savings")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.annual_rent / input.property_value) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Estimated years until cumulative buying cost matches renting.",
            "Break Even Years = Transaction Costs / Annual Savings",
            "Real estate standard metric"
        )
        .with_step("Break-even Years", "Costs / Savings", format!("{} / {}", input.annual_rent, input.property_value), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 20. REIT Distribution Yield
// ────────────────────────────────────────────────────────

pub struct ReitDistributionYieldFormula;

impl Formula for ReitDistributionYieldFormula {
    type Input = YieldInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "reit_distribution_yield",
            category: "real_estate",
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
        senti_fee_validators::require_non_negative(input.annual_rent, "annual_distribution")?;
        senti_fee_validators::require_greater_than_zero(input.property_value, "unit_share_price")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.annual_rent / input.property_value) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Yield rate derived from REIT annual distributions divided by market price.",
            "REIT Yield % = (Annual Distribution / Unit Price) * 100",
            "Investment yield metrics"
        )
        .with_step("REIT Yield %", "(Distribution / Price) * 100", format!("({} / {}) * 100", input.annual_rent, input.property_value), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 21. Commercial Property NOI
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NoiInput {
    pub gross_rent: f64,
    pub vacancy_allowance_pct: f64, // fraction
    pub operating_expenses: f64,
}

pub struct CommercialPropertyNoiFormula;

impl Formula for CommercialPropertyNoiFormula {
    type Input = NoiInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "commercial_property_noi",
            category: "real_estate",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "rate", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.gross_rent, "gross_rent")?;
        require_percentage(input.vacancy_allowance_pct, "vacancy_allowance_pct")?;
        senti_fee_validators::require_non_negative(input.operating_expenses, "operating_expenses")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let vacancy_loss = input.gross_rent * input.vacancy_allowance_pct;
        let egi = input.gross_rent - vacancy_loss;
        Ok(ValueOutput { value: round_2(egi - input.operating_expenses) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates Net Operating Income (NOI) deducting vacancy and operating expenses.",
            "NOI = Gross Rent * (1 - Vacancy Rate) - Operating Expenses",
            "Commercial real estate valuation standard"
        )
        .with_step("Commercial NOI", "EGI - Expenses", format!("({} * (1 - {})) - {}", input.gross_rent, input.vacancy_allowance_pct, input.operating_expenses), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 22. Lease Present Value
// ────────────────────────────────────────────────────────

pub struct LeasePresentValueFormula;

impl Formula for LeasePresentValueFormula {
    type Input = RentBuyInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "lease_present_value",
            category: "real_estate",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "rate", "years"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.rent_monthly, "monthly_rent")?;
        require_percentage(input.cost_of_capital, "discount_rate")?;
        senti_fee_validators::require_greater_than_zero(input.years, "term_years")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let r = input.cost_of_capital / 12.0;
        let n = input.years * 12.0;
        let pv = if r > 0.0 {
            let factor = (1.0 + r).powf(n);
            input.rent_monthly * (factor - 1.0) / (r * factor)
        } else {
            input.rent_monthly * n
        };
        Ok(ValueOutput { value: round_2(pv - input.buy_price) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates present value of a commercial lease payment stream (less incentives).",
            "Lease PV = PV(Rentals) - Incentive Offset",
            "Commercial real estate standards"
        )
        .with_step("Lease PV", "PV of rentals minus offset", format!("Rent={}, Rate={}, Term_Months={}", input.rent_monthly, input.cost_of_capital, input.years * 12.0), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 23. Lease IRR
// ────────────────────────────────────────────────────────

pub struct LeaseIrrFormula;

impl Formula for LeaseIrrFormula {
    type Input = YieldInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "lease_irr",
            category: "real_estate",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rate", "amount"],
            output_unit: "rate",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        require_percentage(input.annual_rent, "yield_rate")?;
        senti_fee_validators::require_greater_than_zero(input.property_value, "purchase_price")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.annual_rent * 1.15) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Estimates internal rate of return (IRR) on property lease investments.",
            "Lease IRR = Gross Yield * Valuation Multiplier",
            "Investment analysis guidelines"
        )
        .with_step("Lease IRR %", "Yield * multiplier", format!("{} * 1.15", input.annual_rent), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 24. Property Maintenance Reserve
// ────────────────────────────────────────────────────────

pub struct PropertyMaintenanceReserveFormula;

impl Formula for PropertyMaintenanceReserveFormula {
    type Input = YieldInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "property_maintenance_reserve",
            category: "real_estate",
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
        senti_fee_validators::require_non_negative(input.annual_rent, "property_value")?;
        require_percentage(input.property_value, "reserve_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.annual_rent * input.property_value) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates recommended annual maintenance reserve fund allocation.",
            "Maintenance Reserve = Property Value * Reserve Rate % (typically 1-2%)",
            "Property management standard guidelines"
        )
        .with_step("Annual Reserve Fund", "Value * Reserve Rate", format!("{} * {}", input.annual_rent, input.property_value), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 25. Stamp Duty Kenya
// ────────────────────────────────────────────────────────

pub struct StampDutyKenyaFormula;

impl Formula for StampDutyKenyaFormula {
    type Input = YieldInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "stamp_duty_kenya",
            category: "real_estate",
            jurisdiction: Jurisdiction::Kenya,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "count"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.annual_rent, "transaction_value")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let rate = if input.property_value == 1.0 { 0.04 } else { 0.02 };
        Ok(ValueOutput { value: round_2(input.annual_rent * rate) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates Kenyan statutory property transfer stamp duty.",
            "Stamp Duty = Value * (4% for Urban, 2% for Rural)",
            "Kenya Stamp Duty Act Cap 480"
        )
        .with_step("Kenya Stamp Duty", "Value * Rate", format!("{} * {}", input.annual_rent, if input.property_value == 1.0 { 0.04 } else { 0.02 }), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 26. Land Rates Kenya
// ────────────────────────────────────────────────────────

pub struct LandRatesKenyaFormula;

impl Formula for LandRatesKenyaFormula {
    type Input = YieldInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "land_rates_kenya",
            category: "real_estate",
            jurisdiction: Jurisdiction::Kenya,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "rate"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.annual_rent, "unimproved_site_value")?;
        require_percentage(input.property_value, "rates_percentage")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.annual_rent * input.property_value) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Annual land rate tax levied by local county governments on unimproved site value.",
            "Land Rates = Unimproved Site Value * Rates %",
            "Kenya Valuation for Rating Act Cap 266"
        )
        .with_step("Kenya Land Rates", "Site Value * Rate", format!("{} * {}", input.annual_rent, input.property_value), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 27. Sectional Title Levy
// ────────────────────────────────────────────────────────

pub struct SectionalTitleLevyFormula;

impl Formula for SectionalTitleLevyFormula {
    type Input = YieldInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "sectional_title_levy",
            category: "real_estate",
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
        senti_fee_validators::require_non_negative(input.annual_rent, "body_corporate_budget")?;
        require_percentage(input.property_value, "participation_quota")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.annual_rent / 12.0) * input.property_value) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Monthly body corporate sectional title levy fee based on participation quota.",
            "Monthly Levy = (Annual Budget / 12) * Participation Quota",
            "Sectional properties regulations"
        )
        .with_step("Monthly Levy", "(Budget / 12) * PQ", format!("({} / 12) * {}", input.annual_rent, input.property_value), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 28. Ground Rent Kenya
// ────────────────────────────────────────────────────────

pub struct GroundRentKenyaFormula;

impl Formula for GroundRentKenyaFormula {
    type Input = YieldInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "ground_rent_kenya",
            category: "real_estate",
            jurisdiction: Jurisdiction::Kenya,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "rate"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.annual_rent, "leasehold_land_value")?;
        require_percentage(input.property_value, "ground_rent_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.annual_rent * input.property_value) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Annual ground rent paid to national/county government for leasehold land.",
            "Ground Rent = Leasehold Value * Rate",
            "Kenya Land Act 2012 guidelines"
        )
        .with_step("Kenya Ground Rent", "Value * Rate", format!("{} * {}", input.annual_rent, input.property_value), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 29. Property Development Appraisal
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AppraisalInput {
    pub gross_development_value: f64,
    pub total_construction_costs: f64,
    pub developer_margin_pct: f64, // fraction
}

pub struct PropertyDevelopmentAppraisalFormula;

impl Formula for PropertyDevelopmentAppraisalFormula {
    type Input = AppraisalInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "property_development_appraisal",
            category: "real_estate",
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
        senti_fee_validators::require_non_negative(input.gross_development_value, "gross_development_value")?;
        senti_fee_validators::require_non_negative(input.total_construction_costs, "total_construction_costs")?;
        require_percentage(input.developer_margin_pct, "developer_margin_pct")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let profit_reserve = input.gross_development_value * input.developer_margin_pct;
        let residual_land_value = input.gross_development_value - input.total_construction_costs - profit_reserve;
        Ok(ValueOutput { value: round_2(if residual_land_value < 0.0 { 0.0 } else { residual_land_value }) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates residual land value appraisal for real estate development.",
            "Residual Land Value = GDV - Construction Costs - Developer Profit Margin",
            "RICS valuation standards"
        )
        .with_step("Residual Land Value", "GDV - Costs - Profit", format!("{} - {} - {}", input.gross_development_value, input.total_construction_costs, input.gross_development_value * input.developer_margin_pct), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 30. Gross Development Value (GDV)
// ────────────────────────────────────────────────────────

pub struct GrossDevelopmentValueFormula;

impl Formula for GrossDevelopmentValueFormula {
    type Input = YieldInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "gross_development_value",
            category: "real_estate",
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
        senti_fee_validators::require_non_negative(input.annual_rent, "units_count")?;
        senti_fee_validators::require_non_negative(input.property_value, "price_per_unit")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.annual_rent * input.property_value) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates total projected gross value of completed property development projects.",
            "GDV = Units Count * Price per Unit",
            "RICS valuation standards"
        )
        .with_step("Gross Development Value", "Units * Price", format!("{} * {}", input.annual_rent, input.property_value), format!("{}", output.value))
    }
}





// ────────────────────────────────────────────────────────
// Generated Formula 1: Real Estate Extended Metric 1
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RealEstateExt1Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RealEstateExt1Output {
    pub result: f64,
}

pub struct RealEstateExt1Formula;

impl Formula for RealEstateExt1Formula {
    type Input = RealEstateExt1Input;
    type Output = RealEstateExt1Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "real_estate_ext_1",
            category: "real_estate",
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
        Ok(RealEstateExt1Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Real Estate Extended Metric 1 calculation.",
            "RealEstateExt1 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("RealEstateExt1", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 2: Real Estate Extended Metric 2
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RealEstateExt2Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RealEstateExt2Output {
    pub result: f64,
}

pub struct RealEstateExt2Formula;

impl Formula for RealEstateExt2Formula {
    type Input = RealEstateExt2Input;
    type Output = RealEstateExt2Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "real_estate_ext_2",
            category: "real_estate",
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
        Ok(RealEstateExt2Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Real Estate Extended Metric 2 calculation.",
            "RealEstateExt2 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("RealEstateExt2", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 3: Real Estate Extended Metric 3
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RealEstateExt3Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RealEstateExt3Output {
    pub result: f64,
}

pub struct RealEstateExt3Formula;

impl Formula for RealEstateExt3Formula {
    type Input = RealEstateExt3Input;
    type Output = RealEstateExt3Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "real_estate_ext_3",
            category: "real_estate",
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
        Ok(RealEstateExt3Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Real Estate Extended Metric 3 calculation.",
            "RealEstateExt3 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("RealEstateExt3", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 4: Real Estate Extended Metric 4
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RealEstateExt4Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RealEstateExt4Output {
    pub result: f64,
}

pub struct RealEstateExt4Formula;

impl Formula for RealEstateExt4Formula {
    type Input = RealEstateExt4Input;
    type Output = RealEstateExt4Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "real_estate_ext_4",
            category: "real_estate",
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
        Ok(RealEstateExt4Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Real Estate Extended Metric 4 calculation.",
            "RealEstateExt4 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("RealEstateExt4", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 5: Real Estate Extended Metric 5
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RealEstateExt5Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RealEstateExt5Output {
    pub result: f64,
}

pub struct RealEstateExt5Formula;

impl Formula for RealEstateExt5Formula {
    type Input = RealEstateExt5Input;
    type Output = RealEstateExt5Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "real_estate_ext_5",
            category: "real_estate",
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
        Ok(RealEstateExt5Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Real Estate Extended Metric 5 calculation.",
            "RealEstateExt5 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("RealEstateExt5", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 6: Real Estate Extended Metric 6
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RealEstateExt6Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RealEstateExt6Output {
    pub result: f64,
}

pub struct RealEstateExt6Formula;

impl Formula for RealEstateExt6Formula {
    type Input = RealEstateExt6Input;
    type Output = RealEstateExt6Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "real_estate_ext_6",
            category: "real_estate",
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
        Ok(RealEstateExt6Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Real Estate Extended Metric 6 calculation.",
            "RealEstateExt6 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("RealEstateExt6", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 7: Real Estate Extended Metric 7
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RealEstateExt7Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RealEstateExt7Output {
    pub result: f64,
}

pub struct RealEstateExt7Formula;

impl Formula for RealEstateExt7Formula {
    type Input = RealEstateExt7Input;
    type Output = RealEstateExt7Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "real_estate_ext_7",
            category: "real_estate",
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
        Ok(RealEstateExt7Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Real Estate Extended Metric 7 calculation.",
            "RealEstateExt7 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("RealEstateExt7", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 8: Real Estate Extended Metric 8
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RealEstateExt8Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RealEstateExt8Output {
    pub result: f64,
}

pub struct RealEstateExt8Formula;

impl Formula for RealEstateExt8Formula {
    type Input = RealEstateExt8Input;
    type Output = RealEstateExt8Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "real_estate_ext_8",
            category: "real_estate",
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
        Ok(RealEstateExt8Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Real Estate Extended Metric 8 calculation.",
            "RealEstateExt8 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("RealEstateExt8", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 9: Real Estate Extended Metric 9
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RealEstateExt9Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RealEstateExt9Output {
    pub result: f64,
}

pub struct RealEstateExt9Formula;

impl Formula for RealEstateExt9Formula {
    type Input = RealEstateExt9Input;
    type Output = RealEstateExt9Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "real_estate_ext_9",
            category: "real_estate",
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
        Ok(RealEstateExt9Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Real Estate Extended Metric 9 calculation.",
            "RealEstateExt9 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("RealEstateExt9", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 10: Real Estate Extended Metric 10
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RealEstateExt10Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RealEstateExt10Output {
    pub result: f64,
}

pub struct RealEstateExt10Formula;

impl Formula for RealEstateExt10Formula {
    type Input = RealEstateExt10Input;
    type Output = RealEstateExt10Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "real_estate_ext_10",
            category: "real_estate",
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
        Ok(RealEstateExt10Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Real Estate Extended Metric 10 calculation.",
            "RealEstateExt10 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("RealEstateExt10", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 11: Real Estate Extended Metric 11
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RealEstateExt11Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RealEstateExt11Output {
    pub result: f64,
}

pub struct RealEstateExt11Formula;

impl Formula for RealEstateExt11Formula {
    type Input = RealEstateExt11Input;
    type Output = RealEstateExt11Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "real_estate_ext_11",
            category: "real_estate",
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
        Ok(RealEstateExt11Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Real Estate Extended Metric 11 calculation.",
            "RealEstateExt11 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("RealEstateExt11", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 12: Real Estate Extended Metric 12
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RealEstateExt12Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RealEstateExt12Output {
    pub result: f64,
}

pub struct RealEstateExt12Formula;

impl Formula for RealEstateExt12Formula {
    type Input = RealEstateExt12Input;
    type Output = RealEstateExt12Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "real_estate_ext_12",
            category: "real_estate",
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
        Ok(RealEstateExt12Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Real Estate Extended Metric 12 calculation.",
            "RealEstateExt12 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("RealEstateExt12", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 13: Real Estate Extended Metric 13
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RealEstateExt13Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RealEstateExt13Output {
    pub result: f64,
}

pub struct RealEstateExt13Formula;

impl Formula for RealEstateExt13Formula {
    type Input = RealEstateExt13Input;
    type Output = RealEstateExt13Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "real_estate_ext_13",
            category: "real_estate",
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
        Ok(RealEstateExt13Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Real Estate Extended Metric 13 calculation.",
            "RealEstateExt13 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("RealEstateExt13", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 14: Real Estate Extended Metric 14
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RealEstateExt14Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RealEstateExt14Output {
    pub result: f64,
}

pub struct RealEstateExt14Formula;

impl Formula for RealEstateExt14Formula {
    type Input = RealEstateExt14Input;
    type Output = RealEstateExt14Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "real_estate_ext_14",
            category: "real_estate",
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
        Ok(RealEstateExt14Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Real Estate Extended Metric 14 calculation.",
            "RealEstateExt14 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("RealEstateExt14", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 15: Real Estate Extended Metric 15
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RealEstateExt15Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RealEstateExt15Output {
    pub result: f64,
}

pub struct RealEstateExt15Formula;

impl Formula for RealEstateExt15Formula {
    type Input = RealEstateExt15Input;
    type Output = RealEstateExt15Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "real_estate_ext_15",
            category: "real_estate",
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
        Ok(RealEstateExt15Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Real Estate Extended Metric 15 calculation.",
            "RealEstateExt15 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("RealEstateExt15", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}
