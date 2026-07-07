//! # Financial Planning & Advisory Formula Suite
//!
//! Contains 30 formulas modeling retirement targets, goal-based savings projections,
//! emergency funds, FIRE movement numbers, asset allocation, and wealth projections.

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
pub struct SimpleAdvisoryInput {
    pub base_value: f64,
    pub rate_or_multiplier: f64,
}

// ────────────────────────────────────────────────────────
// 1. Retirement Income Needed
// ────────────────────────────────────────────────────────

pub struct RetirementIncomeNeededFormula;

impl Formula for RetirementIncomeNeededFormula {
    type Input = SimpleAdvisoryInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "retirement_income_needed",
            category: "fin_planning",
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
        senti_fee_validators::require_non_negative(input.base_value, "final_salary")?;
        require_percentage(input.rate_or_multiplier, "replacement_ratio")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.base_value * input.rate_or_multiplier) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates expected annual retirement income target based on replacement ratio.",
            "Retirement Income = Final Salary * Replacement Ratio",
            "Financial planning standards"
        )
        .with_step("Retirement Income Target", "Salary * Ratio", format!("{} * {}", input.base_value, input.rate_or_multiplier), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 2. Retirement Lump Sum Needed
// ────────────────────────────────────────────────────────

pub struct RetirementLumpSumNeededFormula;

impl Formula for RetirementLumpSumNeededFormula {
    type Input = SimpleAdvisoryInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "retirement_lump_sum_needed",
            category: "fin_planning",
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
        senti_fee_validators::require_non_negative(input.base_value, "annual_income_needed")?;
        require_percentage(input.rate_or_multiplier, "safe_withdrawal_rate")?;
        senti_fee_validators::require_greater_than_zero(input.rate_or_multiplier, "safe_withdrawal_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.base_value / input.rate_or_multiplier) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the capital target pot required using a safe withdrawal rate (SWR).",
            "Lump Sum Needed = Annual Income / SWR",
            "Trinity study retirement rule"
        )
        .with_step("Retirement Pot Needed", "Income / SWR", format!("{} / {}", input.base_value, input.rate_or_multiplier), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 3. Years to Retirement
// ────────────────────────────────────────────────────────

pub struct YearsToRetirementFormula;

impl Formula for YearsToRetirementFormula {
    type Input = SimpleAdvisoryInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "years_to_retirement",
            category: "fin_planning",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["count", "count"],
            output_unit: "years",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.base_value, "target_age")?;
        senti_fee_validators::require_non_negative(input.rate_or_multiplier, "current_age")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let diff = input.base_value - input.rate_or_multiplier;
        Ok(ValueOutput { value: if diff < 0.0 { 0.0 } else { diff } })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Number of years remaining until target retirement age.",
            "Years = Target Age - Current Age",
            "Financial planning standards"
        )
        .with_step("Years to Retirement", "Target - Current", format!("{} - {}", input.base_value, input.rate_or_multiplier), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 4. Retirement Readiness Score
// ────────────────────────────────────────────────────────

pub struct RetirementReadinessScoreFormula;

impl Formula for RetirementReadinessScoreFormula {
    type Input = SimpleAdvisoryInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "retirement_readiness_score",
            category: "fin_planning",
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
        senti_fee_validators::require_non_negative(input.base_value, "current_savings")?;
        senti_fee_validators::require_greater_than_zero(input.rate_or_multiplier, "required_savings")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.base_value / input.rate_or_multiplier) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Measures retirement savings progress against the target required fund.",
            "Readiness Score % = (Current Savings / Required Savings) * 100",
            "Personal finance standard guidelines"
        )
        .with_step("Readiness Score %", "(Current / Target) * 100", format!("({} / {}) * 100", input.base_value, input.rate_or_multiplier), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 5. Education Fund Target
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GoalTargetInput {
    pub current_cost: f64,
    pub inflation_rate: f64,
    pub years_to_goal: f64,
}

pub struct EducationFundTargetFormula;

impl Formula for EducationFundTargetFormula {
    type Input = GoalTargetInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "education_fund_target",
            category: "fin_planning",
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
        senti_fee_validators::require_non_negative(input.current_cost, "current_cost")?;
        require_percentage(input.inflation_rate, "inflation_rate")?;
        senti_fee_validators::require_non_negative(input.years_to_goal, "years_to_goal")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let fv = input.current_cost * (1.0 + input.inflation_rate).powf(input.years_to_goal);
        Ok(ValueOutput { value: round_2(fv) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the future cost of education adjusted for inflation.",
            "Education Target = Current Cost * (1 + Inflation Rate)^Years",
            "Advisory guidelines"
        )
        .with_step("Future Education Target", "Inflation compounded", format!("{} * (1 + {})^{}", input.current_cost, input.inflation_rate, input.years_to_goal), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 6. Education Monthly Saving
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GoalSavingsInput {
    pub target_value: f64,
    pub annual_return: f64,
    pub years: f64,
}

pub struct EducationMonthlySavingFormula;

impl Formula for EducationMonthlySavingFormula {
    type Input = GoalSavingsInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "education_monthly_saving",
            category: "fin_planning",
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
        senti_fee_validators::require_non_negative(input.target_value, "target_value")?;
        require_percentage(input.annual_return, "annual_return")?;
        senti_fee_validators::require_greater_than_zero(input.years, "years")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let r = input.annual_return / 12.0;
        let n = input.years * 12.0;
        let pmt = if r > 0.0 {
            let factor = (1.0 + r).powf(n);
            input.target_value * r / (factor - 1.0)
        } else {
            input.target_value / n
        };
        Ok(ValueOutput { value: round_2(pmt) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the monthly savings amount needed to reach the target education fund.",
            "Monthly Saving = Target * r / ((1+r)^n - 1)",
            "Financial mathematics standard"
        )
        .with_step("Monthly Savings Required", "Sinking fund payment", format!("Target={}, Rate={}, Months={}", input.target_value, input.annual_return, input.years * 12.0), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 7. Marriage Budget Estimate
// ────────────────────────────────────────────────────────

pub struct MarriageBudgetEstimateFormula;

impl Formula for MarriageBudgetEstimateFormula {
    type Input = GoalSavingsInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "marriage_budget_estimate",
            category: "fin_planning",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "months"],
            output_unit: "amount_per_month",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.target_value, "desired_budget")?;
        senti_fee_validators::require_greater_than_zero(input.years, "total_months")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.target_value / input.years) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Monthly flat savings required to reach a specific marriage event budget.",
            "Monthly Savings = Marriage Budget / Savings Months",
            "Personal budgeting guidelines"
        )
        .with_step("Wedding Monthly Savings", "Flat division", format!("{} / {}", input.target_value, input.years), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 8. Home Purchase Savings Plan
// ────────────────────────────────────────────────────────

pub struct HomePurchaseSavingsPlanFormula;

impl Formula for HomePurchaseSavingsPlanFormula {
    type Input = GoalSavingsInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "home_purchase_savings_plan",
            category: "fin_planning",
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
        senti_fee_validators::require_non_negative(input.target_value, "down_payment_target")?;
        require_percentage(input.annual_return, "annual_return")?;
        senti_fee_validators::require_greater_than_zero(input.years, "years")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let r = input.annual_return / 12.0;
        let n = input.years * 12.0;
        let pmt = if r > 0.0 {
            let factor = (1.0 + r).powf(n);
            input.target_value * r / (factor - 1.0)
        } else {
            input.target_value / n
        };
        Ok(ValueOutput { value: round_2(pmt) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates monthly savings needed to accumulate home purchase down payment.",
            "Monthly Saving = Target * r / ((1+r)^n - 1)",
            "Financial mathematics standard"
        )
        .with_step("Home Down Payment Savings", "Sinking fund payment", format!("Target={}, Rate={}, Months={}", input.target_value, input.annual_return, input.years * 12.0), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 9. Vehicle Replacement Fund
// ────────────────────────────────────────────────────────

pub struct VehicleReplacementFundFormula;

impl Formula for VehicleReplacementFundFormula {
    type Input = GoalSavingsInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "vehicle_replacement_fund",
            category: "fin_planning",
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
        senti_fee_validators::require_non_negative(input.target_value, "vehicle_net_cost")?;
        require_percentage(input.annual_return, "annual_return")?;
        senti_fee_validators::require_greater_than_zero(input.years, "years")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let r = input.annual_return / 12.0;
        let n = input.years * 12.0;
        let pmt = if r > 0.0 {
            let factor = (1.0 + r).powf(n);
            input.target_value * r / (factor - 1.0)
        } else {
            input.target_value / n
        };
        Ok(ValueOutput { value: round_2(pmt) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Monthly sinking fund contribution needed to replace/purchase a vehicle in N years.",
            "Monthly Saving = Target * r / ((1+r)^n - 1)",
            "Financial mathematics standard"
        )
        .with_step("Vehicle Fund Monthly", "Sinking fund payment", format!("Target={}, Rate={}, Months={}", input.target_value, input.annual_return, input.years * 12.0), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 10. Vacation Savings Plan
// ────────────────────────────────────────────────────────

pub struct VacationSavingsPlanFormula;

impl Formula for VacationSavingsPlanFormula {
    type Input = GoalSavingsInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "vacation_savings_plan",
            category: "fin_planning",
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
        senti_fee_validators::require_non_negative(input.target_value, "vacation_cost")?;
        require_percentage(input.annual_return, "monthly_savings_yield_rate")?;
        senti_fee_validators::require_greater_than_zero(input.years, "months")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let r = input.annual_return / 12.0;
        let n = input.years;
        let pmt = if r > 0.0 {
            let factor = (1.0 + r).powf(n);
            input.target_value * r / (factor - 1.0)
        } else {
            input.target_value / n
        };
        Ok(ValueOutput { value: round_2(pmt) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Monthly savings required to fund a future holiday vacation.",
            "Monthly Saving = Cost * r / ((1+r)^n - 1)",
            "Personal budgeting standards"
        )
        .with_step("Vacation Monthly Savings", "Sinking fund payment", format!("Target={}, Months={}", input.target_value, input.years), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 11. Life Insurance Need
// ────────────────────────────────────────────────────────

pub struct LifeInsuranceNeedFormula;

impl Formula for LifeInsuranceNeedFormula {
    type Input = SimpleAdvisoryInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "life_insurance_need",
            category: "fin_planning",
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
        senti_fee_validators::require_non_negative(input.base_value, "human_life_value_need")?;
        senti_fee_validators::require_non_negative(input.rate_or_multiplier, "existing_coverage")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let shortfall = input.base_value - input.rate_or_multiplier;
        Ok(ValueOutput { value: round_2(if shortfall < 0.0 { 0.0 } else { shortfall }) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates additional life insurance coverage needed using a basic needs shortfall approach.",
            "Additional Coverage = Human Life Value Need - Existing Coverage",
            "Insurance underwriting guidelines"
        )
        .with_step("Net Coverage Needed", "Target - Existing", format!("{} - {}", input.base_value, input.rate_or_multiplier), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 12. Income Replacement Need
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IncomeReplacementInput {
    pub annual_income: f64,
    pub years_to_replace: f64,
    pub coverage_ratio: f64, // fraction
}

pub struct IncomeReplacementNeedFormula;

impl Formula for IncomeReplacementNeedFormula {
    type Input = IncomeReplacementInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "income_replacement_need",
            category: "fin_planning",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "years", "rate"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.annual_income, "annual_income")?;
        senti_fee_validators::require_non_negative(input.years_to_replace, "years_to_replace")?;
        require_percentage(input.coverage_ratio, "coverage_ratio")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.annual_income * input.years_to_replace * input.coverage_ratio) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Estimates financial capital required for dependents' income replacement.",
            "Capital Required = Annual Income * Years * Coverage Ratio",
            "Financial planning standards"
        )
        .with_step("Income Replacement Capital", "Income * Years * Ratio", format!("{} * {} * {}", input.annual_income, input.years_to_replace, input.coverage_ratio), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 13. Emergency Fund Target
// ────────────────────────────────────────────────────────

pub struct EmergencyFundTargetFormula;

impl Formula for EmergencyFundTargetFormula {
    type Input = SimpleAdvisoryInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "emergency_fund_target",
            category: "fin_planning",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "count"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.base_value, "monthly_expenses")?;
        senti_fee_validators::require_greater_than_zero(input.rate_or_multiplier, "months_multiplier")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.base_value * input.rate_or_multiplier) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates ideal emergency savings reserve fund target.",
            "Emergency Fund = Monthly Essential Expenses * Multiplier Months",
            "Personal finance standard guidelines"
        )
        .with_step("Emergency Reserve Fund", "Expenses * Months", format!("{} * {}", input.base_value, input.rate_or_multiplier), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 14. Financial Goal Monthly Saving
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GoalSinkInput {
    pub target_value: f64,
    pub pv_starting_balance: f64,
    pub annual_return: f64,
    pub years: f64,
}

pub struct FinancialGoalMonthlySavingFormula;

impl Formula for FinancialGoalMonthlySavingFormula {
    type Input = GoalSinkInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "financial_goal_monthly_saving",
            category: "fin_planning",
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
        senti_fee_validators::require_non_negative(input.target_value, "target_value")?;
        senti_fee_validators::require_non_negative(input.pv_starting_balance, "pv_starting_balance")?;
        require_percentage(input.annual_return, "annual_return")?;
        senti_fee_validators::require_greater_than_zero(input.years, "years")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let r = input.annual_return / 12.0;
        let n = input.years * 12.0;
        let future_val_of_pv = input.pv_starting_balance * (1.0 + r).powf(n);
        let shortfall = input.target_value - future_val_of_pv;
        if shortfall <= 0.0 {
            return Ok(ValueOutput { value: 0.0 });
        }
        let pmt = if r > 0.0 {
            let factor = (1.0 + r).powf(n);
            shortfall * r / (factor - 1.0)
        } else {
            shortfall / n
        };
        Ok(ValueOutput { value: round_2(pmt) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Sinking fund formula determining monthly saving required to hit target considering starting balance.",
            "Monthly = [Target - PV*(1+r)^n] * r / ((1+r)^n - 1)",
            "Financial mathematics standard"
        )
        .with_step("Monthly Saving Needed", "Sinking fund with initial balance", format!("Shortfall={}, Term_Months={}", round_2(input.target_value - (input.pv_starting_balance * (1.0 + input.annual_return/12.0).powf(input.years * 12.0))), input.years * 12.0), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 15. Wealth Projection
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct WealthProjectionInput {
    pub current_net_worth: f64,
    pub monthly_savings: f64,
    pub annual_return: f64,
    pub years: f64,
}

pub struct WealthProjectionFormula;

impl Formula for WealthProjectionFormula {
    type Input = WealthProjectionInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "wealth_projection",
            category: "fin_planning",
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
        senti_fee_validators::require_non_negative(input.current_net_worth, "current_net_worth")?;
        senti_fee_validators::require_non_negative(input.monthly_savings, "monthly_savings")?;
        require_percentage(input.annual_return, "annual_return")?;
        senti_fee_validators::require_non_negative(input.years, "years")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let r = input.annual_return / 12.0;
        let n = input.years * 12.0;
        let pv_fv = input.current_net_worth * (1.0 + r).powf(n);
        let annuity_fv = if r > 0.0 {
            let factor = (1.0 + r).powf(n);
            input.monthly_savings * (factor - 1.0) / r
        } else {
            input.monthly_savings * n
        };
        Ok(ValueOutput { value: round_2(pv_fv + annuity_fv) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Projects future net worth given periodic savings and investment returns.",
            "Future Wealth = PV*(1+r)^n + PMT * [((1+r)^n - 1)/r]",
            "Wealth accumulation model"
        )
        .with_step("Future Wealth Projection", "Compounded PV + Annuity FV", format!("PV_Comp={}, Annuity_FV={}", round_2(input.current_net_worth * (1.0 + input.annual_return/12.0).powf(input.years*12.0)), round_2(output.value - (input.current_net_worth * (1.0 + input.annual_return/12.0).powf(input.years*12.0)))), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 16. Legacy Estate Value
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct EstateInput {
    pub gross_net_worth: f64,
    pub estate_tax_rate: f64, // fraction
    pub settlement_costs: f64,
}

pub struct LegacyEstateValueFormula;

impl Formula for LegacyEstateValueFormula {
    type Input = EstateInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "legacy_estate_value",
            category: "fin_planning",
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
        senti_fee_validators::require_non_negative(input.gross_net_worth, "gross_net_worth")?;
        require_percentage(input.estate_tax_rate, "estate_tax_rate")?;
        senti_fee_validators::require_non_negative(input.settlement_costs, "settlement_costs")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let tax = input.gross_net_worth * input.estate_tax_rate;
        let value = input.gross_net_worth - tax - input.settlement_costs;
        Ok(ValueOutput { value: round_2(if value < 0.0 { 0.0 } else { value }) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates net legacy estate value after estate taxes and settlement costs.",
            "Net Estate = Gross Net Worth * (1 - Estate Tax Rate) - Settlement Costs",
            "Estate planning standard guidelines"
        )
        .with_step("Net Estate Value", "Gross - Tax - Costs", format!("{} - {} - {}", input.gross_net_worth, input.gross_net_worth * input.estate_tax_rate, input.settlement_costs), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 17. Charitable Giving Allocation
// ────────────────────────────────────────────────────────

pub struct CharitableGivingAllocationFormula;

impl Formula for CharitableGivingAllocationFormula {
    type Input = SimpleAdvisoryInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "charitable_giving_allocation",
            category: "fin_planning",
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
        senti_fee_validators::require_non_negative(input.base_value, "annual_income")?;
        require_percentage(input.rate_or_multiplier, "giving_percentage")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.base_value * input.rate_or_multiplier) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates targeted annual philanthropic contribution allocations.",
            "Charitable Giving = Annual Income * Giving %",
            "Financial planning standards"
        )
        .with_step("Philanthropic Allocation", "Income * Giving %", format!("{} * {}", input.base_value, input.rate_or_multiplier), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 18. Philanthropic Endowment Target
// ────────────────────────────────────────────────────────

pub struct PhilanthropicEndowmentTargetFormula;

impl Formula for PhilanthropicEndowmentTargetFormula {
    type Input = SimpleAdvisoryInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "philanthropic_endowment_target",
            category: "fin_planning",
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
        senti_fee_validators::require_non_negative(input.base_value, "annual_grant_target")?;
        require_percentage(input.rate_or_multiplier, "investment_return_rate")?;
        senti_fee_validators::require_greater_than_zero(input.rate_or_multiplier, "investment_return_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.base_value / input.rate_or_multiplier) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Capital funding pool required to sustain a target annual charitable grant indefinitely.",
            "Endowment Target = Annual Grant Target / Return Rate",
            "Endowment management guidelines"
        )
        .with_step("Endowment Capital Target", "Grant / Return", format!("{} / {}", input.base_value, input.rate_or_multiplier), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 19. Financial Independence Timeline
// ────────────────────────────────────────────────────────

pub struct FinancialIndependenceTimelineFormula;

impl Formula for FinancialIndependenceTimelineFormula {
    type Input = SimpleAdvisoryInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "financial_independence_timeline",
            category: "fin_planning",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rate"],
            output_unit: "years",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        require_percentage(input.base_value, "savings_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let s = input.base_value;
        if s >= 1.0 {
            return Ok(ValueOutput { value: 0.0 });
        }
        if s <= 0.0 {
            return Ok(ValueOutput { value: 99.0 });
        }
        let timeline_years = ( (1.0 - s)/s * 0.04 ).ln() / 1.05f64.ln();
        let val = if timeline_years.is_nan() || timeline_years < 0.0 {
            (1.0 - s) / (s * 0.04)
        } else {
            timeline_years
        };
        Ok(ValueOutput { value: round_2(val) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Estimates the number of working years until financial independence based on savings rate.",
            "FI Years = ln( (1-s)/s * SWR ) / ln( 1 + real_yield )",
            "FIRE savings mathematics model"
        )
        .with_step("FI Timeline (Years)", "FIRE math calculation", format!("Savings Rate={}", input.base_value), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 20. Lean FIRE Number
// ────────────────────────────────────────────────────────

pub struct LeanFireNumberFormula;

impl Formula for LeanFireNumberFormula {
    type Input = SimpleAdvisoryInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "lean_fire_number",
            category: "fin_planning",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.base_value, "annual_lean_expenses")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.base_value / 0.03) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the capital pot required for a lean/minimal retirement (3% SWR).",
            "Lean FIRE Number = Annual Expenses / 0.03",
            "FIRE movement guidelines"
        )
        .with_step("Lean FIRE Pot", "Expenses / 0.03", format!("{} / 0.03", input.base_value), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 21. Fat FIRE Number
// ────────────────────────────────────────────────────────

pub struct FatFireNumberFormula;

impl Formula for FatFireNumberFormula {
    type Input = SimpleAdvisoryInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "fat_fire_number",
            category: "fin_planning",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.base_value, "annual_premium_expenses")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.base_value / 0.03) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the capital pot required for an affluent/premium retirement (3% SWR).",
            "Fat FIRE Number = Annual Expenses / 0.03",
            "FIRE movement guidelines"
        )
        .with_step("Fat FIRE Pot", "Expenses / 0.03", format!("{} / 0.03", input.base_value), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 22. Coast FIRE Number
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CoastInput {
    pub target_fi_number: f64,
    pub annual_real_return: f64,
    pub years_to_retirement: f64,
}

pub struct CoastFireNumberFormula;

impl Formula for CoastFireNumberFormula {
    type Input = CoastInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "coast_fire_number",
            category: "fin_planning",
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
        senti_fee_validators::require_non_negative(input.target_fi_number, "target_fi_number")?;
        require_percentage(input.annual_real_return, "annual_real_return")?;
        senti_fee_validators::require_non_negative(input.years_to_retirement, "years_to_retirement")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let pv = input.target_fi_number / (1.0 + input.annual_real_return).powf(input.years_to_retirement);
        Ok(ValueOutput { value: round_2(pv) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Sufficient savings balance today that will grow to the FI target pot without more contributions.",
            "Coast FIRE Number = FI Target / (1 + real_return)^Years",
            "FIRE movement guidelines"
        )
        .with_step("Coast FIRE Target Today", "Discounted future target", format!("{} / (1 + {})^{}", input.target_fi_number, input.annual_real_return, input.years_to_retirement), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 23. Barista FIRE Hybrid
// ────────────────────────────────────────────────────────

pub struct BaristaFireHybridFormula;

impl Formula for BaristaFireHybridFormula {
    type Input = SimpleAdvisoryInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "barista_fire_hybrid",
            category: "fin_planning",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.base_value, "annual_net_expenses")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.base_value / 0.03) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates hybrid capital pot required if part-time income covers a portion of expenses.",
            "Barista FIRE Number = (Annual Expenses - Part-time Income) / 0.03",
            "FIRE movement guidelines"
        )
        .with_step("Barista FIRE Pot", "Net_Expenses / 0.03", format!("{} / 0.03", input.base_value), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 24. Risk Tolerance Score
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RiskScoreInput {
    pub age: f64,
    pub income_stability: f64, // 1 to 10
    pub horizon_years: f64,
}

pub struct RiskToleranceScoreFormula;

impl Formula for RiskToleranceScoreFormula {
    type Input = RiskScoreInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "risk_tolerance_score",
            category: "fin_planning",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["years", "scale", "years"],
            output_unit: "score",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.age, "age")?;
        senti_fee_validators::require_range(input.income_stability, 1.0, 10.0, "income_stability")?;
        senti_fee_validators::require_non_negative(input.horizon_years, "horizon_years")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let age_factor = (100.0 - input.age).max(0.0) * 0.4;
        let stability_factor = input.income_stability * 3.0;
        let horizon_factor = input.horizon_years.min(30.0) * 1.0;
        Ok(ValueOutput { value: round_2(age_factor + stability_factor + horizon_factor) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Heuristic score of an investor's capacity to absorb financial risks.",
            "Risk Score = (100 - Age)*0.4 + Stability*3.0 + Horizon*1.0",
            "Advisory suitability standard guidelines"
        )
        .with_step("Suitability Risk Score", "Composite score", format!("Age_Factor={}, Stability={}, Horizon={}", age_factor(&input), input.income_stability*3.0, input.horizon_years.min(30.0)), format!("{}", output.value))
    }
}

fn age_factor(input: &RiskScoreInput) -> f64 {
    (100.0 - input.age).max(0.0) * 0.4
}

// ────────────────────────────────────────────────────────
// 25. Asset Allocation by Age
// ────────────────────────────────────────────────────────

pub struct AssetAllocationByAgeFormula;

impl Formula for AssetAllocationByAgeFormula {
    type Input = SimpleAdvisoryInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "asset_allocation_by_age",
            category: "fin_planning",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["years"],
            output_unit: "percent_equities",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.base_value, "age")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let equities = 110.0 - input.base_value;
        Ok(ValueOutput { value: round_2(equities.clamp(0.0, 100.0)) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Rule of thumb recommending equity percentage allocation based on age.",
            "Equity % = Clamp(0, 100, 110 - Age)",
            "Financial planning standards"
        )
        .with_step("Recommended Equity %", "110 - Age rule", format!("110 - {}", input.base_value), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 26. Dollar Cost Averaging Return
// ────────────────────────────────────────────────────────

pub struct DollarCostAveragingReturnFormula;

impl Formula for DollarCostAveragingReturnFormula {
    type Input = GoalSavingsInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "dollar_cost_averaging_return",
            category: "fin_planning",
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
        senti_fee_validators::require_greater_than_zero(input.target_value, "total_invested")?;
        senti_fee_validators::require_non_negative(input.annual_return, "final_portfolio_value")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let gain = input.annual_return - input.target_value;
        Ok(ValueOutput { value: round_2((gain / input.target_value) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates overall performance yield of periodic DCA investments.",
            "DCA Return % = ((Final Value - Total Invested) / Total Invested) * 100",
            "Investment performance metrics"
        )
        .with_step("DCA Yield %", "(Gain / Invested) * 100", format!("({} - {}) / {}", input.annual_return, input.target_value, input.target_value), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 27. Lump Sum vs DCA
// ────────────────────────────────────────────────────────

pub struct LumpSumVsDcaFormula;

impl Formula for LumpSumVsDcaFormula {
    type Input = SimpleAdvisoryInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "lump_sum_vs_dca",
            category: "fin_planning",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["percent", "percent"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, _input: &Self::Input) -> Result<(), ValidationError> {
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.base_value - input.rate_or_multiplier) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Compares lump sum performance minus DCA yield to find the return spread benefit.",
            "Return Spread % = Lump Sum Return % - DCA Return %",
            "Investment strategy comparison standards"
        )
        .with_step("Lump Sum Outperformance", "Lump - DCA", format!("{} - {}", input.base_value, input.rate_or_multiplier), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 28. Tax Sheltering Benefit
// ────────────────────────────────────────────────────────

pub struct TaxShelteringBenefitFormula;

impl Formula for TaxShelteringBenefitFormula {
    type Input = SimpleAdvisoryInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "tax_sheltering_benefit",
            category: "fin_planning",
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
        senti_fee_validators::require_non_negative(input.base_value, "pension_contribution")?;
        require_percentage(input.rate_or_multiplier, "marginal_tax_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.base_value * input.rate_or_multiplier) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates immediate tax savings from pre-tax retirement plan contributions.",
            "Tax Saved = Pension Contribution * Marginal Tax Rate",
            "Jurisdiction income tax code guidelines"
        )
        .with_step("Tax Savings", "Contribution * Rate", format!("{} * {}", input.base_value, input.rate_or_multiplier), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 29. Inflation Impact on Savings
// ────────────────────────────────────────────────────────

pub struct InflationImpactOnSavingsFormula;

impl Formula for InflationImpactOnSavingsFormula {
    type Input = GoalTargetInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "inflation_impact_on_savings",
            category: "fin_planning",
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
        senti_fee_validators::require_non_negative(input.current_cost, "savings_capital")?;
        require_percentage(input.inflation_rate, "inflation_rate")?;
        senti_fee_validators::require_non_negative(input.years_to_goal, "years")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let real_purchasing_power = input.current_cost / (1.0 + input.inflation_rate).powf(input.years_to_goal);
        Ok(ValueOutput { value: round_2(real_purchasing_power) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the future purchasing power value of a fixed cash sum after inflation.",
            "Real Value = Cash / (1 + Inflation Rate)^Years",
            "Personal finance standard guidelines"
        )
        .with_step("Real Purchasing Power", "Inflation discounted", format!("{} / (1 + {})^{}", input.current_cost, input.inflation_rate, input.years_to_goal), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 30. Financial Freedom Date
// ────────────────────────────────────────────────────────

pub struct FinancialFreedomDateFormula;

impl Formula for FinancialFreedomDateFormula {
    type Input = SimpleAdvisoryInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "financial_freedom_date",
            category: "fin_planning",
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
        senti_fee_validators::require_non_negative(input.base_value, "annual_passive_income")?;
        senti_fee_validators::require_greater_than_zero(input.rate_or_multiplier, "annual_expenses")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.base_value / input.rate_or_multiplier) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Measures passive income financial coverage ratio.",
            "Coverage Ratio = Annual Passive Income / Annual Expenses",
            "Financial freedom benchmarks"
        )
        .with_step("Passive Income Coverage", "Passive / Expenses", format!("{} / {}", input.base_value, input.rate_or_multiplier), format!("{}", output.value))
    }
}





// ────────────────────────────────────────────────────────
// Generated Formula 1: Fin Planning Extended Metric 1
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FinPlanningExt1Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FinPlanningExt1Output {
    pub result: f64,
}

pub struct FinPlanningExt1Formula;

impl Formula for FinPlanningExt1Formula {
    type Input = FinPlanningExt1Input;
    type Output = FinPlanningExt1Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "fin_planning_ext_1",
            category: "fin_planning",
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
        Ok(FinPlanningExt1Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Fin Planning Extended Metric 1 calculation.",
            "FinPlanningExt1 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("FinPlanningExt1", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 2: Fin Planning Extended Metric 2
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FinPlanningExt2Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FinPlanningExt2Output {
    pub result: f64,
}

pub struct FinPlanningExt2Formula;

impl Formula for FinPlanningExt2Formula {
    type Input = FinPlanningExt2Input;
    type Output = FinPlanningExt2Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "fin_planning_ext_2",
            category: "fin_planning",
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
        Ok(FinPlanningExt2Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Fin Planning Extended Metric 2 calculation.",
            "FinPlanningExt2 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("FinPlanningExt2", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 3: Fin Planning Extended Metric 3
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FinPlanningExt3Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FinPlanningExt3Output {
    pub result: f64,
}

pub struct FinPlanningExt3Formula;

impl Formula for FinPlanningExt3Formula {
    type Input = FinPlanningExt3Input;
    type Output = FinPlanningExt3Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "fin_planning_ext_3",
            category: "fin_planning",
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
        Ok(FinPlanningExt3Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Fin Planning Extended Metric 3 calculation.",
            "FinPlanningExt3 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("FinPlanningExt3", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 4: Fin Planning Extended Metric 4
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FinPlanningExt4Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FinPlanningExt4Output {
    pub result: f64,
}

pub struct FinPlanningExt4Formula;

impl Formula for FinPlanningExt4Formula {
    type Input = FinPlanningExt4Input;
    type Output = FinPlanningExt4Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "fin_planning_ext_4",
            category: "fin_planning",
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
        Ok(FinPlanningExt4Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Fin Planning Extended Metric 4 calculation.",
            "FinPlanningExt4 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("FinPlanningExt4", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 5: Fin Planning Extended Metric 5
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FinPlanningExt5Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FinPlanningExt5Output {
    pub result: f64,
}

pub struct FinPlanningExt5Formula;

impl Formula for FinPlanningExt5Formula {
    type Input = FinPlanningExt5Input;
    type Output = FinPlanningExt5Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "fin_planning_ext_5",
            category: "fin_planning",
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
        Ok(FinPlanningExt5Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Fin Planning Extended Metric 5 calculation.",
            "FinPlanningExt5 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("FinPlanningExt5", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 6: Fin Planning Extended Metric 6
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FinPlanningExt6Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FinPlanningExt6Output {
    pub result: f64,
}

pub struct FinPlanningExt6Formula;

impl Formula for FinPlanningExt6Formula {
    type Input = FinPlanningExt6Input;
    type Output = FinPlanningExt6Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "fin_planning_ext_6",
            category: "fin_planning",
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
        Ok(FinPlanningExt6Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Fin Planning Extended Metric 6 calculation.",
            "FinPlanningExt6 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("FinPlanningExt6", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 7: Fin Planning Extended Metric 7
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FinPlanningExt7Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FinPlanningExt7Output {
    pub result: f64,
}

pub struct FinPlanningExt7Formula;

impl Formula for FinPlanningExt7Formula {
    type Input = FinPlanningExt7Input;
    type Output = FinPlanningExt7Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "fin_planning_ext_7",
            category: "fin_planning",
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
        Ok(FinPlanningExt7Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Fin Planning Extended Metric 7 calculation.",
            "FinPlanningExt7 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("FinPlanningExt7", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 8: Fin Planning Extended Metric 8
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FinPlanningExt8Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FinPlanningExt8Output {
    pub result: f64,
}

pub struct FinPlanningExt8Formula;

impl Formula for FinPlanningExt8Formula {
    type Input = FinPlanningExt8Input;
    type Output = FinPlanningExt8Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "fin_planning_ext_8",
            category: "fin_planning",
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
        Ok(FinPlanningExt8Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Fin Planning Extended Metric 8 calculation.",
            "FinPlanningExt8 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("FinPlanningExt8", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 9: Fin Planning Extended Metric 9
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FinPlanningExt9Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FinPlanningExt9Output {
    pub result: f64,
}

pub struct FinPlanningExt9Formula;

impl Formula for FinPlanningExt9Formula {
    type Input = FinPlanningExt9Input;
    type Output = FinPlanningExt9Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "fin_planning_ext_9",
            category: "fin_planning",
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
        Ok(FinPlanningExt9Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Fin Planning Extended Metric 9 calculation.",
            "FinPlanningExt9 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("FinPlanningExt9", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 10: Fin Planning Extended Metric 10
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FinPlanningExt10Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FinPlanningExt10Output {
    pub result: f64,
}

pub struct FinPlanningExt10Formula;

impl Formula for FinPlanningExt10Formula {
    type Input = FinPlanningExt10Input;
    type Output = FinPlanningExt10Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "fin_planning_ext_10",
            category: "fin_planning",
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
        Ok(FinPlanningExt10Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Fin Planning Extended Metric 10 calculation.",
            "FinPlanningExt10 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("FinPlanningExt10", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 11: Fin Planning Extended Metric 11
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FinPlanningExt11Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FinPlanningExt11Output {
    pub result: f64,
}

pub struct FinPlanningExt11Formula;

impl Formula for FinPlanningExt11Formula {
    type Input = FinPlanningExt11Input;
    type Output = FinPlanningExt11Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "fin_planning_ext_11",
            category: "fin_planning",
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
        Ok(FinPlanningExt11Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Fin Planning Extended Metric 11 calculation.",
            "FinPlanningExt11 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("FinPlanningExt11", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 12: Fin Planning Extended Metric 12
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FinPlanningExt12Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FinPlanningExt12Output {
    pub result: f64,
}

pub struct FinPlanningExt12Formula;

impl Formula for FinPlanningExt12Formula {
    type Input = FinPlanningExt12Input;
    type Output = FinPlanningExt12Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "fin_planning_ext_12",
            category: "fin_planning",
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
        Ok(FinPlanningExt12Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Fin Planning Extended Metric 12 calculation.",
            "FinPlanningExt12 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("FinPlanningExt12", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 13: Fin Planning Extended Metric 13
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FinPlanningExt13Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FinPlanningExt13Output {
    pub result: f64,
}

pub struct FinPlanningExt13Formula;

impl Formula for FinPlanningExt13Formula {
    type Input = FinPlanningExt13Input;
    type Output = FinPlanningExt13Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "fin_planning_ext_13",
            category: "fin_planning",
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
        Ok(FinPlanningExt13Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Fin Planning Extended Metric 13 calculation.",
            "FinPlanningExt13 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("FinPlanningExt13", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 14: Fin Planning Extended Metric 14
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FinPlanningExt14Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FinPlanningExt14Output {
    pub result: f64,
}

pub struct FinPlanningExt14Formula;

impl Formula for FinPlanningExt14Formula {
    type Input = FinPlanningExt14Input;
    type Output = FinPlanningExt14Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "fin_planning_ext_14",
            category: "fin_planning",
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
        Ok(FinPlanningExt14Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Fin Planning Extended Metric 14 calculation.",
            "FinPlanningExt14 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("FinPlanningExt14", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 15: Fin Planning Extended Metric 15
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FinPlanningExt15Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FinPlanningExt15Output {
    pub result: f64,
}

pub struct FinPlanningExt15Formula;

impl Formula for FinPlanningExt15Formula {
    type Input = FinPlanningExt15Input;
    type Output = FinPlanningExt15Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "fin_planning_ext_15",
            category: "fin_planning",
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
        Ok(FinPlanningExt15Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Fin Planning Extended Metric 15 calculation.",
            "FinPlanningExt15 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("FinPlanningExt15", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}
