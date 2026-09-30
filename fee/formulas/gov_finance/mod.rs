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
