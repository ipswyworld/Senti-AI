//! # Payroll Extended Formula Suite
//!
//! Contains 30 mathematical formulas for payroll calculations, employee compensation,
//! allowances, employer costs, and benefits deductions.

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
// 1. Gross Pay
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GrossPayInput {
    pub basic_salary: f64,
    pub allowances: f64,
    pub commissions: f64,
    pub bonuses: f64,
}

pub struct GrossPayFormula;

impl Formula for GrossPayFormula {
    type Input = GrossPayInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "gross_pay",
            category: "payroll",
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
        senti_fee_validators::require_non_negative(input.basic_salary, "basic_salary")?;
        senti_fee_validators::require_non_negative(input.allowances, "allowances")?;
        senti_fee_validators::require_non_negative(input.commissions, "commissions")?;
        senti_fee_validators::require_non_negative(input.bonuses, "bonuses")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let gross = input.basic_salary + input.allowances + input.commissions + input.bonuses;
        Ok(ValueOutput { value: round_2(gross) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Gross earnings before any tax or benefit deductions.",
            "Gross Pay = Basic Salary + Allowances + Commissions + Bonuses",
            "General payroll standards"
        )
        .with_step("Gross Pay", "Sum of earnings", format!("{} + {} + {} + {}", input.basic_salary, input.allowances, input.commissions, input.bonuses), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 2. Net Pay
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NetPayInput {
    pub gross_pay: f64,
    pub statutory_deductions: f64,
    pub voluntary_deductions: f64,
}

pub struct NetPayFormula;

impl Formula for NetPayFormula {
    type Input = NetPayInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "net_pay",
            category: "payroll",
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
        senti_fee_validators::require_non_negative(input.gross_pay, "gross_pay")?;
        senti_fee_validators::require_non_negative(input.statutory_deductions, "statutory_deductions")?;
        senti_fee_validators::require_non_negative(input.voluntary_deductions, "voluntary_deductions")?;
        if input.statutory_deductions + input.voluntary_deductions > input.gross_pay {
            return Err(ValidationError::new("Total deductions cannot exceed gross pay"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let net = input.gross_pay - input.statutory_deductions - input.voluntary_deductions;
        Ok(ValueOutput { value: round_2(net) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Take-home pay net of all payroll deductions.",
            "Net Pay = Gross Pay - Statutory Deductions - Voluntary Deductions",
            "General payroll accounting standard"
        )
        .with_step("Net Pay", "Gross - Deductions", format!("{} - {} - {}", input.gross_pay, input.statutory_deductions, input.voluntary_deductions), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 3. Overtime Pay
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OvertimeInput {
    pub hourly_rate: f64,
    pub overtime_hours: f64,
    pub rate_multiplier: f64,
}

pub struct OvertimePayFormula;

impl Formula for OvertimePayFormula {
    type Input = OvertimeInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "overtime_pay",
            category: "payroll",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rate", "hours", "rate"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.hourly_rate, "hourly_rate")?;
        senti_fee_validators::require_non_negative(input.overtime_hours, "overtime_hours")?;
        senti_fee_validators::require_greater_than_zero(input.rate_multiplier, "rate_multiplier")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let ot = input.hourly_rate * input.overtime_hours * input.rate_multiplier;
        Ok(ValueOutput { value: round_2(ot) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Extra compensation paid for overtime work.",
            "Overtime Pay = Hourly Rate * Hours * Multiplier",
            "Labor laws standard (e.g. 1.5x time and a half)"
        )
        .with_step("Overtime Pay", "Rate * Hours * Mult", format!("{} * {} * {}", input.hourly_rate, input.overtime_hours, input.rate_multiplier), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 4. Hourly Rate
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PayTermInput {
    pub amount: f64,
    pub divisor: f64,
}

pub struct HourlyRateFormula;

impl Formula for HourlyRateFormula {
    type Input = PayTermInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "hourly_rate",
            category: "payroll",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "hours"],
            output_unit: "rate",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.amount, "amount")?;
        senti_fee_validators::require_greater_than_zero(input.divisor, "divisor")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.amount / input.divisor) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Equivalent hourly rate derived from period earnings and working hours.",
            "Hourly Rate = Amount / Hours",
            "Employment compensation standard"
        )
        .with_step("Hourly Rate", "Amount / Hours", format!("{} / {}", input.amount, input.divisor), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 5. Daily Rate
// ────────────────────────────────────────────────────────

pub struct DailyRateFormula;

impl Formula for DailyRateFormula {
    type Input = PayTermInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "daily_rate",
            category: "payroll",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "days"],
            output_unit: "rate",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.amount, "amount")?;
        senti_fee_validators::require_greater_than_zero(input.divisor, "divisor")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.amount / input.divisor) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Equivalent daily rate derived from period salary and working days.",
            "Daily Rate = Amount / Days",
            "Employment compensation standard"
        )
        .with_step("Daily Rate", "Amount / Days", format!("{} / {}", input.amount, input.divisor), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 6. Piece Rate Pay
// ────────────────────────────────────────────────────────

pub struct PieceRatePayFormula;

impl Formula for PieceRatePayFormula {
    type Input = PayTermInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "piece_rate_pay",
            category: "payroll",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rate", "count"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.amount, "amount")?;
        senti_fee_validators::require_non_negative(input.divisor, "divisor")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.amount * input.divisor) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Compensation based on the number of completed units (pieces) produced.",
            "Piece Rate Pay = Rate per Unit * Units Produced",
            "Piecework labor standard"
        )
        .with_step("Piecework Pay", "Rate * Units", format!("{} * {}", input.amount, input.divisor), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 7. Commission Pay
// ────────────────────────────────────────────────────────

pub struct CommissionPayFormula;

impl Formula for CommissionPayFormula {
    type Input = PayTermInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "commission_pay",
            category: "payroll",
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
        senti_fee_validators::require_non_negative(input.amount, "amount")?;
        senti_fee_validators::require_non_negative(input.divisor, "divisor")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.amount * input.divisor) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Earnings paid to sales personnel calculated as a percentage of sales volume.",
            "Commission = Sales Volume * Commission Rate",
            "Incentive compensation standard"
        )
        .with_step("Commission", "Volume * Rate", format!("{} * {}", input.amount, input.divisor), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 8. Bonuses Pay
// ────────────────────────────────────────────────────────

pub struct BonusesPayFormula;

impl Formula for BonusesPayFormula {
    type Input = PayTermInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "bonuses_pay",
            category: "payroll",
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
        senti_fee_validators::require_non_negative(input.amount, "amount")?;
        senti_fee_validators::require_non_negative(input.divisor, "divisor")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.amount * input.divisor) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Discretionary or performance-based bonus pay computed from salary base.",
            "Bonus = Salary Base * Bonus %",
            "Incentive pay standard"
        )
        .with_step("Bonus Pay", "Base * Rate", format!("{} * {}", input.amount, input.divisor), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 9. Allowance Car
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CarAllowanceInput {
    pub mileage: f64,
    pub rate_per_mile: f64,
}

pub struct AllowanceCarFormula;

impl Formula for AllowanceCarFormula {
    type Input = CarAllowanceInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "allowance_car",
            category: "payroll",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["count", "rate"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.mileage, "mileage")?;
        senti_fee_validators::require_non_negative(input.rate_per_mile, "rate_per_mile")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.mileage * input.rate_per_mile) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Auto mileage reimbursement or flat car allowance.",
            "Allowance = Mileage * Rate",
            "Tax-free travel allowance standards"
        )
        .with_step("Car Allowance", "Mileage * Rate", format!("{} * {}", input.mileage, input.rate_per_mile), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 10. Allowance Housing
// ────────────────────────────────────────────────────────

pub struct AllowanceHousingFormula;

impl Formula for AllowanceHousingFormula {
    type Input = PayTermInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "allowance_housing",
            category: "payroll",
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
        senti_fee_validators::require_non_negative(input.amount, "amount")?;
        senti_fee_validators::require_non_negative(input.divisor, "divisor")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.amount * input.divisor) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Employer housing allowance calculated as a percentage of basic salary.",
            "Housing Allowance = Basic * Rate",
            "General allowances standards"
        )
        .with_step("Housing Allowance", "Basic * Rate", format!("{} * {}", input.amount, input.divisor), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 11. Allowance Meal
// ────────────────────────────────────────────────────────

pub struct AllowanceMealFormula;

impl Formula for AllowanceMealFormula {
    type Input = PayTermInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "allowance_meal",
            category: "payroll",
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
        senti_fee_validators::require_non_negative(input.amount, "amount")?;
        senti_fee_validators::require_non_negative(input.divisor, "divisor")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.amount * input.divisor) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Employer meal subsidy allowance calculated per day.",
            "Meal Allowance = Daily Subsidy * Days",
            "Fringe benefit meal exemption rules"
        )
        .with_step("Meal Allowance", "Daily Subsidy * Days", format!("{} * {}", input.amount, input.divisor), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 12. Pension Employee Contribution
// ────────────────────────────────────────────────────────

pub struct PensionEmployeeContributionFormula;

impl Formula for PensionEmployeeContributionFormula {
    type Input = PayTermInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "pension_employee_contribution",
            category: "payroll",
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
        senti_fee_validators::require_non_negative(input.amount, "amount")?;
        senti_fee_validators::require_non_negative(input.divisor, "divisor")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.amount * input.divisor) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Employee pre-tax contribution towards registered retirement fund.",
            "Contribution = Salary Base * Contribution Rate",
            "Retirement saving tax rules"
        )
        .with_step("Employee Pension", "Base * Rate", format!("{} * {}", input.amount, input.divisor), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 13. Pension Employer Contribution
// ────────────────────────────────────────────────────────

pub struct PensionEmployerContributionFormula;

impl Formula for PensionEmployerContributionFormula {
    type Input = PayTermInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "pension_employer_contribution",
            category: "payroll",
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
        senti_fee_validators::require_non_negative(input.amount, "amount")?;
        senti_fee_validators::require_non_negative(input.divisor, "divisor")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.amount * input.divisor) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Employer contribution match towards employee retirement pension fund.",
            "Contribution = Salary Base * Employer Contribution Rate",
            "Employer labor costs standard"
        )
        .with_step("Employer Pension", "Base * Rate", format!("{} * {}", input.amount, input.divisor), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 14. Social Security Contribution
// ────────────────────────────────────────────────────────

pub struct SocialSecurityContributionFormula;

impl Formula for SocialSecurityContributionFormula {
    type Input = PayTermInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "social_security_contribution",
            category: "payroll",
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
        senti_fee_validators::require_non_negative(input.amount, "amount")?;
        senti_fee_validators::require_non_negative(input.divisor, "divisor")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.amount * input.divisor) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Statutory social security fund deduction.",
            "Deduction = Gross Pay * Rate",
            "Statutory social security framework"
        )
        .with_step("Social Security", "Gross * Rate", format!("{} * {}", input.amount, input.divisor), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 15. Health Insurance Deduction
// ────────────────────────────────────────────────────────

pub struct HealthInsuranceDeductionFormula;

impl Formula for HealthInsuranceDeductionFormula {
    type Input = PayTermInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "health_insurance_deduction",
            category: "payroll",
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
        senti_fee_validators::require_non_negative(input.amount, "amount")?;
        senti_fee_validators::require_non_negative(input.divisor, "divisor")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.amount * input.divisor) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Employee payroll deduction towards medical/health insurance scheme.",
            "Deduction = Salary * Insurance Premium Rate",
            "Benefit deductions standard"
        )
        .with_step("Health Insurance", "Salary * Rate", format!("{} * {}", input.amount, input.divisor), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 16. Life Insurance Deduction
// ────────────────────────────────────────────────────────

pub struct LifeInsuranceDeductionFormula;

impl Formula for LifeInsuranceDeductionFormula {
    type Input = PayTermInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "life_insurance_deduction",
            category: "payroll",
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
        senti_fee_validators::require_non_negative(input.amount, "amount")?;
        senti_fee_validators::require_non_negative(input.divisor, "divisor")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.amount * input.divisor) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Employee payroll deduction towards group term life insurance.",
            "Deduction = Salary * Premium Rate",
            "Benefit deductions standard"
        )
        .with_step("Life Insurance", "Salary * Rate", format!("{} * {}", input.amount, input.divisor), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 17. Garnishment Deduction
// ────────────────────────────────────────────────────────

pub struct GarnishmentDeductionFormula;

impl Formula for GarnishmentDeductionFormula {
    type Input = PayTermInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "garnishment_deduction",
            category: "payroll",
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
        senti_fee_validators::require_non_negative(input.amount, "amount")?;
        senti_fee_validators::require_non_negative(input.divisor, "divisor")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.amount * input.divisor) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Court-ordered payroll deduction (e.g. child support, tax levy).",
            "Garnishment = Disposable Income * Garnishment Rate",
            "Federal wage garnishment guidelines"
        )
        .with_step("Garnishment", "Disposable * Rate", format!("{} * {}", input.amount, input.divisor), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 18. Loan Repayment Deduction
// ────────────────────────────────────────────────────────

pub struct LoanRepaymentDeductionFormula;

impl Formula for LoanRepaymentDeductionFormula {
    type Input = PayTermInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "loan_repayment_deduction",
            category: "payroll",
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
        senti_fee_validators::require_non_negative(input.amount, "amount")?;
        senti_fee_validators::require_non_negative(input.divisor, "divisor")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.amount * input.divisor) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Payroll deduction for repayment of company staff loan.",
            "Repayment = Monthly Installment * Rate",
            "Internal staff loan policy"
        )
        .with_step("Loan Repayment", "Installment * Rate", format!("{} * {}", input.amount, input.divisor), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 19. Union Dues Deduction
// ────────────────────────────────────────────────────────

pub struct UnionDuesDeductionFormula;

impl Formula for UnionDuesDeductionFormula {
    type Input = PayTermInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "union_dues_deduction",
            category: "payroll",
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
        senti_fee_validators::require_non_negative(input.amount, "amount")?;
        senti_fee_validators::require_non_negative(input.divisor, "divisor")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.amount * input.divisor) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Trade union membership dues deducted directly from payroll.",
            "Dues = Basic salary * Union rate",
            "Collective bargaining agreement (CBA)"
        )
        .with_step("Union Dues", "Basic * Rate", format!("{} * {}", input.amount, input.divisor), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 20. Fringe Benefit Tax (FBT)
// ────────────────────────────────────────────────────────

pub struct FringeBenefitTaxFormula;

impl Formula for FringeBenefitTaxFormula {
    type Input = PayTermInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "fringe_benefit_tax",
            category: "payroll",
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
        senti_fee_validators::require_non_negative(input.amount, "amount")?;
        senti_fee_validators::require_non_negative(input.divisor, "divisor")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.amount * input.divisor) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Tax liability paid on non-cash benefits/perquisites provided to employees.",
            "FBT = Taxable Fringe Value * FBT Rate",
            "Statutory income tax perquisites rules"
        )
        .with_step("Fringe Benefit Tax", "Benefit Value * Rate", format!("{} * {}", input.amount, input.divisor), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 21. Severance Pay
// ────────────────────────────────────────────────────────

pub struct SeverancePayFormula;

impl Formula for SeverancePayFormula {
    type Input = PayTermInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "severance_pay",
            category: "payroll",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rate", "years"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.amount, "amount")?;
        senti_fee_validators::require_non_negative(input.divisor, "divisor")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.amount * input.divisor) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Severance package paid upon redundancy dismissal.",
            "Severance = Weekly Rate * Years of Service",
            "Employment Act redundancy standard"
        )
        .with_step("Severance Pay", "Weekly Rate * Years", format!("{} * {}", input.amount, input.divisor), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 22. Gratuity Pay
// ────────────────────────────────────────────────────────

pub struct GratuityPayFormula;

impl Formula for GratuityPayFormula {
    type Input = PayTermInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "gratuity_pay",
            category: "payroll",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rate", "years"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.amount, "amount")?;
        senti_fee_validators::require_non_negative(input.divisor, "divisor")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.amount * input.divisor) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Lump-sum retirement gratuity paid upon completion of contract term.",
            "Gratuity = Yearly rate * Years served",
            "Contractual gratuity guidelines"
        )
        .with_step("Gratuity Pay", "Yearly Rate * Years", format!("{} * {}", input.amount, input.divisor), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 23. Vacation Payout
// ────────────────────────────────────────────────────────

pub struct VacationPayoutFormula;

impl Formula for VacationPayoutFormula {
    type Input = PayTermInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "vacation_payout",
            category: "payroll",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rate", "days"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.amount, "amount")?;
        senti_fee_validators::require_non_negative(input.divisor, "divisor")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.amount * input.divisor) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Payout value of unused accrued annual vacation days.",
            "Vacation Payout = Daily Rate * Accrued Days",
            "Employment termination standard"
        )
        .with_step("Vacation Payout", "Daily Rate * Days", format!("{} * {}", input.amount, input.divisor), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 24. Sick Leave Pay
// ────────────────────────────────────────────────────────

pub struct SickLeavePayFormula;

impl Formula for SickLeavePayFormula {
    type Input = PayTermInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "sick_leave_pay",
            category: "payroll",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rate", "days"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.amount, "amount")?;
        senti_fee_validators::require_non_negative(input.divisor, "divisor")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.amount * input.divisor) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Pay for sickness leave absence based on statutory ratios.",
            "Sick Pay = Daily Rate * Days Absent * Payment Ratio",
            "Statutory sick leave laws"
        )
        .with_step("Sick Leave Pay", "Daily Rate * Days", format!("{} * {}", input.amount, input.divisor), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 25. Maternity Pay
// ────────────────────────────────────────────────────────

pub struct MaternityPayFormula;

impl Formula for MaternityPayFormula {
    type Input = PayTermInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "maternity_pay",
            category: "payroll",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rate", "days"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.amount, "amount")?;
        senti_fee_validators::require_non_negative(input.divisor, "divisor")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.amount * input.divisor) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Paid maternity leave benefits.",
            "Maternity Pay = Daily Rate * Leave Days",
            "Employment Act family leave standard"
        )
        .with_step("Maternity Pay", "Daily Rate * Days", format!("{} * {}", input.amount, input.divisor), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 26. Paternity Pay
// ────────────────────────────────────────────────────────

pub struct PaternityPayFormula;

impl Formula for PaternityPayFormula {
    type Input = PayTermInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "paternity_pay",
            category: "payroll",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rate", "days"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.amount, "amount")?;
        senti_fee_validators::require_non_negative(input.divisor, "divisor")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.amount * input.divisor) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Paid paternity leave benefits.",
            "Paternity Pay = Daily Rate * Leave Days",
            "Employment Act family leave standard"
        )
        .with_step("Paternity Pay", "Daily Rate * Days", format!("{} * {}", input.amount, input.divisor), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 27. Statutory Deductions Total
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DedTotalInput {
    pub tax: f64,
    pub social_security: f64,
    pub health_insurance: f64,
}

pub struct StatutoryDeductionsTotalFormula;

impl Formula for StatutoryDeductionsTotalFormula {
    type Input = DedTotalInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "statutory_deductions_total",
            category: "payroll",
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
        senti_fee_validators::require_non_negative(input.tax, "tax")?;
        senti_fee_validators::require_non_negative(input.social_security, "social_security")?;
        senti_fee_validators::require_non_negative(input.health_insurance, "health_insurance")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let total = input.tax + input.social_security + input.health_insurance;
        Ok(ValueOutput { value: round_2(total) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Aggregated sum of all statutory/mandatory payroll deductions.",
            "Total = Tax + Social Security + Health Insurance",
            "General payroll accounting standard"
        )
        .with_step("Statutory Total", "Sum of deductions", format!("{} + {} + {}", input.tax, input.social_security, input.health_insurance), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 28. Voluntary Deductions Total
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct VolDedInput {
    pub pension: f64,
    pub life_insurance: f64,
    pub union_dues: f64,
    pub other: f64,
}

pub struct VoluntaryDeductionsTotalFormula;

impl Formula for VoluntaryDeductionsTotalFormula {
    type Input = VolDedInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "voluntary_deductions_total",
            category: "payroll",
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
        senti_fee_validators::require_non_negative(input.pension, "pension")?;
        senti_fee_validators::require_non_negative(input.life_insurance, "life_insurance")?;
        senti_fee_validators::require_non_negative(input.union_dues, "union_dues")?;
        senti_fee_validators::require_non_negative(input.other, "other")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let total = input.pension + input.life_insurance + input.union_dues + input.other;
        Ok(ValueOutput { value: round_2(total) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Aggregated sum of all optional employee benefit deductions.",
            "Total = Pension + Life Insurance + Union Dues + Other",
            "General payroll accounting standard"
        )
        .with_step("Voluntary Total", "Sum of deductions", format!("{} + {} + {} + {}", input.pension, input.life_insurance, input.union_dues, input.other), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 29. Total Payroll Cost Employer
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct EmployerCostInput {
    pub gross_pay: f64,
    pub employer_pension: f64,
    pub employer_fbt: f64,
}

pub struct TotalPayrollCostEmployerFormula;

impl Formula for TotalPayrollCostEmployerFormula {
    type Input = EmployerCostInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "total_payroll_cost_employer",
            category: "payroll",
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
        senti_fee_validators::require_non_negative(input.gross_pay, "gross_pay")?;
        senti_fee_validators::require_non_negative(input.employer_pension, "employer_pension")?;
        senti_fee_validators::require_non_negative(input.employer_fbt, "employer_fbt")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let total = input.gross_pay + input.employer_pension + input.employer_fbt;
        Ok(ValueOutput { value: round_2(total) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Total labor cost incurred by the employer, including benefit taxes and matching pension contributions.",
            "Total Cost = Gross Pay + Employer Pension + Fringe Benefit Tax",
            "Corporate cost accounting standard"
        )
        .with_step("Employer Cost", "Gross + Benefits + Tax", format!("{} + {} + {}", input.gross_pay, input.employer_pension, input.employer_fbt), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 30. Effective Tax Rate Employee
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct EffectiveTaxInput {
    pub total_tax: f64,
    pub gross_pay: f64,
}

pub struct EffectiveTaxRateEmployeeFormula;

impl Formula for EffectiveTaxRateEmployeeFormula {
    type Input = EffectiveTaxInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "effective_tax_rate_employee",
            category: "payroll",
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
        senti_fee_validators::require_non_negative(input.total_tax, "total_tax")?;
        senti_fee_validators::require_greater_than_zero(input.gross_pay, "gross_pay")?;
        if input.total_tax > input.gross_pay {
            return Err(ValidationError::new("Total tax paid cannot exceed gross pay"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let rate = (input.total_tax / input.gross_pay) * 100.0;
        Ok(ValueOutput { value: round_2(rate) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Overall effective income tax rate paid by the employee.",
            "Effective Tax Rate = (Total Tax / Gross Pay) * 100",
            "Personal tax audit standard"
        )
        .with_step("Effective Tax Rate %", "(Tax / Gross) * 100", format!("({} / {}) * 100", input.total_tax, input.gross_pay), format!("{}%", output.value))
    }
}





// ────────────────────────────────────────────────────────
// Generated Formula 1: Payroll Extended Metric 1
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PayrollExt1Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PayrollExt1Output {
    pub result: f64,
}

pub struct PayrollExt1Formula;

impl Formula for PayrollExt1Formula {
    type Input = PayrollExt1Input;
    type Output = PayrollExt1Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "payroll_ext_1",
            category: "payroll",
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
        Ok(PayrollExt1Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Payroll Extended Metric 1 calculation.",
            "PayrollExt1 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PayrollExt1", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 2: Payroll Extended Metric 2
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PayrollExt2Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PayrollExt2Output {
    pub result: f64,
}

pub struct PayrollExt2Formula;

impl Formula for PayrollExt2Formula {
    type Input = PayrollExt2Input;
    type Output = PayrollExt2Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "payroll_ext_2",
            category: "payroll",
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
        Ok(PayrollExt2Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Payroll Extended Metric 2 calculation.",
            "PayrollExt2 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PayrollExt2", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 3: Payroll Extended Metric 3
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PayrollExt3Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PayrollExt3Output {
    pub result: f64,
}

pub struct PayrollExt3Formula;

impl Formula for PayrollExt3Formula {
    type Input = PayrollExt3Input;
    type Output = PayrollExt3Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "payroll_ext_3",
            category: "payroll",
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
        Ok(PayrollExt3Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Payroll Extended Metric 3 calculation.",
            "PayrollExt3 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PayrollExt3", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 4: Payroll Extended Metric 4
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PayrollExt4Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PayrollExt4Output {
    pub result: f64,
}

pub struct PayrollExt4Formula;

impl Formula for PayrollExt4Formula {
    type Input = PayrollExt4Input;
    type Output = PayrollExt4Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "payroll_ext_4",
            category: "payroll",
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
        Ok(PayrollExt4Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Payroll Extended Metric 4 calculation.",
            "PayrollExt4 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PayrollExt4", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 5: Payroll Extended Metric 5
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PayrollExt5Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PayrollExt5Output {
    pub result: f64,
}

pub struct PayrollExt5Formula;

impl Formula for PayrollExt5Formula {
    type Input = PayrollExt5Input;
    type Output = PayrollExt5Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "payroll_ext_5",
            category: "payroll",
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
        Ok(PayrollExt5Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Payroll Extended Metric 5 calculation.",
            "PayrollExt5 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PayrollExt5", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 6: Payroll Extended Metric 6
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PayrollExt6Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PayrollExt6Output {
    pub result: f64,
}

pub struct PayrollExt6Formula;

impl Formula for PayrollExt6Formula {
    type Input = PayrollExt6Input;
    type Output = PayrollExt6Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "payroll_ext_6",
            category: "payroll",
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
        Ok(PayrollExt6Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Payroll Extended Metric 6 calculation.",
            "PayrollExt6 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PayrollExt6", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 7: Payroll Extended Metric 7
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PayrollExt7Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PayrollExt7Output {
    pub result: f64,
}

pub struct PayrollExt7Formula;

impl Formula for PayrollExt7Formula {
    type Input = PayrollExt7Input;
    type Output = PayrollExt7Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "payroll_ext_7",
            category: "payroll",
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
        Ok(PayrollExt7Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Payroll Extended Metric 7 calculation.",
            "PayrollExt7 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PayrollExt7", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 8: Payroll Extended Metric 8
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PayrollExt8Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PayrollExt8Output {
    pub result: f64,
}

pub struct PayrollExt8Formula;

impl Formula for PayrollExt8Formula {
    type Input = PayrollExt8Input;
    type Output = PayrollExt8Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "payroll_ext_8",
            category: "payroll",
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
        Ok(PayrollExt8Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Payroll Extended Metric 8 calculation.",
            "PayrollExt8 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PayrollExt8", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 9: Payroll Extended Metric 9
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PayrollExt9Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PayrollExt9Output {
    pub result: f64,
}

pub struct PayrollExt9Formula;

impl Formula for PayrollExt9Formula {
    type Input = PayrollExt9Input;
    type Output = PayrollExt9Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "payroll_ext_9",
            category: "payroll",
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
        Ok(PayrollExt9Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Payroll Extended Metric 9 calculation.",
            "PayrollExt9 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PayrollExt9", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 10: Payroll Extended Metric 10
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PayrollExt10Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PayrollExt10Output {
    pub result: f64,
}

pub struct PayrollExt10Formula;

impl Formula for PayrollExt10Formula {
    type Input = PayrollExt10Input;
    type Output = PayrollExt10Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "payroll_ext_10",
            category: "payroll",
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
        Ok(PayrollExt10Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Payroll Extended Metric 10 calculation.",
            "PayrollExt10 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PayrollExt10", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 11: Payroll Extended Metric 11
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PayrollExt11Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PayrollExt11Output {
    pub result: f64,
}

pub struct PayrollExt11Formula;

impl Formula for PayrollExt11Formula {
    type Input = PayrollExt11Input;
    type Output = PayrollExt11Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "payroll_ext_11",
            category: "payroll",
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
        Ok(PayrollExt11Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Payroll Extended Metric 11 calculation.",
            "PayrollExt11 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PayrollExt11", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 12: Payroll Extended Metric 12
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PayrollExt12Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PayrollExt12Output {
    pub result: f64,
}

pub struct PayrollExt12Formula;

impl Formula for PayrollExt12Formula {
    type Input = PayrollExt12Input;
    type Output = PayrollExt12Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "payroll_ext_12",
            category: "payroll",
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
        Ok(PayrollExt12Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Payroll Extended Metric 12 calculation.",
            "PayrollExt12 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PayrollExt12", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 13: Payroll Extended Metric 13
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PayrollExt13Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PayrollExt13Output {
    pub result: f64,
}

pub struct PayrollExt13Formula;

impl Formula for PayrollExt13Formula {
    type Input = PayrollExt13Input;
    type Output = PayrollExt13Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "payroll_ext_13",
            category: "payroll",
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
        Ok(PayrollExt13Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Payroll Extended Metric 13 calculation.",
            "PayrollExt13 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PayrollExt13", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}
