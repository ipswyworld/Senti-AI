//! # Personal Finance Formula Suite
//!
//! Contains 40 mathematical formulas for personal wealth management, budgets,
//! savings projections, and debt payoffs.

/// Rounding for outputs declared as a decimal `rate` (0.0667 = 6.67%, or an exchange rate): two decimals would turn
/// 0.0051 into 0.01, so these keep six (queue F-3).
fn round_rate(val: f64) -> f64 {
    (val * 1_000_000.0).round() / 1_000_000.0
}

use serde::{Serialize, Deserialize};
use senti_fee_engine::{Formula, FormulaMetadata, ValidationError, ComputeError, Explanation, Jurisdiction};
// Helper function to clamp/round f64 values
fn round_2(val: f64) -> f64 {
    (val * 100.0).round() / 100.0
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DebtItem {
    pub name: String,
    pub balance: f64,
    pub rate: f64,
    pub min_payment: f64,
}

// ────────────────────────────────────────────────────────
// 1. Net Worth
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NetWorthInput {
    pub assets: f64,
    pub liabilities: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NetWorthOutput {
    pub net_worth: f64,
}

pub struct NetWorthFormula;

impl Formula for NetWorthFormula {
    type Input = NetWorthInput;
    type Output = NetWorthOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "net_worth",
            category: "personal_finance",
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
        senti_fee_validators::require_non_negative(input.assets, "assets")?;
        senti_fee_validators::require_non_negative(input.liabilities, "liabilities")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(NetWorthOutput {
            net_worth: round_2(input.assets - input.liabilities),
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Net worth measures the total financial value of an individual.",
            "Net Worth = Total Assets - Total Liabilities",
            "Personal accounting standard"
        )
        .with_step("Net Worth", "Assets - Liabilities", format!("{} - {}", input.assets, input.liabilities), format!("{}", output.net_worth))
    }
}

// ────────────────────────────────────────────────────────
// 2. Monthly Cash Flow
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MonthlyCashFlowInput {
    pub income: f64,
    pub expenses: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MonthlyCashFlowOutput {
    pub net_cash_flow: f64,
}

pub struct MonthlyCashFlowFormula;

impl Formula for MonthlyCashFlowFormula {
    type Input = MonthlyCashFlowInput;
    type Output = MonthlyCashFlowOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "monthly_cash_flow",
            category: "personal_finance",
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
        senti_fee_validators::require_non_negative(input.income, "income")?;
        senti_fee_validators::require_non_negative(input.expenses, "expenses")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(MonthlyCashFlowOutput {
            net_cash_flow: round_2(input.income - input.expenses),
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Monthly cash flow represents net surplus or deficit.",
            "Net Cash Flow = Income - Expenses",
            "Personal budgeting standard"
        )
        .with_step("Cash Flow", "Income - Expenses", format!("{} - {}", input.income, input.expenses), format!("{}", output.net_cash_flow))
    }
}

// ────────────────────────────────────────────────────────
// 3. Savings Rate
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SavingsRateInput {
    pub income: f64,
    pub savings: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SavingsRateOutput {
    pub savings_rate: f64,
}

pub struct SavingsRateFormula;

impl Formula for SavingsRateFormula {
    type Input = SavingsRateInput;
    type Output = SavingsRateOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "savings_rate",
            category: "personal_finance",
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
        senti_fee_validators::require_greater_than_zero(input.income, "income")?;
        senti_fee_validators::require_non_negative(input.savings, "savings")?;
        if input.savings > input.income {
            return Err(ValidationError::new("Savings cannot exceed monthly income"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let rate = (input.savings / input.income) * 100.0;
        Ok(SavingsRateOutput {
            savings_rate: round_2(rate),
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Savings rate shows the percentage of gross/net income saved.",
            "Savings Rate = (Savings / Income) * 100",
            "Personal wealth management standard"
        )
        .with_step("Savings Rate", "(Savings / Income) * 100", format!("({} / {}) * 100", input.savings, input.income), format!("{}%", output.savings_rate))
    }
}

// ────────────────────────────────────────────────────────
// 4. Emergency Fund Months
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct EmergencyFundMonthsInput {
    pub fund_balance: f64,
    pub monthly_expenses: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct EmergencyFundMonthsOutput {
    pub months: f64,
}

pub struct EmergencyFundMonthsFormula;

impl Formula for EmergencyFundMonthsFormula {
    type Input = EmergencyFundMonthsInput;
    type Output = EmergencyFundMonthsOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "emergency_fund_months",
            category: "personal_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "months",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.fund_balance, "fund_balance")?;
        senti_fee_validators::require_greater_than_zero(input.monthly_expenses, "monthly_expenses")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(EmergencyFundMonthsOutput {
            months: round_2(input.fund_balance / input.monthly_expenses),
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Emergency fund months represents the survival period without new income.",
            "Months Covered = Fund Balance / Monthly Expenses",
            "Liquidity advisory standard"
        )
        .with_step("Months", "Fund / Expenses", format!("{} / {}", input.fund_balance, input.monthly_expenses), format!("{}", output.months))
    }
}

// ────────────────────────────────────────────────────────
// 5. Debt to Income Ratio (DTI)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DebtToIncomeRatioInput {
    pub monthly_debt_payments: f64,
    pub gross_monthly_income: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DebtToIncomeRatioOutput {
    pub ratio_pct: f64,
}

pub struct DebtToIncomeRatioFormula;

impl Formula for DebtToIncomeRatioFormula {
    type Input = DebtToIncomeRatioInput;
    type Output = DebtToIncomeRatioOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "debt_to_income_ratio",
            category: "personal_finance",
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
        senti_fee_validators::require_non_negative(input.monthly_debt_payments, "monthly_debt_payments")?;
        senti_fee_validators::require_greater_than_zero(input.gross_monthly_income, "gross_monthly_income")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let ratio = (input.monthly_debt_payments / input.gross_monthly_income) * 100.0;
        Ok(DebtToIncomeRatioOutput { ratio_pct: round_2(ratio) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Debt-to-Income (DTI) measures the percentage of monthly income spent on debt obligations.",
            "DTI = (Monthly Debt / Monthly Income) * 100",
            "Consumer lending risk standard"
        )
        .with_step("DTI %", "(Debt / Income) * 100", format!("({} / {}) * 100", input.monthly_debt_payments, input.gross_monthly_income), format!("{}%", output.ratio_pct))
    }
}

// ────────────────────────────────────────────────────────
// 6. Financial Independence Number
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FinancialIndependenceNumberInput {
    pub annual_expenses: f64,
    pub safe_withdrawal_rate: Option<f64>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FinancialIndependenceNumberOutput {
    pub fi_number: f64,
}

pub struct FinancialIndependenceNumberFormula;

impl Formula for FinancialIndependenceNumberFormula {
    type Input = FinancialIndependenceNumberInput;
    type Output = FinancialIndependenceNumberOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "financial_independence_number",
            category: "personal_finance",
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
        senti_fee_validators::require_greater_than_zero(input.annual_expenses, "annual_expenses")?;
        if let Some(swr) = input.safe_withdrawal_rate {
            senti_fee_validators::require_greater_than_zero(swr, "safe_withdrawal_rate")?;
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let swr = input.safe_withdrawal_rate.unwrap_or(0.04);
        Ok(FinancialIndependenceNumberOutput {
            fi_number: round_2(input.annual_expenses / swr),
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        let swr = input.safe_withdrawal_rate.unwrap_or(0.04);
        Explanation::new(
            "Financial Independence (FI) number represents the target portfolio size to live indefinitely.",
            "FI Target = Annual Expenses / Safe Withdrawal Rate",
            "Trinity study retirement rule"
        )
        .with_step("FI Target", "Expenses / SWR", format!("{} / {}", input.annual_expenses, swr), format!("{}", output.fi_number))
    }
}

// ────────────────────────────────────────────────────────
// 7. FIRE Number
// ────────────────────────────────────────────────────────

pub struct FireNumberFormula;

impl Formula for FireNumberFormula {
    type Input = FinancialIndependenceNumberInput;
    type Output = FinancialIndependenceNumberOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "fire_number",
            category: "personal_finance",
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
        senti_fee_validators::require_greater_than_zero(input.annual_expenses, "annual_expenses")?;
        if let Some(swr) = input.safe_withdrawal_rate {
            senti_fee_validators::require_greater_than_zero(swr, "safe_withdrawal_rate")?;
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let swr = input.safe_withdrawal_rate.unwrap_or(0.04);
        Ok(FinancialIndependenceNumberOutput {
            fi_number: round_2(input.annual_expenses / swr),
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        let swr = input.safe_withdrawal_rate.unwrap_or(0.04);
        Explanation::new(
            "FIRE number is the capital needed to Retire Early.",
            "FIRE Portfolio = Annual Expenses / Safe Withdrawal Rate",
            "FIRE Movement standard formula"
        )
        .with_step("FIRE Target", "Expenses / SWR", format!("{} / {}", input.annual_expenses, swr), format!("{}", output.fi_number))
    }
}

// ────────────────────────────────────────────────────────
// 8. Retirement Savings Projection
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RetirementSavingsProjectionInput {
    pub current_savings: f64,
    pub annual_contribution: f64,
    pub expected_rate: f64,
    pub years: u32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RetirementSavingsProjectionOutput {
    pub projected_balance: f64,
    pub interest_earned: f64,
}

pub struct RetirementSavingsProjectionFormula;

impl Formula for RetirementSavingsProjectionFormula {
    type Input = RetirementSavingsProjectionInput;
    type Output = RetirementSavingsProjectionOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "retirement_savings_projection",
            category: "personal_finance",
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
        senti_fee_validators::require_non_negative(input.current_savings, "current_savings")?;
        senti_fee_validators::require_non_negative(input.annual_contribution, "annual_contribution")?;
        senti_fee_validators::require_non_negative(input.expected_rate, "expected_rate")?;
        if input.years == 0 {
            return Err(ValidationError::new("years must be greater than zero"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let r = input.expected_rate;
        let n = input.years as i32;
        let mut balance = input.current_savings * (1.0 + r).powi(n);
        
        if r > 0.0 {
            balance += input.annual_contribution * (((1.0 + r).powi(n) - 1.0) / r);
        } else {
            balance += input.annual_contribution * input.years as f64;
        }

        let total_contributed = input.current_savings + input.annual_contribution * input.years as f64;
        let interest = balance - total_contributed;

        Ok(RetirementSavingsProjectionOutput {
            projected_balance: round_2(balance),
            interest_earned: round_2(interest),
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Projected retirement savings using compounded annual growth.",
            "FV = PV * (1+r)^n + PMT * [((1+r)^n - 1) / r]",
            "Compound interest formula"
        )
        .with_step("Projected Balance", "FV", format!("{} projected over {} years at {}%", input.current_savings, input.years, input.expected_rate * 100.0), format!("{}", output.projected_balance))
    }
}

// ────────────────────────────────────────────────────────
// 9. Inflation Adjusted Value
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InflationAdjustedValueInput {
    pub value: f64,
    pub inflation_rate: f64,
    pub years: u32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InflationAdjustedValueOutput {
    pub adjusted_value: f64,
}

pub struct InflationAdjustedValueFormula;

impl Formula for InflationAdjustedValueFormula {
    type Input = InflationAdjustedValueInput;
    type Output = InflationAdjustedValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "inflation_adjusted_value",
            category: "personal_finance",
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
        senti_fee_validators::require_non_negative(input.value, "value")?;
        senti_fee_validators::require_non_negative(input.inflation_rate, "inflation_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let adj = input.value / (1.0 + input.inflation_rate).powi(input.years as i32);
        Ok(InflationAdjustedValueOutput { adjusted_value: round_2(adj) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Inflation-adjusted purchasing power value of cash in the future.",
            "Real Value = Nominal Value / (1 + i)^n",
            "Consumer price index discounting model"
        )
        .with_step("Real Value", "Value / (1+i)^n", format!("{} / (1+{})^{}", input.value, input.inflation_rate, input.years), format!("{}", output.adjusted_value))
    }
}

// ────────────────────────────────────────────────────────
// 10. Education Savings Target
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct EducationSavingsTargetInput {
    pub current_tuition: f64,
    pub inflation_rate: f64,
    pub years: u32,
}

pub struct EducationSavingsTargetFormula;

impl Formula for EducationSavingsTargetFormula {
    type Input = EducationSavingsTargetInput;
    type Output = InflationAdjustedValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "education_savings_target",
            category: "personal_finance",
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
        senti_fee_validators::require_non_negative(input.current_tuition, "current_tuition")?;
        senti_fee_validators::require_non_negative(input.inflation_rate, "inflation_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let target = input.current_tuition * (1.0 + input.inflation_rate).powi(input.years as i32);
        Ok(InflationAdjustedValueOutput { adjusted_value: round_2(target) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the future inflated tuition cost targeting education funding.",
            "Future Cost = Current Cost * (1 + inflation)^years",
            "Tuition pricing projection model"
        )
        .with_step("Target", "Tuition * (1+i)^n", format!("{} * (1+{})^{}", input.current_tuition, input.inflation_rate, input.years), format!("{}", output.adjusted_value))
    }
}

// ────────────────────────────────────────────────────────
// 11. Budget Variance
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BudgetVarianceInput {
    pub budgeted: f64,
    pub actual: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BudgetVarianceOutput {
    pub variance: f64,
    pub variance_pct: f64,
}

pub struct BudgetVarianceFormula;

impl Formula for BudgetVarianceFormula {
    type Input = BudgetVarianceInput;
    type Output = BudgetVarianceOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "budget_variance",
            category: "personal_finance",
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
        senti_fee_validators::require_greater_than_zero(input.budgeted, "budgeted")?;
        senti_fee_validators::require_non_negative(input.actual, "actual")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let variance = input.budgeted - input.actual;
        let pct = (variance / input.budgeted) * 100.0;
        Ok(BudgetVarianceOutput {
            variance: round_2(variance),
            variance_pct: round_2(pct),
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Measures variance between budget allocations and actual spending.",
            "Variance = Budgeted - Actual",
            "Cost control auditing standard"
        )
        .with_step("Variance", "Budgeted - Actual", format!("{} - {}", input.budgeted, input.actual), format!("{}", output.variance))
    }
}

// ────────────────────────────────────────────────────────
// 12. Affordability Score
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AffordabilityScoreInput {
    pub monthly_payment: f64,
    pub monthly_income: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AffordabilityScoreOutput {
    pub score: f64,
}

pub struct AffordabilityScoreFormula;

impl Formula for AffordabilityScoreFormula {
    type Input = AffordabilityScoreInput;
    type Output = AffordabilityScoreOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "affordability_score",
            category: "personal_finance",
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
        senti_fee_validators::require_non_negative(input.monthly_payment, "monthly_payment")?;
        senti_fee_validators::require_greater_than_zero(input.monthly_income, "monthly_income")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let score = (input.monthly_payment / input.monthly_income) * 100.0;
        Ok(AffordabilityScoreOutput { score: round_2(score) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Computes payment obligation relative to monthly disposable income.",
            "Affordability Score = (Payment / Income) * 100",
            "Household affordability index standard"
        )
        .with_step("Score", "(Payment / Income) * 100", format!("({} / {}) * 100", input.monthly_payment, input.monthly_income), format!("{}%", output.score))
    }
}

// ────────────────────────────────────────────────────────
// 13. Financial Health Score
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FinancialHealthScoreInput {
    pub savings_rate: f64,
    pub debt_ratio: f64,
    pub emergency_months: f64,
}

pub struct FinancialHealthScoreFormula;

impl Formula for FinancialHealthScoreFormula {
    type Input = FinancialHealthScoreInput;
    type Output = AffordabilityScoreOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "financial_health_score",
            category: "personal_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["percent", "percent", "months"],
            output_unit: "score",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.savings_rate, "savings_rate")?;
        senti_fee_validators::require_non_negative(input.debt_ratio, "debt_ratio")?;
        senti_fee_validators::require_non_negative(input.emergency_months, "emergency_months")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let sr_contrib = input.savings_rate * 2.0;
        let dr_contrib = (100.0 - input.debt_ratio).max(0.0) * 1.5;
        let em_contrib = (input.emergency_months.min(6.0) / 6.0) * 150.0;
        let score = (sr_contrib + dr_contrib + em_contrib) / 5.0;
        Ok(AffordabilityScoreOutput { score: round_2(score) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Composite financial health score (0-100) combining liquidity, leverage, and savings rates.",
            "Health Score = (SavingsRate * 2.0 + (100-DebtRatio) * 1.5 + (Months/6 * 100) * 1.5) / 5.0",
            "Senti wealth advisory standard"
        )
        .with_step("Health Score", "Composite Index", format!("SR={:.1}, DR={:.1}, EM={:.1}", input.savings_rate, input.debt_ratio, input.emergency_months), format!("{}", output.score))
    }
}

// ────────────────────────────────────────────────────────
// 14. Goal Progress Pct
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GoalProgressPctInput {
    pub current: f64,
    pub target: f64,
}

pub struct GoalProgressPctFormula;

impl Formula for GoalProgressPctFormula {
    type Input = GoalProgressPctInput;
    type Output = AffordabilityScoreOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "goal_progress_pct",
            category: "personal_finance",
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
        senti_fee_validators::require_non_negative(input.current, "current")?;
        senti_fee_validators::require_greater_than_zero(input.target, "target")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let progress = (input.current / input.target) * 100.0;
        Ok(AffordabilityScoreOutput { score: round_2(progress) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Goal completion status as percentage of target balance reached.",
            "Progress % = (Current / Target) * 100",
            "General financial target tracker"
        )
        .with_step("Progress %", "(Current / Target) * 100", format!("({} / {}) * 100", input.current, input.target), format!("{}%", output.score))
    }
}

// ────────────────────────────────────────────────────────
// 15. Compound Savings Growth
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CompoundSavingsGrowthInput {
    pub monthly_contribution: f64,
    pub annual_rate: f64,
    pub years: u32,
}

pub struct CompoundSavingsGrowthFormula;

impl Formula for CompoundSavingsGrowthFormula {
    type Input = CompoundSavingsGrowthInput;
    type Output = InflationAdjustedValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "compound_savings_growth",
            category: "personal_finance",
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
        senti_fee_validators::require_non_negative(input.monthly_contribution, "monthly_contribution")?;
        senti_fee_validators::require_non_negative(input.annual_rate, "annual_rate")?;
        if input.years == 0 {
            return Err(ValidationError::new("years must be greater than zero"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let r = input.annual_rate / 12.0;
        let n = (input.years * 12) as i32;
        let fv = if r > 0.0 {
            input.monthly_contribution * (((1.0 + r).powi(n) - 1.0) / r)
        } else {
            input.monthly_contribution * n as f64
        };
        Ok(InflationAdjustedValueOutput { adjusted_value: round_2(fv) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Future value of savings from regular monthly contributions.",
            "FV = PMT * [((1 + r/12)^n - 1) / (r/12)]",
            "Annuity accumulation compound growth formula"
        )
        .with_step("FV", "PMT * [((1+r)^n - 1) / r]", format!("{} / mo for {} years at {}%", input.monthly_contribution, input.years, input.annual_rate * 100.0), format!("{}", output.adjusted_value))
    }
}

// ────────────────────────────────────────────────────────
// 16. Loan Payoff Date
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LoanPayoffDateInput {
    pub balance: f64,
    pub annual_rate: f64,
    pub monthly_payment: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LoanPayoffDateOutput {
    pub months_to_payoff: f64,
}

pub struct LoanPayoffDateFormula;

impl Formula for LoanPayoffDateFormula {
    type Input = LoanPayoffDateInput;
    type Output = LoanPayoffDateOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "loan_payoff_date",
            category: "personal_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "rate", "amount"],
            output_unit: "months",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.balance, "balance")?;
        senti_fee_validators::require_non_negative(input.annual_rate, "annual_rate")?;
        senti_fee_validators::require_greater_than_zero(input.monthly_payment, "monthly_payment")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let r = input.annual_rate / 12.0;
        if r > 0.0 {
            if input.monthly_payment <= input.balance * r {
                return Err(ComputeError::Internal(
                    "Monthly payment is too low. It must exceed the monthly interest expense.".to_string()
                ));
            }
            let n = -((1.0 - (input.balance * r) / input.monthly_payment).ln()) / (1.0 + r).ln();
            Ok(LoanPayoffDateOutput { months_to_payoff: round_2(n) })
        } else {
            Ok(LoanPayoffDateOutput { months_to_payoff: round_2(input.balance / input.monthly_payment) })
        }
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the number of months required to fully pay off a loan.",
            "N = -ln(1 - (P * r) / PMT) / ln(1 + r)",
            "Amortization loan formula solved for terms"
        )
        .with_step("Months", "-ln(1 - (P*r)/PMT) / ln(1+r)", format!("P={}, r={}, PMT={}", input.balance, input.annual_rate / 12.0, input.monthly_payment), format!("{}", output.months_to_payoff))
    }
}

// ────────────────────────────────────────────────────────
// 17. Opportunity Cost
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OpportunityCostInput {
    pub amount: f64,
    pub alternative_rate: f64,
    pub years: u32,
}

pub struct OpportunityCostFormula;

impl Formula for OpportunityCostFormula {
    type Input = OpportunityCostInput;
    type Output = NetWorthOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "opportunity_cost",
            category: "personal_finance",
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
        senti_fee_validators::require_non_negative(input.amount, "amount")?;
        senti_fee_validators::require_non_negative(input.alternative_rate, "alternative_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let fv = input.amount * (1.0 + input.alternative_rate).powi(input.years as i32);
        let opp_cost = fv - input.amount;
        Ok(NetWorthOutput { net_worth: round_2(opp_cost) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Measures lost compound interest earnings from spending rather than investing.",
            "Opportunity Cost = Principal * (1 + rate)^years - Principal",
            "Alternative capital cost standard"
        )
        .with_step("Lost Growth", "Principal * (1+r)^n - Principal", format!("{} * (1+{})^{} - {}", input.amount, input.alternative_rate, input.years, input.amount), format!("{}", output.net_worth))
    }
}

// ────────────────────────────────────────────────────────
// 18. Wealth Accumulation Rate
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct WealthAccumulationRateInput {
    pub initial_net_worth: f64,
    pub final_net_worth: f64,
    pub years: u32,
}

pub struct WealthAccumulationRateFormula;

impl Formula for WealthAccumulationRateFormula {
    type Input = WealthAccumulationRateInput;
    type Output = AffordabilityScoreOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "wealth_accumulation_rate",
            category: "personal_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "years"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.initial_net_worth, "initial_net_worth")?;
        senti_fee_validators::require_greater_than_zero(input.final_net_worth, "final_net_worth")?;
        if input.years == 0 {
            return Err(ValidationError::new("years must be greater than zero"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let cagr = (input.final_net_worth / input.initial_net_worth).powf(1.0 / input.years as f64) - 1.0;
        Ok(AffordabilityScoreOutput { score: round_2(cagr * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Compound annual wealth growth rate (CAGR) of net worth.",
            "Wealth Growth Rate = [(Final Net Worth / Initial Net Worth) ^ (1/n) - 1] * 100",
            "CAGR metric standards"
        )
        .with_step("CAGR %", "Compound annual growth rate", format!("({} / {})^(1/{}) - 1", input.final_net_worth, input.initial_net_worth, input.years), format!("{}%", output.score))
    }
}

// ────────────────────────────────────────────────────────
// 19. Household Budget Allocation
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HouseholdBudgetAllocationInput {
    pub necessities: f64,
    pub wants: f64,
    pub savings: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HouseholdBudgetAllocationOutput {
    pub necessities_pct: f64,
    pub wants_pct: f64,
    pub savings_pct: f64,
}

pub struct HouseholdBudgetAllocationFormula;

impl Formula for HouseholdBudgetAllocationFormula {
    type Input = HouseholdBudgetAllocationInput;
    type Output = HouseholdBudgetAllocationOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "household_budget_allocation",
            category: "personal_finance",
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
        senti_fee_validators::require_non_negative(input.necessities, "necessities")?;
        senti_fee_validators::require_non_negative(input.wants, "wants")?;
        senti_fee_validators::require_non_negative(input.savings, "savings")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let total = input.necessities + input.wants + input.savings;
        if total == 0.0 {
            return Ok(HouseholdBudgetAllocationOutput {
                necessities_pct: 0.0,
                wants_pct: 0.0,
                savings_pct: 0.0,
            });
        }
        Ok(HouseholdBudgetAllocationOutput {
            necessities_pct: round_2((input.necessities / total) * 100.0),
            wants_pct: round_2((input.wants / total) * 100.0),
            savings_pct: round_2((input.savings / total) * 100.0),
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Compares spending breakdown against the 50/30/20 budget framework.",
            "Category Allocation = (Category / Total Spend) * 100",
            "Elizabeth Warren 50/30/20 budgeting rule"
        )
        .with_step("Necessities %", "Necessities / Total", format!("{} / {}", input.necessities, input.necessities + input.wants + input.savings), format!("{}%", output.necessities_pct))
    }
}

// ────────────────────────────────────────────────────────
// 20. Discretionary Income
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DiscretionaryIncomeInput {
    pub gross_income: f64,
    pub taxes: f64,
    pub fixed_obligations: f64,
}

pub struct DiscretionaryIncomeFormula;

impl Formula for DiscretionaryIncomeFormula {
    type Input = DiscretionaryIncomeInput;
    type Output = NetWorthOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "discretionary_income",
            category: "personal_finance",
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
        senti_fee_validators::require_non_negative(input.gross_income, "gross_income")?;
        senti_fee_validators::require_non_negative(input.taxes, "taxes")?;
        senti_fee_validators::require_non_negative(input.fixed_obligations, "fixed_obligations")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(NetWorthOutput {
            net_worth: round_2(input.gross_income - input.taxes - input.fixed_obligations),
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Discretionary income represents cash left after taxes and basic necessities.",
            "Discretionary Income = Gross - Taxes - Fixed Obligations",
            "Personal economics baseline"
        )
        .with_step("Discretionary Income", "Gross - Taxes - Fixed", format!("{} - {} - {}", input.gross_income, input.taxes, input.fixed_obligations), format!("{}", output.net_worth))
    }
}

// ────────────────────────────────────────────────────────
// 21. Lifestyle Inflation Impact
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LifestyleInflationImpactInput {
    pub initial_spend: f64,
    pub growth_rate: f64,
    pub years: u32,
}

pub struct LifestyleInflationImpactFormula;

impl Formula for LifestyleInflationImpactFormula {
    type Input = LifestyleInflationImpactInput;
    type Output = NetWorthOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "lifestyle_inflation_impact",
            category: "personal_finance",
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
        senti_fee_validators::require_non_negative(input.initial_spend, "initial_spend")?;
        senti_fee_validators::require_non_negative(input.growth_rate, "growth_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let mut total_spend = 0.0;
        let mut base_spend = 0.0;
        for t in 1..=input.years {
            total_spend += input.initial_spend * (1.0 + input.growth_rate).powi(t as i32);
            base_spend += input.initial_spend;
        }
        Ok(NetWorthOutput { net_worth: round_2(total_spend - base_spend) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Accumulated extra costs incurred from expanding lifestyle inflation over time.",
            "Extra Cost = Sum(Initial * (1+g)^t) - (Initial * years)",
            "Lifestyle creep financial model"
        )
        .with_step("Lifestyle Drag", "Extra cost accumulated", format!("Creep over {} years at {}%", input.years, input.growth_rate * 100.0), format!("{}", output.net_worth))
    }
}

// ────────────────────────────────────────────────────────
// 22. Insurance Need Income Replacement
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InsuranceNeedIncomeReplacementInput {
    pub years: u32,
    pub annual_income: f64,
    pub coverage_ratio: f64,
}

pub struct InsuranceNeedIncomeReplacementFormula;

impl Formula for InsuranceNeedIncomeReplacementFormula {
    type Input = InsuranceNeedIncomeReplacementInput;
    type Output = NetWorthOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "insurance_need_income_replacement",
            category: "personal_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["years", "amount", "rate"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.annual_income, "annual_income")?;
        senti_fee_validators::require_non_negative(input.coverage_ratio, "coverage_ratio")?;
        if input.years == 0 {
            return Err(ValidationError::new("years must be greater than zero"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let coverage = input.years as f64 * input.annual_income * input.coverage_ratio;
        Ok(NetWorthOutput { net_worth: round_2(coverage) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Estimates the life insurance coverage needed to replace income.",
            "Target Coverage = Years * Annual Income * Replacement Ratio",
            "Family income defense planning rule"
        )
        .with_step("Target Coverage", "Years * Income * Ratio", format!("{} * {} * {}", input.years, input.annual_income, input.coverage_ratio), format!("{}", output.net_worth))
    }
}

// ────────────────────────────────────────────────────────
// 23. Human Life Value
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HumanLifeValueInput {
    pub years_to_retirement: u32,
    pub annual_income: f64,
    pub risk_free_rate: f64,
}

pub struct HumanLifeValueFormula;

impl Formula for HumanLifeValueFormula {
    type Input = HumanLifeValueInput;
    type Output = NetWorthOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "human_life_value",
            category: "personal_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["years", "amount", "rate"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.annual_income, "annual_income")?;
        senti_fee_validators::require_non_negative(input.risk_free_rate, "risk_free_rate")?;
        if input.years_to_retirement == 0 {
            return Err(ValidationError::new("years_to_retirement must be greater than zero"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let r = input.risk_free_rate;
        let n = input.years_to_retirement as i32;
        let pv = if r > 0.0 {
            input.annual_income * ((1.0 - (1.0 + r).powi(-n)) / r)
        } else {
            input.annual_income * input.years_to_retirement as f64
        };
        Ok(NetWorthOutput { net_worth: round_2(pv) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Present value of future lifetime earnings, discounted at a risk-free rate.",
            "HLV = Income * [(1 - (1+r)^-n) / r]",
            "Actuarial human life capital model"
        )
        .with_step("HLV", "PV of income annuity", format!("{} over {} years at {}%", input.annual_income, input.years_to_retirement, input.risk_free_rate * 100.0), format!("{}", output.net_worth))
    }
}

// ────────────────────────────────────────────────────────
// 24. Mortgage Affordability Ratio
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MortgageAffordabilityRatioInput {
    pub monthly_mortgage: f64,
    pub gross_monthly_income: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MortgageAffordabilityRatioOutput {
    pub ratio: f64,
    pub within_28_percent_rule: bool,
}

pub struct MortgageAffordabilityRatioFormula;

impl Formula for MortgageAffordabilityRatioFormula {
    type Input = MortgageAffordabilityRatioInput;
    type Output = MortgageAffordabilityRatioOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "mortgage_affordability_ratio",
            category: "personal_finance",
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
        senti_fee_validators::require_non_negative(input.monthly_mortgage, "monthly_mortgage")?;
        senti_fee_validators::require_greater_than_zero(input.gross_monthly_income, "gross_monthly_income")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let ratio = (input.monthly_mortgage / input.gross_monthly_income) * 100.0;
        Ok(MortgageAffordabilityRatioOutput {
            ratio: round_2(ratio),
            within_28_percent_rule: ratio <= 28.0,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Verifies monthly housing/mortgage payment against the 28% front-end rule.",
            "Ratio = (Mortgage / Gross Income) * 100",
            "Front-end debt-to-income underwriting rule"
        )
        .with_step("Affordability Ratio", "(Mortgage / Income) * 100", format!("({} / {}) * 100", input.monthly_mortgage, input.gross_monthly_income), format!("{}%", output.ratio))
    }
}

// ────────────────────────────────────────────────────────
// 25. Total Housing Cost Ratio
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TotalHousingCostRatioInput {
    pub mortgage_and_housing_costs: f64,
    pub gross_monthly_income: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TotalHousingCostRatioOutput {
    pub ratio: f64,
    pub within_36_percent_rule: bool,
}

pub struct TotalHousingCostRatioFormula;

impl Formula for TotalHousingCostRatioFormula {
    type Input = TotalHousingCostRatioInput;
    type Output = TotalHousingCostRatioOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "total_housing_cost_ratio",
            category: "personal_finance",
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
        senti_fee_validators::require_non_negative(input.mortgage_and_housing_costs, "mortgage_and_housing_costs")?;
        senti_fee_validators::require_greater_than_zero(input.gross_monthly_income, "gross_monthly_income")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let ratio = (input.mortgage_and_housing_costs / input.gross_monthly_income) * 100.0;
        Ok(TotalHousingCostRatioOutput {
            ratio: round_2(ratio),
            within_36_percent_rule: ratio <= 36.0,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Verifies total housing cost (PITI + utilities + dues) against the 36% back-end rule.",
            "Ratio = (Housing Costs / Gross Income) * 100",
            "Back-end debt-to-income underwriting rule"
        )
        .with_step("Back-end Ratio", "(Costs / Income) * 100", format!("({} / {}) * 100", input.mortgage_and_housing_costs, input.gross_monthly_income), format!("{}%", output.ratio))
    }
}

// ────────────────────────────────────────────────────────
// 26. Investment Return Needed
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InvestmentReturnNeededInput {
    pub current_balance: f64,
    pub target_balance: f64,
    pub years: u32,
}

pub struct InvestmentReturnNeededFormula;

impl Formula for InvestmentReturnNeededFormula {
    type Input = InvestmentReturnNeededInput;
    type Output = AffordabilityScoreOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "investment_return_needed",
            category: "personal_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "years"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.current_balance, "current_balance")?;
        senti_fee_validators::require_greater_than_zero(input.target_balance, "target_balance")?;
        if input.years == 0 {
            return Err(ValidationError::new("years must be greater than zero"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let rate = (input.target_balance / input.current_balance).powf(1.0 / input.years as f64) - 1.0;
        Ok(AffordabilityScoreOutput { score: round_2(rate * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates compound annual growth rate (CAGR) required to reach a future goal.",
            "Required Rate = (FV / PV)^(1/n) - 1",
            "Portfolio target planning standard"
        )
        .with_step("Required Return %", "Compound growth rate", format!("({} / {})^(1/{}) - 1", input.target_balance, input.current_balance, input.years), format!("{}%", output.score))
    }
}

// ────────────────────────────────────────────────────────
// 27. Tax Drag on Returns
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TaxDragOnReturnsInput {
    pub pre_tax_return: f64,
    pub tax_rate: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TaxDragOnReturnsOutput {
    pub after_tax_return: f64,
    pub drag: f64,
}

pub struct TaxDragOnReturnsFormula;

impl Formula for TaxDragOnReturnsFormula {
    type Input = TaxDragOnReturnsInput;
    type Output = TaxDragOnReturnsOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "tax_drag_on_returns",
            category: "personal_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rate", "rate"],
            output_unit: "rate",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.pre_tax_return, "pre_tax_return")?;
        senti_fee_validators::require_non_negative(input.tax_rate, "tax_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let after_tax = input.pre_tax_return * (1.0 - input.tax_rate);
        let drag = input.pre_tax_return - after_tax;
        Ok(TaxDragOnReturnsOutput {
            after_tax_return: round_rate(after_tax),
            drag: round_rate(drag),
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Measures loss of investment return yield due to taxation on interest/capital gains.",
            "After-tax Return = Pre-tax Return * (1 - Tax Rate)",
            "Investment yields accounting standard"
        )
        .with_step("After-tax Return", "Pre-tax * (1 - Tax)", format!("{} * (1 - {})", input.pre_tax_return, input.tax_rate), format!("{}", output.after_tax_return))
    }
}

// ────────────────────────────────────────────────────────
// 28. Cost of Debt
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CostOfDebtInput {
    pub debts: Vec<DebtItem>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CostOfDebtOutput {
    pub weighted_average_rate: f64,
    pub total_debt: f64,
}

pub struct CostOfDebtFormula;

impl Formula for CostOfDebtFormula {
    type Input = CostOfDebtInput;
    type Output = CostOfDebtOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "personal_cost_of_debt",
            category: "personal_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &[],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        if input.debts.is_empty() {
            return Err(ValidationError::new("debts list cannot be empty"));
        }
        for (i, item) in input.debts.iter().enumerate() {
            senti_fee_validators::require_greater_than_zero(item.balance, &format!("debts[{}].balance", i))?;
            senti_fee_validators::require_non_negative(item.rate, &format!("debts[{}].rate", i))?;
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let mut total_balance = 0.0;
        let mut weighted_interest = 0.0;
        for item in &input.debts {
            total_balance += item.balance;
            weighted_interest += item.balance * item.rate;
        }
        let avg_rate = (weighted_interest / total_balance) * 100.0;
        Ok(CostOfDebtOutput {
            weighted_average_rate: round_2(avg_rate),
            total_debt: round_2(total_balance),
        })
    }

    fn explain(&self, _input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Weighted average interest rate across all active liabilities.",
            "WADR = Sum(Debt Balance * Debt Rate) / Total Debt",
            "Debt restructuring and consolidation analysis standard"
        )
        .with_step("Cost of Debt %", "Weighted Average Rate", format!("{} total liabilities", output.total_debt), format!("{}%", output.weighted_average_rate))
    }
}

// ────────────────────────────────────────────────────────
// 29. Debt Avalanche Payoff
// ────────────────────────────────────────────────────────

pub struct DebtAvalanchePayoffFormula;

impl Formula for DebtAvalanchePayoffFormula {
    type Input = CostOfDebtInput;
    type Output = LoanPayoffDateOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "debt_avalanche_payoff",
            category: "personal_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &[],
            output_unit: "months",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        if input.debts.is_empty() {
            return Err(ValidationError::new("debts list cannot be empty"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let mut debts = input.debts.clone();
        // Sort highest rate first. `total_cmp` gives a total order over f64 without the
        // fallibility of `partial_cmp().unwrap()`; rates here are always finite percentages.
        debts.sort_by(|a, b| b.rate.total_cmp(&a.rate));
        
        let mut total_months = 0;
        let mut balances: Vec<f64> = debts.iter().map(|d| d.balance).collect();
        let rates: Vec<f64> = debts.iter().map(|d| d.rate).collect();
        let min_payments: Vec<f64> = debts.iter().map(|d| d.min_payment).collect();
        let total_min: f64 = min_payments.iter().sum();
        
        // Assume extra payment is KES 5,000 for simulation if not provided, or run basic payoff
        let extra = 5000.0;
        let budget = total_min + extra;

        while balances.iter().any(|b| *b > 0.0) {
            total_months += 1;
            if total_months > 1200 { // Safety exit at 100 years
                return Err(ComputeError::Internal("Payoff simulation exceeds 100 years. Payments may be insufficient to cover interest.".to_string()));
            }

            let mut month_interest = vec![0.0; debts.len()];
            for i in 0..debts.len() {
                if balances[i] > 0.0 {
                    let interest = balances[i] * (rates[i] / 12.0);
                    balances[i] += interest;
                    month_interest[i] = interest;
                }
            }

            let mut available = budget;
            // Pay minimums first
            for i in 0..debts.len() {
                if balances[i] > 0.0 {
                    let pay = min_payments[i].min(balances[i]);
                    balances[i] -= pay;
                    available -= pay;
                }
            }

            // Apply remaining budget to highest rate debt (avalanche)
            for i in 0..debts.len() {
                if balances[i] > 0.0 {
                    let pay = available.min(balances[i]);
                    balances[i] -= pay;
                    available -= pay;
                }
            }
        }

        Ok(LoanPayoffDateOutput { months_to_payoff: total_months as f64 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Simulates debt payoff prioritising loans with the highest interest rates first.",
            "Sort descending by rate. Allocate budget = sum(mins) + extra. Pay extra to highest rate.",
            "Debt avalanche method (mathematically optimal)"
        )
        .with_step("Payoff Timeline", "Avalanche Payoff Period", format!("{} loans simulated", input.debts.len()), format!("{} months", output.months_to_payoff))
    }
}

// ────────────────────────────────────────────────────────
// 30. Debt Snowball Payoff
// ────────────────────────────────────────────────────────

pub struct DebtSnowballPayoffFormula;

impl Formula for DebtSnowballPayoffFormula {
    type Input = CostOfDebtInput;
    type Output = LoanPayoffDateOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "debt_snowball_payoff",
            category: "personal_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &[],
            output_unit: "months",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        if input.debts.is_empty() {
            return Err(ValidationError::new("debts list cannot be empty"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let mut debts = input.debts.clone();
        // Sort lowest balance first. `total_cmp` gives a total order over f64 without the
        // fallibility of `partial_cmp().unwrap()`; balances here are always finite money amounts.
        debts.sort_by(|a, b| a.balance.total_cmp(&b.balance));
        
        let mut total_months = 0;
        let mut balances: Vec<f64> = debts.iter().map(|d| d.balance).collect();
        let rates: Vec<f64> = debts.iter().map(|d| d.rate).collect();
        let min_payments: Vec<f64> = debts.iter().map(|d| d.min_payment).collect();
        let total_min: f64 = min_payments.iter().sum();
        let extra = 5000.0;
        let budget = total_min + extra;

        while balances.iter().any(|b| *b > 0.0) {
            total_months += 1;
            if total_months > 1200 {
                return Err(ComputeError::Internal("Payoff simulation exceeds 100 years. Payments may be insufficient.".to_string()));
            }

            for i in 0..debts.len() {
                if balances[i] > 0.0 {
                    let interest = balances[i] * (rates[i] / 12.0);
                    balances[i] += interest;
                }
            }

            let mut available = budget;
            for i in 0..debts.len() {
                if balances[i] > 0.0 {
                    let pay = min_payments[i].min(balances[i]);
                    balances[i] -= pay;
                    available -= pay;
                }
            }

            // Apply remaining budget to lowest balance debt (snowball)
            for i in 0..debts.len() {
                if balances[i] > 0.0 {
                    let pay = available.min(balances[i]);
                    balances[i] -= pay;
                    available -= pay;
                }
            }
        }

        Ok(LoanPayoffDateOutput { months_to_payoff: total_months as f64 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Simulates debt payoff prioritising loans with the smallest balances first to gain psychological momentum.",
            "Sort ascending by balance. Allocate budget = sum(mins) + extra. Pay extra to smallest balance.",
            "Dave Ramsey debt snowball method"
        )
        .with_step("Payoff Timeline", "Snowball Payoff Period", format!("{} loans simulated", input.debts.len()), format!("{} months", output.months_to_payoff))
    }
}

// ────────────────────────────────────────────────────────
// 31. Child Education Inflation Cost
// ────────────────────────────────────────────────────────

pub struct ChildEducationInflationCostFormula;

impl Formula for ChildEducationInflationCostFormula {
    type Input = EducationSavingsTargetInput;
    type Output = InflationAdjustedValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "child_education_inflation_cost",
            category: "personal_finance",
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
        senti_fee_validators::require_non_negative(input.current_tuition, "current_tuition")?;
        senti_fee_validators::require_non_negative(input.inflation_rate, "inflation_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let future_cost = input.current_tuition * (1.0 + input.inflation_rate).powi(input.years as i32);
        Ok(InflationAdjustedValueOutput { adjusted_value: round_2(future_cost) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the future inflated tuition cost targeting child education funding.",
            "Future Cost = Current Cost * (1 + inflation)^years",
            "Education inflation forecasting standard"
        )
        .with_step("Future Cost", "Tuition * (1+i)^n", format!("{} * (1+{})^{}", input.current_tuition, input.inflation_rate, input.years), format!("{}", output.adjusted_value))
    }
}

// ────────────────────────────────────────────────────────
// 32. Vehicle True Ownership Cost
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct VehicleTrueOwnershipCostInput {
    pub purchase_price: f64,
    pub insurance_annual: f64,
    pub fuel_annual: f64,
    pub maintenance_annual: f64,
    pub years_held: u32,
}

pub struct VehicleTrueOwnershipCostFormula;

impl Formula for VehicleTrueOwnershipCostFormula {
    type Input = VehicleTrueOwnershipCostInput;
    type Output = LoanPayoffDateOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "vehicle_true_ownership_cost",
            category: "personal_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "amount", "amount", "years"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.purchase_price, "purchase_price")?;
        senti_fee_validators::require_non_negative(input.insurance_annual, "insurance_annual")?;
        senti_fee_validators::require_non_negative(input.fuel_annual, "fuel_annual")?;
        senti_fee_validators::require_non_negative(input.maintenance_annual, "maintenance_annual")?;
        if input.years_held == 0 {
            return Err(ValidationError::new("years_held must be greater than zero"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let depreciation_annual = input.purchase_price / input.years_held as f64;
        let total_annual = depreciation_annual + input.insurance_annual + input.fuel_annual + input.maintenance_annual;
        Ok(LoanPayoffDateOutput { months_to_payoff: round_2(total_annual) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the total true annualized cost of owning a vehicle, accounting for depreciation.",
            "Annual Cost = (Purchase Price / Years) + Insurance + Fuel + Maintenance",
            "Auto ownership economic standard"
        )
        .with_step("Annualized Cost", "Depreciation + Operations", format!("Depreciation={:.1}", input.purchase_price / input.years_held as f64), format!("{}", output.months_to_payoff))
    }
}

// ────────────────────────────────────────────────────────
// 33. Rent vs Buy Breakeven
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RentVsBuyBreakevenInput {
    pub monthly_rent: f64,
    pub home_purchase_price: f64,
    pub monthly_mortgage: f64,
    pub property_tax_annual: f64,
}

pub struct RentVsBuyBreakevenFormula;

impl Formula for RentVsBuyBreakevenFormula {
    type Input = RentVsBuyBreakevenInput;
    type Output = LoanPayoffDateOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "rent_vs_buy_breakeven",
            category: "personal_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "amount", "amount"],
            output_unit: "years",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.monthly_rent, "monthly_rent")?;
        senti_fee_validators::require_greater_than_zero(input.home_purchase_price, "home_purchase_price")?;
        senti_fee_validators::require_non_negative(input.monthly_mortgage, "monthly_mortgage")?;
        senti_fee_validators::require_non_negative(input.property_tax_annual, "property_tax_annual")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // Rent cost over time vs Buy cost (unrecoverable transaction costs + taxes vs rent)
        // Simple default estimation: unrecoverable buying transaction fee (approx 6% buy/sell friction)
        // Divided by annual rent vs ownership cost gap.
        let transaction_friction = input.home_purchase_price * 0.08; // 8% total friction
        let annual_rent = input.monthly_rent * 12.0;
        let annual_buy_costs = input.property_tax_annual + (input.home_purchase_price * 0.01); // tax + maintenance 1%
        
        let savings = annual_rent - annual_buy_costs;
        if savings <= 0.0 {
            return Err(ComputeError::Internal("Buying has higher unrecoverable costs than renting; breakeven is never reached.".to_string()));
        }
        
        let breakeven_years = transaction_friction / savings;
        Ok(LoanPayoffDateOutput { months_to_payoff: round_2(breakeven_years) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Estimates the number of years before buying a home matches the unrecoverable costs of renting.",
            "Breakeven Years = Transaction Friction / (Annual Rent - Annual Ownership Costs)",
            "Real estate opportunity cost model"
        )
        .with_step("Breakeven Years", "Friction / (Rent - Costs)", format!("Friction={:.1}, Rent={:.1}, Costs={:.1}", input.home_purchase_price * 0.08, input.monthly_rent * 12.0, input.property_tax_annual), format!("{}", output.months_to_payoff))
    }
}

// ────────────────────────────────────────────────────────
// 34. Home Equity Growth
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HomeEquityGrowthInput {
    pub initial_value: f64,
    pub appreciation_rate: f64,
    pub mortgage_balance: f64,
    pub years: u32,
}

pub struct HomeEquityGrowthFormula;

impl Formula for HomeEquityGrowthFormula {
    type Input = HomeEquityGrowthInput;
    type Output = NetWorthOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "home_equity_growth",
            category: "personal_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "rate", "amount", "years"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.initial_value, "initial_value")?;
        senti_fee_validators::require_non_negative(input.appreciation_rate, "appreciation_rate")?;
        senti_fee_validators::require_non_negative(input.mortgage_balance, "mortgage_balance")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let fv = input.initial_value * (1.0 + input.appreciation_rate).powi(input.years as i32);
        let equity = (fv - input.mortgage_balance).max(0.0);
        Ok(NetWorthOutput { net_worth: round_2(equity) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates expected housing equity based on property appreciation and fixed debt.",
            "Equity = Property Value * (1 + appreciation)^years - Mortgage Balance",
            "Real estate equity standard"
        )
        .with_step("Future Equity", "Future Value - Mortgage", format!("{} - {}", input.initial_value * (1.0 + input.appreciation_rate).powi(input.years as i32), input.mortgage_balance), format!("{}", output.net_worth))
    }
}

// ────────────────────────────────────────────────────────
// 35. Personal Financial Stress Score
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PersonalFinancialStressScoreInput {
    pub fixed_obligations: f64,
    pub disposable_income: f64,
}

pub struct PersonalFinancialStressScoreFormula;

impl Formula for PersonalFinancialStressScoreFormula {
    type Input = PersonalFinancialStressScoreInput;
    type Output = AffordabilityScoreOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "personal_financial_stress_score",
            category: "personal_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "score",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.fixed_obligations, "fixed_obligations")?;
        senti_fee_validators::require_greater_than_zero(input.disposable_income, "disposable_income")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let stress = ((input.fixed_obligations / input.disposable_income) * 100.0).min(100.0);
        Ok(AffordabilityScoreOutput { score: round_2(stress) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Measures financial vulnerability score (0-100) based on fixed costs.",
            "Stress Score = (Fixed Obligations / Disposable Income) * 100",
            "Household vulnerability risk model"
        )
        .with_step("Stress Score", "(Fixed / Disposable) * 100", format!("({} / {}) * 100", input.fixed_obligations, input.disposable_income), format!("{}", output.score))
    }
}

// ────────────────────────────────────────────────────────
// 36. Financial Wellness Composite
// ────────────────────────────────────────────────────────

pub struct FinancialWellnessCompositeFormula;

impl Formula for FinancialWellnessCompositeFormula {
    type Input = FinancialHealthScoreInput;
    type Output = AffordabilityScoreOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "financial_wellness_composite",
            category: "personal_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["percent", "percent", "months"],
            output_unit: "score",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.savings_rate, "savings_rate")?;
        senti_fee_validators::require_non_negative(input.debt_ratio, "debt_ratio")?;
        senti_fee_validators::require_non_negative(input.emergency_months, "emergency_months")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let sr_contrib = input.savings_rate * 2.0;
        let dr_contrib = (100.0 - input.debt_ratio).max(0.0) * 1.5;
        let em_contrib = (input.emergency_months.min(6.0) / 6.0) * 150.0;
        let score = (sr_contrib + dr_contrib + em_contrib) / 5.0;
        Ok(AffordabilityScoreOutput { score: round_2(score) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Wellness score (0-100) based on saving buffers, debt ratios, and emergency reserves.",
            "Wellness Index = (SavingsRate * 2.0 + (100-DebtRatio) * 1.5 + (Months/6 * 100) * 1.5) / 5.0",
            "Senti employee financial wellness score model"
        )
        .with_step("Wellness Index", "Composite Score", format!("SR={:.1}, DR={:.1}, EM={:.1}", input.savings_rate, input.debt_ratio, input.emergency_months), format!("{}", output.score))
    }
}

// ────────────────────────────────────────────────────────
// 37. Wealth Projection 10yr
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct WealthProjection10yrInput {
    pub current_net_worth: f64,
    pub annual_savings: f64,
    pub investment_return_rate: f64,
}

pub struct WealthProjection10yrFormula;

impl Formula for WealthProjection10yrFormula {
    type Input = WealthProjection10yrInput;
    type Output = NetWorthOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "wealth_projection_10yr",
            category: "personal_finance",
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
        senti_fee_validators::require_non_negative(input.current_net_worth, "current_net_worth")?;
        senti_fee_validators::require_non_negative(input.annual_savings, "annual_savings")?;
        senti_fee_validators::require_non_negative(input.investment_return_rate, "investment_return_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let r = input.investment_return_rate;
        let mut balance = input.current_net_worth * (1.0 + r).powi(10);
        if r > 0.0 {
            balance += input.annual_savings * (((1.0 + r).powi(10) - 1.0) / r);
        } else {
            balance += input.annual_savings * 10.0;
        }
        Ok(NetWorthOutput { net_worth: round_2(balance) })
    }

    fn explain(&self, _input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Projected net worth over a 10-year horizon compounding annual savings.",
            "FV = NW * (1+r)^10 + Savings * [((1+r)^10 - 1) / r]",
            "Annuity accumulation standard model"
        )
        .with_step("10 Year Projection", "FV", format!("Projected future net worth"), format!("{}", output.net_worth))
    }
}

// ────────────────────────────────────────────────────────
// 38. Safe Withdrawal Amount
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SafeWithdrawalAmountInput {
    pub portfolio_value: f64,
    pub safe_withdrawal_rate: Option<f64>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SafeWithdrawalAmountOutput {
    pub annual_amount: f64,
    pub monthly_amount: f64,
}

pub struct SafeWithdrawalAmountFormula;

impl Formula for SafeWithdrawalAmountFormula {
    type Input = SafeWithdrawalAmountInput;
    type Output = SafeWithdrawalAmountOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "safe_withdrawal_amount",
            category: "personal_finance",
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
        senti_fee_validators::require_non_negative(input.portfolio_value, "portfolio_value")?;
        if let Some(swr) = input.safe_withdrawal_rate {
            senti_fee_validators::require_greater_than_zero(swr, "safe_withdrawal_rate")?;
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let swr = input.safe_withdrawal_rate.unwrap_or(0.04);
        let annual = input.portfolio_value * swr;
        let monthly = annual / 12.0;
        Ok(SafeWithdrawalAmountOutput {
            annual_amount: round_2(annual),
            monthly_amount: round_2(monthly),
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        let swr = input.safe_withdrawal_rate.unwrap_or(0.04);
        Explanation::new(
            "Calculates safe monthly and annual income withdrawals from retirement investments.",
            "Annual Withdrawal = Portfolio Value * Safe Withdrawal Rate",
            "Trinity study retirement rule"
        )
        .with_step("Annual Withdrawal", "Portfolio * SWR", format!("{} * {}", input.portfolio_value, swr), format!("{}", output.annual_amount))
        .with_step("Monthly Withdrawal", "Annual / 12", format!("{} / 12", output.annual_amount), format!("{}", output.monthly_amount))
    }
}

// ────────────────────────────────────────────────────────
// 39. Required Monthly Saving
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RequiredMonthlySavingInput {
    pub current_balance: f64,
    pub target_balance: f64,
    pub annual_rate: f64,
    pub years: u32,
}

pub struct RequiredMonthlySavingFormula;

impl Formula for RequiredMonthlySavingFormula {
    type Input = RequiredMonthlySavingInput;
    type Output = LoanPayoffDateOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "required_monthly_saving",
            category: "personal_finance",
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
        senti_fee_validators::require_non_negative(input.current_balance, "current_balance")?;
        senti_fee_validators::require_greater_than_zero(input.target_balance, "target_balance")?;
        senti_fee_validators::require_non_negative(input.annual_rate, "annual_rate")?;
        if input.target_balance <= input.current_balance {
            return Err(ValidationError::new("target_balance must exceed current_balance"));
        }
        if input.years == 0 {
            return Err(ValidationError::new("years must be greater than zero"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let r = input.annual_rate / 12.0;
        let n = (input.years * 12) as i32;
        let compounding_pv = input.current_balance * (1.0 + r).powi(n);
        let gap = input.target_balance - compounding_pv;
        
        let pmt = if gap <= 0.0 {
            0.0
        } else if r > 0.0 {
            gap * (r / ((1.0 + r).powi(n) - 1.0))
        } else {
            gap / n as f64
        };
        
        Ok(LoanPayoffDateOutput { months_to_payoff: round_2(pmt) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the monthly savings contribution required to reach a future target.",
            "PMT = (Target - PV*(1+r)^n) * (r / ((1+r)^n - 1))",
            "Annuity PMT formula"
        )
        .with_step("Required Savings", "Monthly deposit target", format!("Target={:.1}, PV={:.1}", input.target_balance, input.current_balance), format!("{}", output.months_to_payoff))
    }
}

// ────────────────────────────────────────────────────────
// 40. Personal Liquidity Ratio
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PersonalLiquidityRatioInput {
    pub liquid_assets: f64,
    pub monthly_expenses: f64,
}

pub struct PersonalLiquidityRatioFormula;

impl Formula for PersonalLiquidityRatioFormula {
    type Input = PersonalLiquidityRatioInput;
    type Output = LoanPayoffDateOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "personal_liquidity_ratio",
            category: "personal_finance",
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
        senti_fee_validators::require_non_negative(input.liquid_assets, "liquid_assets")?;
        senti_fee_validators::require_greater_than_zero(input.monthly_expenses, "monthly_expenses")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(LoanPayoffDateOutput { months_to_payoff: round_2(input.liquid_assets / input.monthly_expenses) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Ratio of immediately available cash reserves to monthly cost of living.",
            "Liquidity Ratio = Liquid Assets / Monthly Expenses",
            "Household risk metrics standard"
        )
        .with_step("Liquidity Ratio", "Liquid Assets / Expenses", format!("{} / {}", input.liquid_assets, input.monthly_expenses), format!("{}", output.months_to_payoff))
    }
}

// ────────────────────────────────────────────────────────
// 41. Disposable Income
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DisposableIncomeInput {
    pub gross_income: f64,
    pub taxes: f64,
    pub fixed_obligations: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DisposableIncomeOutput {
    pub disposable_income: f64,
}

pub struct DisposableIncomeFormula;

impl Formula for DisposableIncomeFormula {
    type Input = DisposableIncomeInput;
    type Output = DisposableIncomeOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "personal_disposable_income",
            category: "personal_finance",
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
        senti_fee_validators::require_non_negative(input.gross_income, "gross_income")?;
        senti_fee_validators::require_non_negative(input.taxes, "taxes")?;
        senti_fee_validators::require_non_negative(input.fixed_obligations, "fixed_obligations")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let disposable = (input.gross_income - input.taxes - input.fixed_obligations).max(0.0);
        Ok(DisposableIncomeOutput { disposable_income: round_2(disposable) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the disposable income remaining after taxes and fixed obligations.",
            "Disposable Income = Gross Income - Taxes - Fixed Obligations",
            "General personal finance standards"
        )
        .with_step("Disposable Income", "Gross - Taxes - Fixed", format!("{} - {} - {}", input.gross_income, input.taxes, input.fixed_obligations), format!("{}", output.disposable_income))
    }
}

// ────────────────────────────────────────────────────────
// 42. Discretionary Spending Ratio
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DiscretionarySpendingRatioInput {
    pub discretionary_spending: f64,
    pub net_income: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DiscretionarySpendingRatioOutput {
    pub ratio: f64,
}

pub struct DiscretionarySpendingRatioFormula;

impl Formula for DiscretionarySpendingRatioFormula {
    type Input = DiscretionarySpendingRatioInput;
    type Output = DiscretionarySpendingRatioOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "personal_discretionary_spending_ratio",
            category: "personal_finance",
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
        senti_fee_validators::require_non_negative(input.discretionary_spending, "discretionary_spending")?;
        senti_fee_validators::require_greater_than_zero(input.net_income, "net_income")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let ratio = input.discretionary_spending / input.net_income;
        Ok(DiscretionarySpendingRatioOutput { ratio: round_2(ratio) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the ratio of discretionary spending to net income.",
            "Discretionary Spending Ratio = Discretionary Spending / Net Income",
            "Household budgeting standards"
        )
        .with_step("Ratio", "Discretionary / Net", format!("{} / {}", input.discretionary_spending, input.net_income), format!("{}", output.ratio))
    }
}

// ────────────────────────────────────────────────────────
// 43. Debt Service Ratio
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PersonalDebtServiceRatioInput {
    pub monthly_debt_payments: f64,
    pub gross_monthly_income: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PersonalDebtServiceRatioOutput {
    pub debt_service_ratio: f64,
}

pub struct PersonalDebtServiceRatioFormula;

impl Formula for PersonalDebtServiceRatioFormula {
    type Input = PersonalDebtServiceRatioInput;
    type Output = PersonalDebtServiceRatioOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "personal_debt_service_ratio",
            category: "personal_finance",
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
        senti_fee_validators::require_non_negative(input.monthly_debt_payments, "monthly_debt_payments")?;
        senti_fee_validators::require_greater_than_zero(input.gross_monthly_income, "gross_monthly_income")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let dsr = input.monthly_debt_payments / input.gross_monthly_income;
        Ok(PersonalDebtServiceRatioOutput { debt_service_ratio: round_2(dsr) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Measures the proportion of gross income consumed by debt obligations.",
            "Debt Service Ratio = Monthly Debt Payments / Gross Monthly Income",
            "Consumer credit standards"
        )
        .with_step("Debt Service Ratio", "Payments / Income", format!("{} / {}", input.monthly_debt_payments, input.gross_monthly_income), format!("{}", output.debt_service_ratio))
    }
}

// ────────────────────────────────────────────────────────
// 44. Emergency Fund Target
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct EmergencyFundTargetInput {
    pub monthly_essential_expenses: f64,
    pub buffer_months: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct EmergencyFundTargetOutput {
    pub target_amount: f64,
}

pub struct EmergencyFundTargetFormula;

impl Formula for EmergencyFundTargetFormula {
    type Input = EmergencyFundTargetInput;
    type Output = EmergencyFundTargetOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "personal_emergency_fund_target",
            category: "personal_finance",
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
        senti_fee_validators::require_non_negative(input.monthly_essential_expenses, "monthly_essential_expenses")?;
        senti_fee_validators::require_greater_than_zero(input.buffer_months, "buffer_months")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let target = input.monthly_essential_expenses * input.buffer_months;
        Ok(EmergencyFundTargetOutput { target_amount: round_2(target) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Determines emergency savings target based on essential costs and coverage period.",
            "Emergency Target = Monthly Essential Expenses * Buffer Months",
            "Financial planning guidelines"
        )
        .with_step("Target Amount", "Expenses * Months", format!("{} * {}", input.monthly_essential_expenses, input.buffer_months), format!("{}", output.target_amount))
    }
}

// ────────────────────────────────────────────────────────
// 45. Savings Yield Forecast
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SavingsYieldForecastInput {
    pub principal: f64,
    pub annual_rate: f64,
    pub compounding_frequency: u32,
    pub years: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SavingsYieldForecastOutput {
    pub future_value: f64,
    pub total_interest: f64,
}

pub struct SavingsYieldForecastFormula;

impl Formula for SavingsYieldForecastFormula {
    type Input = SavingsYieldForecastInput;
    type Output = SavingsYieldForecastOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "personal_savings_yield_forecast",
            category: "personal_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "rate", "frequency", "years"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.principal, "principal")?;
        senti_fee_validators::require_non_negative(input.annual_rate, "annual_rate")?;
        if input.compounding_frequency == 0 {
            return Err(ValidationError::new("compounding_frequency must be greater than zero"));
        }
        senti_fee_validators::require_greater_than_zero(input.years, "years")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let f = input.compounding_frequency as f64;
        let power = f * input.years;
        let fv = input.principal * (1.0 + input.annual_rate / f).powf(power);
        let interest = fv - input.principal;
        Ok(SavingsYieldForecastOutput {
            future_value: round_2(fv),
            total_interest: round_2(interest),
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Forecasts total compounded interest yield for a cash savings instrument.",
            "FV = Principal * (1 + annual_rate/frequency)^(frequency * years)",
            "Compound interest formula"
        )
        .with_step("Future Value", "Principal * (1 + r/f)^(f*t)", format!("{} * (1 + {}/{})^({}*{})", input.principal, input.annual_rate, input.compounding_frequency, input.compounding_frequency, input.years), format!("{}", output.future_value))
    }
}

// ────────────────────────────────────────────────────────
// 46. Net Cash Flow Margin
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NetCashFlowMarginInput {
    pub net_cash_flow: f64,
    pub gross_income: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NetCashFlowMarginOutput {
    pub margin_pct: f64,
}

pub struct NetCashFlowMarginFormula;

impl Formula for NetCashFlowMarginFormula {
    type Input = NetCashFlowMarginInput;
    type Output = NetCashFlowMarginOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "personal_net_cash_flow_margin",
            category: "personal_finance",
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
        senti_fee_validators::require_non_negative(input.net_cash_flow, "net_cash_flow")?;
        senti_fee_validators::require_greater_than_zero(input.gross_income, "gross_income")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let margin = (input.net_cash_flow / input.gross_income) * 100.0;
        Ok(NetCashFlowMarginOutput { margin_pct: round_2(margin) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Measures the net savings rate as a percentage of gross income.",
            "Net Cash Flow Margin = (Net Cash Flow / Gross Income) * 100",
            "Budget efficiency standard"
        )
        .with_step("Margin", "(Net Cash Flow / Gross) * 100", format!("({} / {}) * 100", input.net_cash_flow, input.gross_income), format!("{}", output.margin_pct))
    }
}

// ────────────────────────────────────────────────────────
// 47. Rule of 72 Doubling Time
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RuleOf72DoublingTimeInput {
    pub annual_interest_rate_pct: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RuleOf72DoublingTimeOutput {
    pub doubling_years: f64,
}

pub struct RuleOf72DoublingTimeFormula;

impl Formula for RuleOf72DoublingTimeFormula {
    type Input = RuleOf72DoublingTimeInput;
    type Output = RuleOf72DoublingTimeOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "personal_rule_of_72_doubling_time",
            category: "personal_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["percent"],
            output_unit: "years",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.annual_interest_rate_pct, "annual_interest_rate_pct")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let years = 72.0 / input.annual_interest_rate_pct;
        Ok(RuleOf72DoublingTimeOutput { doubling_years: round_2(years) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Estimates the number of years required to double investment value under a fixed interest rate.",
            "Doubling Years = 72 / Interest Rate %",
            "Rule of 72 rule of thumb"
        )
        .with_step("Doubling Years", "72 / Rate", format!("72 / {}", input.annual_interest_rate_pct), format!("{}", output.doubling_years))
    }
}

// ────────────────────────────────────────────────────────
// 48. Asset to Debt Ratio
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AssetToDebtRatioInput {
    pub total_assets: f64,
    pub total_debts: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AssetToDebtRatioOutput {
    pub ratio: f64,
}

pub struct AssetToDebtRatioFormula;

impl Formula for AssetToDebtRatioFormula {
    type Input = AssetToDebtRatioInput;
    type Output = AssetToDebtRatioOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "personal_asset_to_debt_ratio",
            category: "personal_finance",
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
        senti_fee_validators::require_non_negative(input.total_assets, "total_assets")?;
        senti_fee_validators::require_greater_than_zero(input.total_debts, "total_debts")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let ratio = input.total_assets / input.total_debts;
        Ok(AssetToDebtRatioOutput { ratio: round_2(ratio) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates asset coverage ratio relative to outstanding debts.",
            "Asset to Debt Ratio = Total Assets / Total Debts",
            "Personal solvency standard"
        )
        .with_step("Ratio", "Assets / Debts", format!("{} / {}", input.total_assets, input.total_debts), format!("{}", output.ratio))
    }
}

// ────────────────────────────────────────────────────────
// 49. Mortgage Principal to Interest Ratio
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MortgagePiRatioInput {
    pub principal_paid: f64,
    pub interest_paid: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MortgagePiRatioOutput {
    pub ratio: f64,
}

pub struct MortgagePiRatioFormula;

impl Formula for MortgagePiRatioFormula {
    type Input = MortgagePiRatioInput;
    type Output = MortgagePiRatioOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "personal_mortgage_pi_ratio",
            category: "personal_finance",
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
        senti_fee_validators::require_non_negative(input.principal_paid, "principal_paid")?;
        senti_fee_validators::require_greater_than_zero(input.interest_paid, "interest_paid")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let ratio = input.principal_paid / input.interest_paid;
        Ok(MortgagePiRatioOutput { ratio: round_2(ratio) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Ratios current amortization payment component ratios between principal and interest.",
            "P/I Ratio = Principal Component / Interest Component",
            "Mortgage amortization statistics"
        )
        .with_step("Ratio", "Principal / Interest", format!("{} / {}", input.principal_paid, input.interest_paid), format!("{}", output.ratio))
    }
}

// ────────────────────────────────────────────────────────
// 50. Passive Income Cover Ratio
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PassiveIncomeCoverRatioInput {
    pub passive_income: f64,
    pub essential_expenses: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PassiveIncomeCoverRatioOutput {
    pub cover_ratio: f64,
}

pub struct PassiveIncomeCoverRatioFormula;

impl Formula for PassiveIncomeCoverRatioFormula {
    type Input = PassiveIncomeCoverRatioInput;
    type Output = PassiveIncomeCoverRatioOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "personal_passive_income_cover_ratio",
            category: "personal_finance",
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
        senti_fee_validators::require_non_negative(input.passive_income, "passive_income")?;
        senti_fee_validators::require_greater_than_zero(input.essential_expenses, "essential_expenses")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let ratio = input.passive_income / input.essential_expenses;
        Ok(PassiveIncomeCoverRatioOutput { cover_ratio: round_2(ratio) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Measures the degree to which essential cost of living is covered by passive cash flows.",
            "Cover Ratio = Passive Income / Essential Monthly Expenses",
            "Financial freedom models"
        )
        .with_step("Cover Ratio", "Passive / Expenses", format!("{} / {}", input.passive_income, input.essential_expenses), format!("{}", output.cover_ratio))
    }
}

#[cfg(test)]
mod tests {
    // Test code - .unwrap() on a known-good fixture is standard and acceptable here.
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn test_personal_net_worth() {
        let formula = NetWorthFormula;
        let out = formula.compute(&NetWorthInput { assets: 10000.0, liabilities: 4000.0 }).unwrap();
        assert_eq!(out.net_worth, 6000.0);
    }

    #[test]
    fn test_personal_savings_rate() {
        let formula = SavingsRateFormula;
        let out = formula.compute(&SavingsRateInput { income: 5000.0, savings: 1000.0 }).unwrap();
        assert_eq!(out.savings_rate, 20.0);
    }

    #[test]
    fn test_new_personal_formulas() {
        // 41. Disposable Income
        let out_di = DisposableIncomeFormula.compute(&DisposableIncomeInput {
            gross_income: 10000.0,
            taxes: 2500.0,
            fixed_obligations: 4500.0,
        }).unwrap();
        assert_eq!(out_di.disposable_income, 3000.0);

        // 42. Discretionary Spending Ratio
        let out_dsr = DiscretionarySpendingRatioFormula.compute(&DiscretionarySpendingRatioInput {
            discretionary_spending: 1500.0,
            net_income: 5000.0,
        }).unwrap();
        assert_eq!(out_dsr.ratio, 0.3);

        // 43. Debt Service Ratio
        let out_pd = PersonalDebtServiceRatioFormula.compute(&PersonalDebtServiceRatioInput {
            monthly_debt_payments: 2000.0,
            gross_monthly_income: 8000.0,
        }).unwrap();
        assert_eq!(out_pd.debt_service_ratio, 0.25);

        // 44. Emergency Fund Target
        let out_eft = EmergencyFundTargetFormula.compute(&EmergencyFundTargetInput {
            monthly_essential_expenses: 3500.0,
            buffer_months: 6.0,
        }).unwrap();
        assert_eq!(out_eft.target_amount, 21000.0);

        // 45. Savings Yield Forecast
        let out_sy = SavingsYieldForecastFormula.compute(&SavingsYieldForecastInput {
            principal: 10000.0,
            annual_rate: 0.06,
            compounding_frequency: 12,
            years: 2.0,
        }).unwrap();
        assert_eq!(out_sy.future_value, 11271.60);
        assert_eq!(out_sy.total_interest, 1271.60);

        // 46. Net Cash Flow Margin
        let out_ncf = NetCashFlowMarginFormula.compute(&NetCashFlowMarginInput {
            net_cash_flow: 1500.0,
            gross_income: 7500.0,
        }).unwrap();
        assert_eq!(out_ncf.margin_pct, 20.0);

        // 47. Rule of 72 Doubling Time
        let out_r72 = RuleOf72DoublingTimeFormula.compute(&RuleOf72DoublingTimeInput {
            annual_interest_rate_pct: 8.0,
        }).unwrap();
        assert_eq!(out_r72.doubling_years, 9.0);

        // 48. Asset to Debt Ratio
        let out_adr = AssetToDebtRatioFormula.compute(&AssetToDebtRatioInput {
            total_assets: 250000.0,
            total_debts: 100000.0,
        }).unwrap();
        assert_eq!(out_adr.ratio, 2.5);

        // 49. Mortgage PI Ratio
        let out_pi = MortgagePiRatioFormula.compute(&MortgagePiRatioInput {
            principal_paid: 400.0,
            interest_paid: 600.0,
        }).unwrap();
        assert_eq!(out_pi.ratio, 0.67);

        // 50. Passive Income Cover Ratio
        let out_picr = PassiveIncomeCoverRatioFormula.compute(&PassiveIncomeCoverRatioInput {
            passive_income: 1200.0,
            essential_expenses: 3000.0,
        }).unwrap();
        assert_eq!(out_picr.cover_ratio, 0.4);
    }
}

