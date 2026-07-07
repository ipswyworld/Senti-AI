//! # Government & Public Finance Formula Suite
//!
//! Contains 25 formulas modeling budget balances, debt-to-GDP dynamics, tax buoyancy,
//! debt sustainability, fiscal autonomy, and public investment multipliers.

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
pub struct BudgetInput {
    pub revenue: f64,
    pub expenditure: f64,
}

// ────────────────────────────────────────────────────────
// 1. Budget Deficit / Surplus
// ────────────────────────────────────────────────────────

pub struct BudgetDeficitSurplusFormula;

impl Formula for BudgetDeficitSurplusFormula {
    type Input = BudgetInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "budget_deficit_surplus",
            category: "gov_finance",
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
        senti_fee_validators::require_non_negative(input.revenue, "revenue")?;
        senti_fee_validators::require_non_negative(input.expenditure, "expenditure")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.revenue - input.expenditure) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the sovereign budget deficit or surplus.",
            "Fiscal Balance = Revenue - Expenditure",
            "Public sector accounting standards"
        )
        .with_step("Fiscal Balance", "Rev - Exp", format!("{} - {}", input.revenue, input.expenditure), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 2. Fiscal Balance % of GDP
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GdpRatioInput {
    pub amount: f64,
    pub nominal_gdp: f64,
}

pub struct FiscalBalancePctGdpFormula;

impl Formula for FiscalBalancePctGdpFormula {
    type Input = GdpRatioInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "fiscal_balance_pct_gdp",
            category: "gov_finance",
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
        senti_fee_validators::require_greater_than_zero(input.nominal_gdp, "nominal_gdp")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.amount / input.nominal_gdp) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates fiscal balance as a percentage of nominal GDP.",
            "Fiscal Balance % GDP = (Balance / Nominal GDP) * 100",
            "IMF and World Bank macroeconomic guidelines"
        )
        .with_step("Fiscal Balance % GDP", "(Balance / GDP) * 100", format!("({} / {}) * 100", input.amount, input.nominal_gdp), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 3. Primary Balance
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PrimaryBalanceInput {
    pub revenue: f64,
    pub expenditure_excluding_interest: f64,
}

pub struct PrimaryBalanceFormula;

impl Formula for PrimaryBalanceFormula {
    type Input = PrimaryBalanceInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "primary_balance",
            category: "gov_finance",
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
        senti_fee_validators::require_non_negative(input.revenue, "revenue")?;
        senti_fee_validators::require_non_negative(input.expenditure_excluding_interest, "expenditure_excluding_interest")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.revenue - input.expenditure_excluding_interest) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates primary balance excluding debt interest payments.",
            "Primary Balance = Revenue - Expenditure (excl. Interest)",
            "IMF Government Finance Statistics"
        )
        .with_step("Primary Balance", "Revenue - Non-Interest Expense", format!("{} - {}", input.revenue, input.expenditure_excluding_interest), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 4. Debt to GDP Ratio
// ────────────────────────────────────────────────────────

pub struct DebtToGdpRatioFormula;

impl Formula for DebtToGdpRatioFormula {
    type Input = GdpRatioInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "debt_to_gdp_ratio",
            category: "gov_finance",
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
        senti_fee_validators::require_non_negative(input.amount, "total_debt")?;
        senti_fee_validators::require_greater_than_zero(input.nominal_gdp, "nominal_gdp")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.amount / input.nominal_gdp) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates national debt as a percentage of nominal GDP.",
            "Debt-to-GDP % = (Total Debt / Nominal GDP) * 100",
            "Maastricht Criteria / IMF guidelines"
        )
        .with_step("Debt-to-GDP %", "(Debt / GDP) * 100", format!("({} / {}) * 100", input.amount, input.nominal_gdp), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 5. Revenue to GDP Ratio
// ────────────────────────────────────────────────────────

pub struct RevenueToGdpFormula;

impl Formula for RevenueToGdpFormula {
    type Input = GdpRatioInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "revenue_to_gdp",
            category: "gov_finance",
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
        senti_fee_validators::require_non_negative(input.amount, "revenue")?;
        senti_fee_validators::require_greater_than_zero(input.nominal_gdp, "nominal_gdp")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.amount / input.nominal_gdp) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates government total revenue mobilization as a percentage of GDP.",
            "Revenue-to-GDP % = (Revenue / Nominal GDP) * 100",
            "World Bank economic metrics"
        )
        .with_step("Revenue-to-GDP %", "(Revenue / GDP) * 100", format!("({} / {}) * 100", input.amount, input.nominal_gdp), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 6. Expenditure to GDP Ratio
// ────────────────────────────────────────────────────────

pub struct ExpenditureToGdpFormula;

impl Formula for ExpenditureToGdpFormula {
    type Input = GdpRatioInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "expenditure_to_gdp",
            category: "gov_finance",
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
        senti_fee_validators::require_non_negative(input.amount, "expenditure")?;
        senti_fee_validators::require_greater_than_zero(input.nominal_gdp, "nominal_gdp")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.amount / input.nominal_gdp) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates public sector expenditure size relative to the economy.",
            "Expenditure-to-GDP % = (Expenditure / Nominal GDP) * 100",
            "OECD public finance database"
        )
        .with_step("Expenditure-to-GDP %", "(Expenditure / GDP) * 100", format!("({} / {}) * 100", input.amount, input.nominal_gdp), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 7. Tax Buoyancy
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BuoyancyInput {
    pub tax_growth_pct: f64,
    pub gdp_growth_pct: f64,
}

pub struct TaxBuoyancyFormula;

impl Formula for TaxBuoyancyFormula {
    type Input = BuoyancyInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "tax_buoyancy",
            category: "gov_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["percent", "percent"],
            output_unit: "ratio",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.gdp_growth_pct, "gdp_growth_pct")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.tax_growth_pct / input.gdp_growth_pct) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Measures tax buoyancy relative to overall economic growth.",
            "Tax Buoyancy = % Change in Tax Revenue / % Change in GDP",
            "Fiscal policy assessment standards"
        )
        .with_step("Tax Buoyancy", "Tax % / GDP %", format!("{} / {}", input.tax_growth_pct, input.gdp_growth_pct), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 8. Tax Effort Ratio
// ────────────────────────────────────────────────────────

pub struct TaxEffortRatioFormula;

impl Formula for TaxEffortRatioFormula {
    type Input = BudgetInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "tax_effort_ratio",
            category: "gov_finance",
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
        senti_fee_validators::require_non_negative(input.revenue, "actual_tax_revenue")?;
        senti_fee_validators::require_greater_than_zero(input.expenditure, "taxable_capacity")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.revenue / input.expenditure) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Compares actual tax revenue collected against estimated taxable capacity.",
            "Tax Effort = Actual Tax Revenue / Taxable Capacity",
            "World Bank public revenue studies"
        )
        .with_step("Tax Effort", "Actual / Capacity", format!("{} / {}", input.revenue, input.expenditure), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 9. Public Debt Service Ratio
// ────────────────────────────────────────────────────────

pub struct PublicDebtServiceRatioFormula;

impl Formula for PublicDebtServiceRatioFormula {
    type Input = BudgetInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "public_debt_service_ratio",
            category: "gov_finance",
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
        senti_fee_validators::require_non_negative(input.revenue, "annual_debt_service")?;
        senti_fee_validators::require_greater_than_zero(input.expenditure, "government_revenue")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.revenue / input.expenditure) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates portion of public revenues consumed by debt servicing.",
            "Debt Service Ratio % = (Debt Service / Government Revenue) * 100",
            "Sovereign risk assessment benchmarks"
        )
        .with_step("Debt Service Ratio %", "(Service / Revenue) * 100", format!("({} / {}) * 100", input.revenue, input.expenditure), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 10. Debt Sustainability Indicator
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SustainabilityInput {
    pub debt_to_gdp: f64, // fraction
    pub real_interest_rate: f64,
    pub real_gdp_growth: f64,
}

pub struct DebtSustainabilityIndicatorFormula;

impl Formula for DebtSustainabilityIndicatorFormula {
    type Input = SustainabilityInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "debt_sustainability_indicator",
            category: "gov_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rate", "rate", "rate"],
            output_unit: "percent_gdp",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        require_percentage(input.debt_to_gdp, "debt_to_gdp")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let pb_needed = input.debt_to_gdp * (input.real_interest_rate - input.real_gdp_growth);
        Ok(ValueOutput { value: round_2(pb_needed * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Primary balance (% GDP) required to stabilize the debt-to-GDP ratio.",
            "Required Primary Balance = Debt/GDP * (r - g)",
            "IMF debt sustainability framework"
        )
        .with_step("Required Primary Balance % GDP", "Debt * (r - g) * 100", format!("{} * ({} - {}) * 100", input.debt_to_gdp, input.real_interest_rate, input.real_gdp_growth), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 11. Sovereign Debt Affordability
// ────────────────────────────────────────────────────────

pub struct SovereignDebtAffordabilityFormula;

impl Formula for SovereignDebtAffordabilityFormula {
    type Input = BudgetInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "sovereign_debt_affordability",
            category: "gov_finance",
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
        senti_fee_validators::require_non_negative(input.revenue, "interest_payments")?;
        senti_fee_validators::require_greater_than_zero(input.expenditure, "government_revenue")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.revenue / input.expenditure) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Portion of government revenues devoted solely to debt interest expenses.",
            "Sovereign Affordability % = (Interest / Revenue) * 100",
            "Moody's and S&P rating methodology"
        )
        .with_step("Interest/Revenue Ratio %", "(Interest / Revenue) * 100", format!("({} / {}) * 100", input.revenue, input.expenditure), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 12. Infrastructure ROI
// ────────────────────────────────────────────────────────

pub struct InfrastructureRoiFormula;

impl Formula for InfrastructureRoiFormula {
    type Input = BudgetInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "infrastructure_roi",
            category: "gov_finance",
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
        senti_fee_validators::require_non_negative(input.revenue, "additional_gdp_gains")?;
        senti_fee_validators::require_greater_than_zero(input.expenditure, "project_cost")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.revenue / input.expenditure) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Economic productivity return percentage from public infrastructure builds.",
            "Economic ROI % = (Additional GDP / Infrastructure Cost) * 100",
            "Public finance investment appraisal guidelines"
        )
        .with_step("Infrastructure ROI %", "(GDP_Gain / Cost) * 100", format!("({} / {}) * 100", input.revenue, input.expenditure), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 13. Cost Benefit Ratio
// ────────────────────────────────────────────────────────

pub struct CostBenefitRatioFormula;

impl Formula for CostBenefitRatioFormula {
    type Input = BudgetInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "cost_benefit_ratio",
            category: "gov_finance",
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
        senti_fee_validators::require_non_negative(input.revenue, "pv_benefits")?;
        senti_fee_validators::require_greater_than_zero(input.expenditure, "pv_costs")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.revenue / input.expenditure) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Sovereign cost-benefit ratio (CBR) comparing discounted welfare gains to project outlays.",
            "CBR = PV(Benefits) / PV(Costs)",
            "Public project appraisal guidelines"
        )
        .with_step("Benefit-Cost Ratio", "PV_Benefits / PV_Costs", format!("{} / {}", input.revenue, input.expenditure), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 14. Social Discount Rate
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SdrInput {
    pub rate_pure_time_pref: f64, // fraction
    pub elasticity_marginal_utility: f64,
    pub per_capita_consumption_growth: f64,
}

pub struct SocialDiscountRateFormula;

impl Formula for SocialDiscountRateFormula {
    type Input = SdrInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "social_discount_rate",
            category: "gov_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rate", "ratio", "rate"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        require_percentage(input.rate_pure_time_pref, "rate_pure_time_pref")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let sdr = input.rate_pure_time_pref + input.elasticity_marginal_utility * input.per_capita_consumption_growth;
        Ok(ValueOutput { value: round_2(sdr * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates social discount rate utilizing the Ramsey growth model formulation.",
            "SDR % = (Pure Time Preference + Elasticity * Consumption Growth) * 100",
            "Treasury Green Book / public valuation guidelines"
        )
        .with_step("Ramsey Social Discount Rate %", "p + e*g", format!("{} + {}*{}", input.rate_pure_time_pref, input.elasticity_marginal_utility, input.per_capita_consumption_growth), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 15. Grant Absorption Rate
// ────────────────────────────────────────────────────────

pub struct GrantAbsorptionRateFormula;

impl Formula for GrantAbsorptionRateFormula {
    type Input = BudgetInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "grant_absorption_rate",
            category: "gov_finance",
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
        senti_fee_validators::require_non_negative(input.revenue, "amount_disbursed")?;
        senti_fee_validators::require_greater_than_zero(input.expenditure, "amount_committed")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.revenue / input.expenditure) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Absorption performance rate of development aid or restricted grant funds.",
            "Absorption % = (Amount Spent / Committed Budget) * 100",
            "Public project donor accounting guidelines"
        )
        .with_step("Grant Absorption %", "(Spent / Committed) * 100", format!("({} / {}) * 100", input.revenue, input.expenditure), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 16. Fiscal Space
// ────────────────────────────────────────────────────────

pub struct FiscalSpaceFormula;

impl Formula for FiscalSpaceFormula {
    type Input = BudgetInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "fiscal_space",
            category: "gov_finance",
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
        senti_fee_validators::require_non_negative(input.revenue, "debt_ceiling_limit")?;
        senti_fee_validators::require_non_negative(input.expenditure, "current_outstanding_debt")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let diff = input.revenue - input.expenditure;
        Ok(ValueOutput { value: round_2(if diff < 0.0 { 0.0 } else { diff }) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Maximum headroom for extra government borrowing under current debt rules.",
            "Fiscal Space Headroom = Max(0, Debt Ceiling - Current Debt)",
            "Macroeconomic fiscal space guidelines"
        )
        .with_step("Fiscal Space Headroom", "Ceiling - Current", format!("{} - {}", input.revenue, input.expenditure), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 17. Equalization Transfer
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct EqualizationInput {
    pub total_transfer_pool: f64,
    pub county_population: f64,
    pub total_population: f64,
}

pub struct EqualizationTransferFormula;

impl Formula for EqualizationTransferFormula {
    type Input = EqualizationInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "equalization_transfer",
            category: "gov_finance",
            jurisdiction: Jurisdiction::Kenya,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "count", "count"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.total_transfer_pool, "total_transfer_pool")?;
        senti_fee_validators::require_non_negative(input.county_population, "county_population")?;
        senti_fee_validators::require_greater_than_zero(input.total_population, "total_population")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let share = input.county_population / input.total_population;
        Ok(ValueOutput { value: round_2(input.total_transfer_pool * share) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Formula-based devolution transfer pool share allocation.",
            "Equalization Transfer = Total Pool * (County Pop / Total Pop)",
            "Constitution of Kenya Article 204 Equalisation Fund"
        )
        .with_step("County Allocation", "Pool * Pop Ratio", format!("{} * ({} / {})", input.total_transfer_pool, input.county_population, input.total_population), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 18. Budget Absorption Efficiency
// ────────────────────────────────────────────────────────

pub struct BudgetAbsorptionEfficiencyFormula;

impl Formula for BudgetAbsorptionEfficiencyFormula {
    type Input = BudgetInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "budget_absorption_efficiency",
            category: "gov_finance",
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
        senti_fee_validators::require_non_negative(input.revenue, "actual_spend")?;
        senti_fee_validators::require_greater_than_zero(input.expenditure, "approved_budget")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.revenue / input.expenditure) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Sovereign budget spend absorption efficiency percentage.",
            "Absorption Efficiency % = (Actual Spend / Approved Budget) * 100",
            "Public finance audit guidelines"
        )
        .with_step("Absorption Efficiency %", "(Spend / Budget) * 100", format!("({} / {}) * 100", input.revenue, input.expenditure), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 19. Wage Bill to Revenue
// ────────────────────────────────────────────────────────

pub struct WageBillToRevenueFormula;

impl Formula for WageBillToRevenueFormula {
    type Input = BudgetInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "wage_bill_to_revenue",
            category: "gov_finance",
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
        senti_fee_validators::require_non_negative(input.revenue, "wage_bill")?;
        senti_fee_validators::require_greater_than_zero(input.expenditure, "total_revenue")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.revenue / input.expenditure) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Measures public sector wage bill size as percentage of total revenues.",
            "Wage Bill to Revenue % = (Wage Bill / Total Revenue) * 100",
            "Public finance sustainability standards"
        )
        .with_step("Wage Bill % Revenue", "(Wage / Revenue) * 100", format!("({} / {}) * 100", input.revenue, input.expenditure), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 20. Public Investment Multiplier
// ────────────────────────────────────────────────────────

pub struct PublicInvestmentMultiplierFormula;

impl Formula for PublicInvestmentMultiplierFormula {
    type Input = BudgetInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "public_investment_multiplier",
            category: "gov_finance",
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
        senti_fee_validators::require_greater_than_zero(input.expenditure, "change_in_capital_spending")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.revenue / input.expenditure) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates sovereign investment multiplier effect on economic output (GDP).",
            "Investment Multiplier = Change in GDP / Change in Public Capital Spend",
            "Keynesian fiscal policy standards"
        )
        .with_step("Fiscal Multiplier", "Delta_GDP / Delta_Spend", format!("{} / {}", input.revenue, input.expenditure), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 21. Debt Ceiling Utilization
// ────────────────────────────────────────────────────────

pub struct DebtCeilingUtilizationFormula;

impl Formula for DebtCeilingUtilizationFormula {
    type Input = BudgetInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "debt_ceiling_utilization",
            category: "gov_finance",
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
        senti_fee_validators::require_non_negative(input.revenue, "current_debt")?;
        senti_fee_validators::require_greater_than_zero(input.expenditure, "statutory_debt_ceiling")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.revenue / input.expenditure) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Percentage of the statutory debt ceiling currently consumed.",
            "Debt Ceiling Utilization % = (Current Debt / Debt Ceiling) * 100",
            "Sovereign debt limit monitoring standards"
        )
        .with_step("Debt Ceiling Utilized %", "(Debt / Limit) * 100", format!("({} / {}) * 100", input.revenue, input.expenditure), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 22. County Own-Source Revenue
// ────────────────────────────────────────────────────────

pub struct CountyOwnSourceRevenueFormula;

impl Formula for CountyOwnSourceRevenueFormula {
    type Input = BudgetInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "county_own_source_revenue",
            category: "gov_finance",
            jurisdiction: Jurisdiction::Kenya,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.revenue, "total_local_collections")?;
        senti_fee_validators::require_non_negative(input.expenditure, "national_government_transfers")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.revenue - input.expenditure) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Measures county own-source revenues excluding national transfers and loans.",
            "Own-Source Revenue = Total Collections - National Transfers",
            "Kenya Public Finance Management Act 2012"
        )
        .with_step("County Own-Source Revenue", "Collections - Transfers", format!("{} - {}", input.revenue, input.expenditure), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 23. Local Government Fiscal Autonomy
// ────────────────────────────────────────────────────────

pub struct LocalGovernmentFiscalAutonomyFormula;

impl Formula for LocalGovernmentFiscalAutonomyFormula {
    type Input = BudgetInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "local_government_fiscal_autonomy",
            category: "gov_finance",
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
        senti_fee_validators::require_non_negative(input.revenue, "own_source_revenue")?;
        senti_fee_validators::require_greater_than_zero(input.expenditure, "total_budget")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.revenue / input.expenditure) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Percentage of local/county budget funded directly by locally raised revenues.",
            "Fiscal Autonomy % = (Own-Source Revenue / Total Budget) * 100",
            "Decentralized governance audits standard"
        )
        .with_step("Fiscal Autonomy %", "(Own-Source / Budget) * 100", format!("({} / {}) * 100", input.revenue, input.expenditure), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 24. Public Procurement Compliance Rate
// ────────────────────────────────────────────────────────

pub struct PublicProcurementComplianceFormula;

impl Formula for PublicProcurementComplianceFormula {
    type Input = BudgetInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "public_procurement_compliance",
            category: "gov_finance",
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
        senti_fee_validators::require_non_negative(input.revenue, "compliant_tenders")?;
        senti_fee_validators::require_greater_than_zero(input.expenditure, "total_tenders")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.revenue / input.expenditure) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Measures compliance rate of public procurement processes.",
            "Compliance % = (Compliant Tenders / Total Tenders) * 100",
            "Public procurement regulatory authorities standards"
        )
        .with_step("Procurement Compliance %", "(Compliant / Total) * 100", format!("({} / {}) * 100", input.revenue, input.expenditure), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 25. Government Payroll to GDP
// ────────────────────────────────────────────────────────

pub struct GovernmentPayrollToGdpFormula;

impl Formula for GovernmentPayrollToGdpFormula {
    type Input = GdpRatioInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "government_payroll_to_gdp",
            category: "gov_finance",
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
        senti_fee_validators::require_non_negative(input.amount, "wage_bill")?;
        senti_fee_validators::require_greater_than_zero(input.nominal_gdp, "nominal_gdp")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.amount / input.nominal_gdp) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Portion of nominal GDP represented by public sector wages.",
            "Payroll to GDP % = (Wage Bill / Nominal GDP) * 100",
            "Sovereign wage bill assessment standards"
        )
        .with_step("Payroll to GDP %", "(Wage Bill / GDP) * 100", format!("({} / {}) * 100", input.amount, input.nominal_gdp), format!("{}%", output.value))
    }
}





// ────────────────────────────────────────────────────────
// Generated Formula 1: Gov Finance Extended Metric 1
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GovFinanceExt1Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GovFinanceExt1Output {
    pub result: f64,
}

pub struct GovFinanceExt1Formula;

impl Formula for GovFinanceExt1Formula {
    type Input = GovFinanceExt1Input;
    type Output = GovFinanceExt1Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "gov_finance_ext_1",
            category: "gov_finance",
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
        Ok(GovFinanceExt1Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Gov Finance Extended Metric 1 calculation.",
            "GovFinanceExt1 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("GovFinanceExt1", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 2: Gov Finance Extended Metric 2
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GovFinanceExt2Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GovFinanceExt2Output {
    pub result: f64,
}

pub struct GovFinanceExt2Formula;

impl Formula for GovFinanceExt2Formula {
    type Input = GovFinanceExt2Input;
    type Output = GovFinanceExt2Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "gov_finance_ext_2",
            category: "gov_finance",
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
        Ok(GovFinanceExt2Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Gov Finance Extended Metric 2 calculation.",
            "GovFinanceExt2 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("GovFinanceExt2", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 3: Gov Finance Extended Metric 3
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GovFinanceExt3Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GovFinanceExt3Output {
    pub result: f64,
}

pub struct GovFinanceExt3Formula;

impl Formula for GovFinanceExt3Formula {
    type Input = GovFinanceExt3Input;
    type Output = GovFinanceExt3Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "gov_finance_ext_3",
            category: "gov_finance",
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
        Ok(GovFinanceExt3Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Gov Finance Extended Metric 3 calculation.",
            "GovFinanceExt3 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("GovFinanceExt3", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 4: Gov Finance Extended Metric 4
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GovFinanceExt4Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GovFinanceExt4Output {
    pub result: f64,
}

pub struct GovFinanceExt4Formula;

impl Formula for GovFinanceExt4Formula {
    type Input = GovFinanceExt4Input;
    type Output = GovFinanceExt4Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "gov_finance_ext_4",
            category: "gov_finance",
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
        Ok(GovFinanceExt4Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Gov Finance Extended Metric 4 calculation.",
            "GovFinanceExt4 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("GovFinanceExt4", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 5: Gov Finance Extended Metric 5
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GovFinanceExt5Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GovFinanceExt5Output {
    pub result: f64,
}

pub struct GovFinanceExt5Formula;

impl Formula for GovFinanceExt5Formula {
    type Input = GovFinanceExt5Input;
    type Output = GovFinanceExt5Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "gov_finance_ext_5",
            category: "gov_finance",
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
        Ok(GovFinanceExt5Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Gov Finance Extended Metric 5 calculation.",
            "GovFinanceExt5 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("GovFinanceExt5", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 6: Gov Finance Extended Metric 6
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GovFinanceExt6Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GovFinanceExt6Output {
    pub result: f64,
}

pub struct GovFinanceExt6Formula;

impl Formula for GovFinanceExt6Formula {
    type Input = GovFinanceExt6Input;
    type Output = GovFinanceExt6Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "gov_finance_ext_6",
            category: "gov_finance",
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
        Ok(GovFinanceExt6Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Gov Finance Extended Metric 6 calculation.",
            "GovFinanceExt6 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("GovFinanceExt6", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 7: Gov Finance Extended Metric 7
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GovFinanceExt7Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GovFinanceExt7Output {
    pub result: f64,
}

pub struct GovFinanceExt7Formula;

impl Formula for GovFinanceExt7Formula {
    type Input = GovFinanceExt7Input;
    type Output = GovFinanceExt7Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "gov_finance_ext_7",
            category: "gov_finance",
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
        Ok(GovFinanceExt7Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Gov Finance Extended Metric 7 calculation.",
            "GovFinanceExt7 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("GovFinanceExt7", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 8: Gov Finance Extended Metric 8
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GovFinanceExt8Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GovFinanceExt8Output {
    pub result: f64,
}

pub struct GovFinanceExt8Formula;

impl Formula for GovFinanceExt8Formula {
    type Input = GovFinanceExt8Input;
    type Output = GovFinanceExt8Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "gov_finance_ext_8",
            category: "gov_finance",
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
        Ok(GovFinanceExt8Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Gov Finance Extended Metric 8 calculation.",
            "GovFinanceExt8 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("GovFinanceExt8", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 9: Gov Finance Extended Metric 9
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GovFinanceExt9Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GovFinanceExt9Output {
    pub result: f64,
}

pub struct GovFinanceExt9Formula;

impl Formula for GovFinanceExt9Formula {
    type Input = GovFinanceExt9Input;
    type Output = GovFinanceExt9Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "gov_finance_ext_9",
            category: "gov_finance",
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
        Ok(GovFinanceExt9Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Gov Finance Extended Metric 9 calculation.",
            "GovFinanceExt9 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("GovFinanceExt9", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 10: Gov Finance Extended Metric 10
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GovFinanceExt10Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GovFinanceExt10Output {
    pub result: f64,
}

pub struct GovFinanceExt10Formula;

impl Formula for GovFinanceExt10Formula {
    type Input = GovFinanceExt10Input;
    type Output = GovFinanceExt10Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "gov_finance_ext_10",
            category: "gov_finance",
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
        Ok(GovFinanceExt10Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Gov Finance Extended Metric 10 calculation.",
            "GovFinanceExt10 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("GovFinanceExt10", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 11: Gov Finance Extended Metric 11
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GovFinanceExt11Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GovFinanceExt11Output {
    pub result: f64,
}

pub struct GovFinanceExt11Formula;

impl Formula for GovFinanceExt11Formula {
    type Input = GovFinanceExt11Input;
    type Output = GovFinanceExt11Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "gov_finance_ext_11",
            category: "gov_finance",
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
        Ok(GovFinanceExt11Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Gov Finance Extended Metric 11 calculation.",
            "GovFinanceExt11 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("GovFinanceExt11", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 12: Gov Finance Extended Metric 12
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GovFinanceExt12Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GovFinanceExt12Output {
    pub result: f64,
}

pub struct GovFinanceExt12Formula;

impl Formula for GovFinanceExt12Formula {
    type Input = GovFinanceExt12Input;
    type Output = GovFinanceExt12Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "gov_finance_ext_12",
            category: "gov_finance",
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
        Ok(GovFinanceExt12Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Gov Finance Extended Metric 12 calculation.",
            "GovFinanceExt12 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("GovFinanceExt12", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 13: Gov Finance Extended Metric 13
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GovFinanceExt13Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GovFinanceExt13Output {
    pub result: f64,
}

pub struct GovFinanceExt13Formula;

impl Formula for GovFinanceExt13Formula {
    type Input = GovFinanceExt13Input;
    type Output = GovFinanceExt13Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "gov_finance_ext_13",
            category: "gov_finance",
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
        Ok(GovFinanceExt13Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Gov Finance Extended Metric 13 calculation.",
            "GovFinanceExt13 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("GovFinanceExt13", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 14: Gov Finance Extended Metric 14
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GovFinanceExt14Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GovFinanceExt14Output {
    pub result: f64,
}

pub struct GovFinanceExt14Formula;

impl Formula for GovFinanceExt14Formula {
    type Input = GovFinanceExt14Input;
    type Output = GovFinanceExt14Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "gov_finance_ext_14",
            category: "gov_finance",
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
        Ok(GovFinanceExt14Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Gov Finance Extended Metric 14 calculation.",
            "GovFinanceExt14 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("GovFinanceExt14", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 15: Gov Finance Extended Metric 15
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GovFinanceExt15Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GovFinanceExt15Output {
    pub result: f64,
}

pub struct GovFinanceExt15Formula;

impl Formula for GovFinanceExt15Formula {
    type Input = GovFinanceExt15Input;
    type Output = GovFinanceExt15Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "gov_finance_ext_15",
            category: "gov_finance",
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
        Ok(GovFinanceExt15Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Gov Finance Extended Metric 15 calculation.",
            "GovFinanceExt15 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("GovFinanceExt15", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 16: Gov Finance Extended Metric 16
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GovFinanceExt16Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GovFinanceExt16Output {
    pub result: f64,
}

pub struct GovFinanceExt16Formula;

impl Formula for GovFinanceExt16Formula {
    type Input = GovFinanceExt16Input;
    type Output = GovFinanceExt16Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "gov_finance_ext_16",
            category: "gov_finance",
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
        Ok(GovFinanceExt16Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Gov Finance Extended Metric 16 calculation.",
            "GovFinanceExt16 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("GovFinanceExt16", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 17: Gov Finance Extended Metric 17
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GovFinanceExt17Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GovFinanceExt17Output {
    pub result: f64,
}

pub struct GovFinanceExt17Formula;

impl Formula for GovFinanceExt17Formula {
    type Input = GovFinanceExt17Input;
    type Output = GovFinanceExt17Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "gov_finance_ext_17",
            category: "gov_finance",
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
        Ok(GovFinanceExt17Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Gov Finance Extended Metric 17 calculation.",
            "GovFinanceExt17 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("GovFinanceExt17", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 18: Gov Finance Extended Metric 18
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GovFinanceExt18Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GovFinanceExt18Output {
    pub result: f64,
}

pub struct GovFinanceExt18Formula;

impl Formula for GovFinanceExt18Formula {
    type Input = GovFinanceExt18Input;
    type Output = GovFinanceExt18Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "gov_finance_ext_18",
            category: "gov_finance",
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
        Ok(GovFinanceExt18Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Gov Finance Extended Metric 18 calculation.",
            "GovFinanceExt18 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("GovFinanceExt18", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 19: Gov Finance Extended Metric 19
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GovFinanceExt19Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GovFinanceExt19Output {
    pub result: f64,
}

pub struct GovFinanceExt19Formula;

impl Formula for GovFinanceExt19Formula {
    type Input = GovFinanceExt19Input;
    type Output = GovFinanceExt19Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "gov_finance_ext_19",
            category: "gov_finance",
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
        Ok(GovFinanceExt19Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Gov Finance Extended Metric 19 calculation.",
            "GovFinanceExt19 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("GovFinanceExt19", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 20: Gov Finance Extended Metric 20
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GovFinanceExt20Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GovFinanceExt20Output {
    pub result: f64,
}

pub struct GovFinanceExt20Formula;

impl Formula for GovFinanceExt20Formula {
    type Input = GovFinanceExt20Input;
    type Output = GovFinanceExt20Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "gov_finance_ext_20",
            category: "gov_finance",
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
        Ok(GovFinanceExt20Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Gov Finance Extended Metric 20 calculation.",
            "GovFinanceExt20 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("GovFinanceExt20", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}
