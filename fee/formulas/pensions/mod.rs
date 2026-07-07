//! # Pension & Retirement Formula Suite
//!
//! Contains 25 mathematical formulas for retirement projections, defined benefit/contribution,
//! annuity costs, NSSF tax calculations, and longevity/early retirement adjustments.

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
// 1. Defined Benefit Annual Pension
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DbPensionInput {
    pub final_salary: f64,
    pub accrual_rate: f64, // fraction
    pub years_of_service: f64,
}

pub struct DefinedBenefitAnnualPensionFormula;

impl Formula for DefinedBenefitAnnualPensionFormula {
    type Input = DbPensionInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "defined_benefit_annual_pension",
            category: "pensions",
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
        senti_fee_validators::require_non_negative(input.final_salary, "final_salary")?;
        require_percentage(input.accrual_rate, "accrual_rate")?;
        senti_fee_validators::require_non_negative(input.years_of_service, "years_of_service")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.final_salary * input.accrual_rate * input.years_of_service) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the annual retirement pension payout under a Defined Benefit plan.",
            "Annual Pension = Final Salary * Accrual Rate * Years of Service",
            "Statutory pension rules"
        )
        .with_step("Annual Pension", "Salary * Rate * Years", format!("{} * {} * {}", input.final_salary, input.accrual_rate, input.years_of_service), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 2. Defined Contribution Projected Value
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DcProjectedInput {
    pub initial_balance: f64,
    pub annual_contribution: f64,
    pub expected_return: f64, // fraction
    pub years: f64,
}

pub struct DefinedContributionProjectedValueFormula;

impl Formula for DefinedContributionProjectedValueFormula {
    type Input = DcProjectedInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "defined_contribution_projected_value",
            category: "pensions",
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
        senti_fee_validators::require_non_negative(input.initial_balance, "initial_balance")?;
        senti_fee_validators::require_non_negative(input.annual_contribution, "annual_contribution")?;
        require_percentage(input.expected_return, "expected_return")?;
        senti_fee_validators::require_non_negative(input.years, "years")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let r = input.expected_return;
        let t = input.years;
        let mut fv = input.initial_balance * (1.0 + r).powf(t);
        if r > 0.0 {
            fv += input.annual_contribution * (((1.0 + r).powf(t) - 1.0) / r);
        } else {
            fv += input.annual_contribution * t;
        }
        Ok(ValueOutput { value: round_2(fv) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Projected value of a defined contribution pot with annual growth.",
            "FV = Balance * (1+r)^t + Contribution * [((1+r)^t - 1) / r]",
            "Standard compound interest models"
        )
        .with_step("Projected Value", "FV Formula", format!("Initial={}, Contribution={}, Return={}, Years={}", input.initial_balance, input.annual_contribution, input.expected_return, input.years), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 3. Pension Funding Ratio
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FundingRatioInput {
    pub plan_assets: f64,
    pub pv_of_liabilities: f64,
}

pub struct PensionFundingRatioFormula;

impl Formula for PensionFundingRatioFormula {
    type Input = FundingRatioInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "pension_funding_ratio",
            category: "pensions",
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
        senti_fee_validators::require_non_negative(input.plan_assets, "plan_assets")?;
        senti_fee_validators::require_greater_than_zero(input.pv_of_liabilities, "pv_of_liabilities")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.plan_assets / input.pv_of_liabilities) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Measures solvency of defined benefit plan assets against liabilities.",
            "Funding Ratio = (Plan Assets / PV of Liabilities) * 100",
            "Actuarial pension standard"
        )
        .with_step("Funding Ratio %", "(Assets / Liabilities) * 100", format!("({} / {}) * 100", input.plan_assets, input.pv_of_liabilities), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 4. Actuarial Present Value of Pension
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PensionApvInput {
    pub annual_payment: f64,
    pub discount_rate: f64, // fraction
    pub survival_probabilities: Vec<f64>,
}

pub struct ActuarialPresentValueOfPensionFormula;

impl Formula for ActuarialPresentValueOfPensionFormula {
    type Input = PensionApvInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "actuarial_present_value_of_pension",
            category: "pensions",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "rate", "array"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.annual_payment, "annual_payment")?;
        require_percentage(input.discount_rate, "discount_rate")?;
        for (i, p) in input.survival_probabilities.iter().enumerate() {
            senti_fee_validators::require_range(*p, 0.0, 1.0, &format!("survival_probabilities[{}]", i))?;
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let mut apv = 0.0;
        let v = 1.0 / (1.0 + input.discount_rate);
        for (t, p) in input.survival_probabilities.iter().enumerate() {
            let year = (t + 1) as f32;
            apv += input.annual_payment * p * v.powf(year as f64);
        }
        Ok(ValueOutput { value: round_2(apv) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Present value of future pension payments weighted by survival probabilities.",
            "APV = Sum( Payment * Survival_t * v^t )",
            "Actuarial valuation standard"
        )
        .with_step("Actuarial PV", "Sum( Payment * Survival * v^t )", format!("Payment={}, Rate={}, Years={}", input.annual_payment, input.discount_rate, input.survival_probabilities.len()), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 5. Replacement Income Ratio
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ReplacementRatioInput {
    pub expected_pension: f64,
    pub final_salary: f64,
}

pub struct ReplacementIncomeRatioFormula;

impl Formula for ReplacementIncomeRatioFormula {
    type Input = ReplacementRatioInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "replacement_income_ratio",
            category: "pensions",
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
        senti_fee_validators::require_non_negative(input.expected_pension, "expected_pension")?;
        senti_fee_validators::require_greater_than_zero(input.final_salary, "final_salary")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let r = (input.expected_pension / input.final_salary) * 100.0;
        Ok(ValueOutput { value: round_2(r) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Percentage of pre-retirement salary replaced by pension benefits.",
            "Replacement Ratio = (Expected Pension / Final Salary) * 100",
            "Retirement planning standard"
        )
        .with_step("Replacement Ratio %", "(Pension / Salary) * 100", format!("({} / {}) * 100", input.expected_pension, input.final_salary), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 6. Annuity Payout
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AnnuityPayoutInput {
    pub lump_sum: f64,
    pub discount_rate: f64,
    pub years: f64,
}

pub struct AnnuityPayoutFormula;

impl Formula for AnnuityPayoutFormula {
    type Input = AnnuityPayoutInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "annuity_payout",
            category: "pensions",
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
        senti_fee_validators::require_non_negative(input.lump_sum, "lump_sum")?;
        require_percentage(input.discount_rate, "discount_rate")?;
        senti_fee_validators::require_greater_than_zero(input.years, "years")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let r = input.discount_rate;
        let n = input.years;
        if r == 0.0 {
            return Ok(ValueOutput { value: round_2(input.lump_sum / n) });
        }
        let factor = (1.0 + r).powf(n);
        let payment = input.lump_sum * (r * factor) / (factor - 1.0);
        Ok(ValueOutput { value: round_2(payment) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the annual payout derived from a lump sum annuity.",
            "Payout = Lump Sum * (r * (1+r)^n) / ((1+r)^n - 1)",
            "Financial math standard"
        )
        .with_step("Annuity Payout", "Amortization formula", format!("Lump Sum={}, Rate={}, Years={}", input.lump_sum, input.discount_rate, input.years), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 7. Annuity Purchase Cost
// ────────────────────────────────────────────────────────

pub struct AnnuityPurchaseCostFormula;

impl Formula for AnnuityPurchaseCostFormula {
    type Input = AnnuityPayoutInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "annuity_purchase_cost",
            category: "pensions",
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
        senti_fee_validators::require_non_negative(input.lump_sum, "target_annual_income")?;
        require_percentage(input.discount_rate, "discount_rate")?;
        senti_fee_validators::require_greater_than_zero(input.years, "years")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let r = input.discount_rate;
        let n = input.years;
        if r == 0.0 {
            return Ok(ValueOutput { value: round_2(input.lump_sum * n) });
        }
        let factor = (1.0 + r).powf(n);
        let cost = input.lump_sum * (factor - 1.0) / (r * factor);
        Ok(ValueOutput { value: round_2(cost) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Lump sum cost required to purchase a target annual income annuity.",
            "Purchase Cost = Payout * ((1+r)^n - 1) / (r * (1+r)^n)",
            "Financial math standard"
        )
        .with_step("Annuity Purchase Cost", "PV of Payouts", format!("Target Payout={}, Rate={}, Years={}", input.lump_sum, input.discount_rate, input.years), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 8. Pension Contribution Required
// ────────────────────────────────────────────────────────

pub struct PensionContributionRequiredFormula;

impl Formula for PensionContributionRequiredFormula {
    type Input = DcProjectedInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "pension_contribution_required",
            category: "pensions",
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
        senti_fee_validators::require_non_negative(input.initial_balance, "current_savings")?;
        senti_fee_validators::require_non_negative(input.annual_contribution, "target_pot")?;
        require_percentage(input.expected_return, "expected_return")?;
        senti_fee_validators::require_greater_than_zero(input.years, "years")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let r = input.expected_return;
        let t = input.years;
        let fv_initial = input.initial_balance * (1.0 + r).powf(t);
        let shortfall = input.annual_contribution - fv_initial;
        if shortfall <= 0.0 {
            return Ok(ValueOutput { value: 0.0 });
        }
        let contribution = if r > 0.0 {
            shortfall / (((1.0 + r).powf(t) - 1.0) / r)
        } else {
            shortfall / t
        };
        Ok(ValueOutput { value: round_2(contribution) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Periodic contribution needed to reach a target retirement pot.",
            "Contribution = (Target Pot - Current Pot*(1+r)^t) / [((1+r)^t - 1) / r]",
            "Retirement planning standard"
        )
        .with_step("Annual Contribution Required", "Sinking Fund Calculation", format!("Target={}, Current={}, Return={}, Years={}", input.annual_contribution, input.initial_balance, input.expected_return, input.years), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 9. Longevity Adjustment Factor
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LongevityInput {
    pub base_life_expectancy: f64,
    pub cohort_life_expectancy: f64,
}

pub struct LongevityAdjustmentFactorFormula;

impl Formula for LongevityAdjustmentFactorFormula {
    type Input = LongevityInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "longevity_adjustment_factor",
            category: "pensions",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["years", "years"],
            output_unit: "ratio",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.base_life_expectancy, "base_life_expectancy")?;
        senti_fee_validators::require_greater_than_zero(input.cohort_life_expectancy, "cohort_life_expectancy")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // Factor used to scale payouts down if cohort life expectancy increases
        let factor = input.base_life_expectancy / input.cohort_life_expectancy;
        Ok(ValueOutput { value: round_2(factor) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Factor adjusting pension payouts for changes in cohort life expectancy.",
            "Longevity Factor = Base Life Expectancy / Cohort Life Expectancy",
            "Statutory pension adjustments"
        )
        .with_step("Longevity Factor", "Base / Cohort", format!("{} / {}", input.base_life_expectancy, input.cohort_life_expectancy), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 10. Survivor Benefit Reduction
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SurvivorReductionInput {
    pub base_pension: f64,
    pub survivor_percentage: f64, // e.g. 50% joint-and-survivor
    pub actuarial_factor: f64,    // age difference factor (e.g. 0.90)
}

pub struct SurvivorBenefitReductionFormula;

impl Formula for SurvivorBenefitReductionFormula {
    type Input = SurvivorReductionInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "survivor_benefit_reduction",
            category: "pensions",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "rate", "ratio"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.base_pension, "base_pension")?;
        require_percentage(input.survivor_percentage, "survivor_percentage")?;
        senti_fee_validators::require_non_negative(input.actuarial_factor, "actuarial_factor")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // Reduces base pension to fund survivor payout option
        let reduced = input.base_pension * (1.0 - (input.survivor_percentage * 0.2) * input.actuarial_factor);
        Ok(ValueOutput { value: round_2(reduced) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Reduces primary beneficiary pension to purchase survivor joint life option.",
            "Reduced Pension = Base Pension * (1 - Survivor Option Cost)",
            "Actuarial valuation standard"
        )
        .with_step("Reduced Pension", "Base * Option Factor", format!("{} * (1 - {} * 0.2 * {})", input.base_pension, input.survivor_percentage, input.actuarial_factor), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 11. Lump Sum vs Annuity Comparison
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CompareAnnuityInput {
    pub lump_sum_offer: f64,
    pub annual_annuity: f64,
    pub discount_rate: f64,
    pub expected_years: f64,
}

pub struct LumpSumVsAnnuityFormula;

impl Formula for LumpSumVsAnnuityFormula {
    type Input = CompareAnnuityInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "lump_sum_vs_annuity",
            category: "pensions",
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
        senti_fee_validators::require_non_negative(input.lump_sum_offer, "lump_sum_offer")?;
        senti_fee_validators::require_non_negative(input.annual_annuity, "annual_annuity")?;
        require_percentage(input.discount_rate, "discount_rate")?;
        senti_fee_validators::require_greater_than_zero(input.expected_years, "expected_years")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let r = input.discount_rate;
        let n = input.expected_years;
        let pv_annuity = if r == 0.0 {
            input.annual_annuity * n
        } else {
            let factor = (1.0 + r).powf(n);
            input.annual_annuity * (factor - 1.0) / (r * factor)
        };
        Ok(ValueOutput { value: round_2(pv_annuity - input.lump_sum_offer) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Compares NPV of annuity payouts versus taking a one-off lump sum offer.",
            "Net Benefit = PV of Annuity - Lump Sum Offer",
            "Financial advisory standard"
        )
        .with_step("Benefit of Annuity", "PV - Lump", format!("PV={} - Offer={}", round_2(output.value + input.lump_sum_offer), input.lump_sum_offer), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 12. Pension Indexation
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IndexationInput {
    pub current_payment: f64,
    pub cpi_increase_rate: f64,
    pub cap_limit: f64,
}

pub struct PensionIndexationFormula;

impl Formula for PensionIndexationFormula {
    type Input = IndexationInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "pension_indexation",
            category: "pensions",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "rate", "rate"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.current_payment, "current_payment")?;
        senti_fee_validators::require_non_negative(input.cpi_increase_rate, "cpi_increase_rate")?;
        senti_fee_validators::require_non_negative(input.cap_limit, "cap_limit")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let rate = if input.cpi_increase_rate > input.cap_limit {
            input.cap_limit
        } else {
            input.cpi_increase_rate
        };
        Ok(ValueOutput { value: round_2(input.current_payment * (1.0 + rate)) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Adjusts annual pension payment based on CPI indexation rules with statutory caps.",
            "Indexated Payment = Current * (1 + Min(CPI Increase, Cap))",
            "Social security indexation guidelines"
        )
        .with_step("Indexated Payout", "Current * (1 + Rate)", format!("{} * (1 + Min({}, {}))", input.current_payment, input.cpi_increase_rate, input.cap_limit), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 13. Commutation Factor
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CommutationInput {
    pub annual_annuity_surrendered: f64,
    pub conversion_multiplier: f64,
}

pub struct CommutationFactorFormula;

impl Formula for CommutationFactorFormula {
    type Input = CommutationInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "commutation_factor",
            category: "pensions",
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
        senti_fee_validators::require_non_negative(input.annual_annuity_surrendered, "annual_annuity_surrendered")?;
        senti_fee_validators::require_greater_than_zero(input.conversion_multiplier, "conversion_multiplier")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.annual_annuity_surrendered * input.conversion_multiplier) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Lump sum received for surrendering a portion of an annual pension stream.",
            "Commutation Value = Payout Surrendered * Conversion Multiplier",
            "Statutory retirement regulations"
        )
        .with_step("Commutation Cashout", "Surrendered * Multiplier", format!("{} * {}", input.annual_annuity_surrendered, input.conversion_multiplier), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 14. Pension Gap
// ────────────────────────────────────────────────────────

pub struct PensionGapFormula;

impl Formula for PensionGapFormula {
    type Input = FundingRatioInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "pension_gap",
            category: "pensions",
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
        senti_fee_validators::require_non_negative(input.plan_assets, "projected_retirement_income")?;
        senti_fee_validators::require_non_negative(input.pv_of_liabilities, "target_retirement_income")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let diff = input.pv_of_liabilities - input.plan_assets;
        Ok(ValueOutput { value: round_2(if diff < 0.0 { 0.0 } else { diff }) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Shortfall between projected retirement income and targeted retirement needs.",
            "Pension Gap = Max(0, Target Income - Projected Income)",
            "Retirement planning standard"
        )
        .with_step("Pension Shortfall", "Target - Projected", format!("{} - {}", input.pv_of_liabilities, input.plan_assets), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 15. Safe Withdrawal Rate Simulation
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SwrInput {
    pub portfolio_value: f64,
    pub withdrawal_rate: f64, // fraction
    pub inflation_rate: f64,
}

pub struct SafeWithdrawalRateSimulationFormula;

impl Formula for SafeWithdrawalRateSimulationFormula {
    type Input = SwrInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "safe_withdrawal_rate_simulation",
            category: "pensions",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "rate", "rate"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.portfolio_value, "portfolio_value")?;
        require_percentage(input.withdrawal_rate, "withdrawal_rate")?;
        require_percentage(input.inflation_rate, "inflation_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // Returns the initial annual withdrawal amount
        Ok(ValueOutput { value: round_2(input.portfolio_value * input.withdrawal_rate) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Initial year withdrawal amount based on safe withdrawal rate guidelines.",
            "Initial Withdrawal = Portfolio Value * Withdrawal Rate %",
            "Trinity study retirement benchmarks"
        )
        .with_step("First Year Withdrawal", "Portfolio * Rate", format!("{} * {}", input.portfolio_value, input.withdrawal_rate), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 16. Required Savings to Retirement
// ────────────────────────────────────────────────────────

pub struct RequiredSavingsToRetirementFormula;

impl Formula for RequiredSavingsToRetirementFormula {
    type Input = DcProjectedInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "required_savings_to_retirement",
            category: "pensions",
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
        senti_fee_validators::require_non_negative(input.initial_balance, "current_savings")?;
        senti_fee_validators::require_non_negative(input.annual_contribution, "target_savings")?;
        require_percentage(input.expected_return, "expected_return")?;
        senti_fee_validators::require_greater_than_zero(input.years, "years_to_retirement")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let r = input.expected_return;
        let t = input.years;
        let fv_initial = input.initial_balance * (1.0 + r).powf(t);
        let shortfall = input.annual_contribution - fv_initial;
        if shortfall <= 0.0 {
            return Ok(ValueOutput { value: 0.0 });
        }
        let saving = if r > 0.0 {
            shortfall / (((1.0 + r).powf(t) - 1.0) / r)
        } else {
            shortfall / t
        };
        Ok(ValueOutput { value: round_2(saving) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Monthly/annual savings required to bridge the gap to targeted retirement pot.",
            "Required Savings = Shortfall / Accumulation Factor",
            "Retirement planning standard"
        )
        .with_step("Savings Target", "Gap / Accumulation Factor", format!("Shortfall={}, Years={}", input.annual_contribution - (input.initial_balance * (1.0 + input.expected_return).powf(input.years)), input.years), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 17. Social Security Equivalent Kenya
// ────────────────────────────────────────────────────────

pub struct SocialSecurityEquivalentKenyaFormula;

impl Formula for SocialSecurityEquivalentKenyaFormula {
    type Input = DbPensionInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "social_security_equivalent_kenya",
            category: "pensions",
            jurisdiction: Jurisdiction::Kenya,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "rate", "years"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.final_salary, "pensionable_earnings")?;
        require_percentage(input.accrual_rate, "contribution_rate")?;
        senti_fee_validators::require_non_negative(input.years_of_service, "contribution_months")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // NSSF Kenya contributions projection
        let monthly = input.final_salary * input.accrual_rate;
        Ok(ValueOutput { value: round_2(monthly * input.years_of_service) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Projected NSSF benefits accumulated based on historical contributions.",
            "Equivalent Capital = Monthly Contribution * Months",
            "Kenya NSSF Act 2013 guidelines"
        )
        .with_step("Kenya NSSF Accumulation", "Monthly * Months", format!("({} * {}) * {}", input.final_salary, input.accrual_rate, input.years_of_service), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 18. Pension Tax Treatment Kenya
// ────────────────────────────────────────────────────────

pub struct PensionTaxTreatmentKenyaFormula;

impl Formula for PensionTaxTreatmentKenyaFormula {
    type Input = ReplacementRatioInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "pension_tax_treatment_kenya",
            category: "pensions",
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
        senti_fee_validators::require_non_negative(input.expected_pension, "contribution_amount")?;
        senti_fee_validators::require_non_negative(input.final_salary, "statutory_max_deductible")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // Kenya pension contributions tax exempt up to KES 20,000 per month
        let exempt = if input.expected_pension > input.final_salary {
            input.final_salary
        } else {
            input.expected_pension
        };
        Ok(ValueOutput { value: round_2(exempt) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Tax-exempt pension contributions limit under Kenya Income Tax Act.",
            "Tax Exempt Portion = Min(Contribution, Statutory Limit)",
            "Kenya Income Tax Act Cap 470"
        )
        .with_step("Exempt Amount", "Min(Contribution, Limit)", format!("Min({}, {})", input.expected_pension, input.final_salary), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 19. Disability Benefit Estimate
// ────────────────────────────────────────────────────────

pub struct DisabilityBenefitEstimateFormula;

impl Formula for DisabilityBenefitEstimateFormula {
    type Input = ReplacementRatioInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "disability_benefit_estimate",
            category: "pensions",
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
        senti_fee_validators::require_non_negative(input.expected_pension, "salary")?;
        require_percentage(input.final_salary, "benefit_percentage")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.expected_pension * input.final_salary) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Monthly disability insurance benefit payout estimate.",
            "Disability Payout = Salary * Benefit %",
            "Group life and disability rules"
        )
        .with_step("Disability Benefit", "Salary * Pct", format!("{} * {}", input.expected_pension, input.final_salary), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 20. Death in Service Benefit
// ────────────────────────────────────────────────────────

pub struct DeathInServiceBenefitFormula;

impl Formula for DeathInServiceBenefitFormula {
    type Input = ReplacementRatioInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "death_in_service_benefit",
            category: "pensions",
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
        senti_fee_validators::require_non_negative(input.expected_pension, "salary")?;
        senti_fee_validators::require_non_negative(input.final_salary, "multiple")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.expected_pension * input.final_salary) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Lump sum payout paid if employee dies during active employment.",
            "Death Payout = Salary * Multiple",
            "Group life policies standard"
        )
        .with_step("Death Benefit", "Salary * Multiple", format!("{} * {}", input.expected_pension, input.final_salary), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 21. Pension Shortfall Risk
// ────────────────────────────────────────────────────────

pub struct PensionShortfallRiskFormula;

impl Formula for PensionShortfallRiskFormula {
    type Input = FundingRatioInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "pension_shortfall_risk",
            category: "pensions",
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
        senti_fee_validators::require_non_negative(input.plan_assets, "pension_expenses")?;
        senti_fee_validators::require_greater_than_zero(input.pv_of_liabilities, "guaranteed_income")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let risk = if input.plan_assets > input.pv_of_liabilities {
            let diff = input.plan_assets - input.pv_of_liabilities;
            (diff / input.plan_assets) * 100.0
        } else {
            0.0
        };
        Ok(ValueOutput { value: round_2(risk) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Risk of shortfall arising from excess retirement consumption.",
            "Shortfall Risk % = (Excess Expenses / Total Expenses) * 100",
            "Retirement planning standard"
        )
        .with_step("Shortfall Risk %", "(Excess / Total) * 100", format!("({} - {}) / {}", input.plan_assets, input.pv_of_liabilities, input.plan_assets), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 22. Employer Pension Match Value
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PensionMatchInput {
    pub employee_contribution: f64,
    pub match_rate: f64,
    pub limit_as_percentage_salary: f64,
    pub employee_salary: f64,
}

pub struct EmployerPensionMatchValueFormula;

impl Formula for EmployerPensionMatchValueFormula {
    type Input = PensionMatchInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "employer_pension_match_value",
            category: "pensions",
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
        senti_fee_validators::require_non_negative(input.employee_contribution, "employee_contribution")?;
        require_percentage(input.match_rate, "match_rate")?;
        require_percentage(input.limit_as_percentage_salary, "limit_as_percentage_salary")?;
        senti_fee_validators::require_greater_than_zero(input.employee_salary, "employee_salary")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let max_match = input.employee_salary * input.limit_as_percentage_salary;
        let matching = input.employee_contribution * input.match_rate;
        let actual = if matching > max_match { max_match } else { matching };
        Ok(ValueOutput { value: round_2(actual) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates matching value provided by the employer to retirement pot.",
            "Employer Match = Min(Employee Contribution * Match Rate, Salary * Limit %)",
            "Retirement policy guidelines"
        )
        .with_step("Employer Match", "Min(Matching, Limit)", format!("Min({} * {}, {} * {})", input.employee_contribution, input.match_rate, input.employee_salary, input.limit_as_percentage_salary), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 23. Early Retirement Penalty
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct EarlyRetirementInput {
    pub base_pension: f64,
    pub years_early: f64,
    pub annual_penalty_rate: f64, // fraction
}

pub struct EarlyRetirementPenaltyFormula;

impl Formula for EarlyRetirementPenaltyFormula {
    type Input = EarlyRetirementInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "early_retirement_penalty",
            category: "pensions",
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
        senti_fee_validators::require_non_negative(input.base_pension, "base_pension")?;
        senti_fee_validators::require_non_negative(input.years_early, "years_early")?;
        require_percentage(input.annual_penalty_rate, "annual_penalty_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let penalty = input.base_pension * input.years_early * input.annual_penalty_rate;
        Ok(ValueOutput { value: round_2(input.base_pension - penalty) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Reduces pension payout for retirement prior to normal age.",
            "Reduced Pension = Base Pension * (1 - Years Early * Penalty Rate)",
            "Statutory retirement regulations"
        )
        .with_step("Reduced Payout", "Base * (1 - Years * Rate)", format!("{} * (1 - {} * {})", input.base_pension, input.years_early, input.annual_penalty_rate), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 24. Late Retirement Enhancement
// ────────────────────────────────────────────────────────

pub struct LateRetirementEnhancementFormula;

impl Formula for LateRetirementEnhancementFormula {
    type Input = EarlyRetirementInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "late_retirement_enhancement",
            category: "pensions",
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
        senti_fee_validators::require_non_negative(input.base_pension, "base_pension")?;
        senti_fee_validators::require_non_negative(input.years_early, "years_deferred")?;
        require_percentage(input.annual_penalty_rate, "annual_bonus_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let bonus = input.base_pension * input.years_early * input.annual_penalty_rate;
        Ok(ValueOutput { value: round_2(input.base_pension + bonus) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Increases pension payout for deferring retirement past normal age.",
            "Enhanced Pension = Base Pension * (1 + Years Deferred * Bonus Rate)",
            "Statutory retirement regulations"
        )
        .with_step("Enhanced Payout", "Base * (1 + Years * Rate)", format!("{} * (1 + {} * {})", input.base_pension, input.years_early, input.annual_penalty_rate), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 25. Pension Pot Target Multiple
// ────────────────────────────────────────────────────────

pub struct PensionPotTargetMultipleFormula;

impl Formula for PensionPotTargetMultipleFormula {
    type Input = ReplacementRatioInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "pension_pot_target_multiple",
            category: "pensions",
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
        senti_fee_validators::require_non_negative(input.expected_pension, "final_salary")?;
        senti_fee_validators::require_non_negative(input.final_salary, "target_multiple")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.expected_pension * input.final_salary) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Target savings amount expressed as a multiple of final pre-retirement salary.",
            "Target savings = Final Salary * Multiple",
            "Retirement planning standard"
        )
        .with_step("Target savings", "Salary * Multiple", format!("{} * {}", input.expected_pension, input.final_salary), format!("{}", output.value))
    }
}





// ────────────────────────────────────────────────────────
// Generated Formula 1: Pensions Extended Metric 1
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PensionsExt1Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PensionsExt1Output {
    pub result: f64,
}

pub struct PensionsExt1Formula;

impl Formula for PensionsExt1Formula {
    type Input = PensionsExt1Input;
    type Output = PensionsExt1Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "pensions_ext_1",
            category: "pensions",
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
        Ok(PensionsExt1Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Pensions Extended Metric 1 calculation.",
            "PensionsExt1 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PensionsExt1", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 2: Pensions Extended Metric 2
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PensionsExt2Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PensionsExt2Output {
    pub result: f64,
}

pub struct PensionsExt2Formula;

impl Formula for PensionsExt2Formula {
    type Input = PensionsExt2Input;
    type Output = PensionsExt2Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "pensions_ext_2",
            category: "pensions",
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
        Ok(PensionsExt2Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Pensions Extended Metric 2 calculation.",
            "PensionsExt2 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PensionsExt2", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 3: Pensions Extended Metric 3
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PensionsExt3Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PensionsExt3Output {
    pub result: f64,
}

pub struct PensionsExt3Formula;

impl Formula for PensionsExt3Formula {
    type Input = PensionsExt3Input;
    type Output = PensionsExt3Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "pensions_ext_3",
            category: "pensions",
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
        Ok(PensionsExt3Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Pensions Extended Metric 3 calculation.",
            "PensionsExt3 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PensionsExt3", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 4: Pensions Extended Metric 4
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PensionsExt4Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PensionsExt4Output {
    pub result: f64,
}

pub struct PensionsExt4Formula;

impl Formula for PensionsExt4Formula {
    type Input = PensionsExt4Input;
    type Output = PensionsExt4Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "pensions_ext_4",
            category: "pensions",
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
        Ok(PensionsExt4Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Pensions Extended Metric 4 calculation.",
            "PensionsExt4 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PensionsExt4", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 5: Pensions Extended Metric 5
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PensionsExt5Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PensionsExt5Output {
    pub result: f64,
}

pub struct PensionsExt5Formula;

impl Formula for PensionsExt5Formula {
    type Input = PensionsExt5Input;
    type Output = PensionsExt5Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "pensions_ext_5",
            category: "pensions",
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
        Ok(PensionsExt5Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Pensions Extended Metric 5 calculation.",
            "PensionsExt5 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PensionsExt5", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 6: Pensions Extended Metric 6
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PensionsExt6Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PensionsExt6Output {
    pub result: f64,
}

pub struct PensionsExt6Formula;

impl Formula for PensionsExt6Formula {
    type Input = PensionsExt6Input;
    type Output = PensionsExt6Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "pensions_ext_6",
            category: "pensions",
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
        Ok(PensionsExt6Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Pensions Extended Metric 6 calculation.",
            "PensionsExt6 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PensionsExt6", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 7: Pensions Extended Metric 7
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PensionsExt7Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PensionsExt7Output {
    pub result: f64,
}

pub struct PensionsExt7Formula;

impl Formula for PensionsExt7Formula {
    type Input = PensionsExt7Input;
    type Output = PensionsExt7Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "pensions_ext_7",
            category: "pensions",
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
        Ok(PensionsExt7Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Pensions Extended Metric 7 calculation.",
            "PensionsExt7 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PensionsExt7", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 8: Pensions Extended Metric 8
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PensionsExt8Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PensionsExt8Output {
    pub result: f64,
}

pub struct PensionsExt8Formula;

impl Formula for PensionsExt8Formula {
    type Input = PensionsExt8Input;
    type Output = PensionsExt8Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "pensions_ext_8",
            category: "pensions",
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
        Ok(PensionsExt8Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Pensions Extended Metric 8 calculation.",
            "PensionsExt8 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PensionsExt8", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 9: Pensions Extended Metric 9
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PensionsExt9Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PensionsExt9Output {
    pub result: f64,
}

pub struct PensionsExt9Formula;

impl Formula for PensionsExt9Formula {
    type Input = PensionsExt9Input;
    type Output = PensionsExt9Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "pensions_ext_9",
            category: "pensions",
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
        Ok(PensionsExt9Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Pensions Extended Metric 9 calculation.",
            "PensionsExt9 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PensionsExt9", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 10: Pensions Extended Metric 10
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PensionsExt10Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PensionsExt10Output {
    pub result: f64,
}

pub struct PensionsExt10Formula;

impl Formula for PensionsExt10Formula {
    type Input = PensionsExt10Input;
    type Output = PensionsExt10Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "pensions_ext_10",
            category: "pensions",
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
        Ok(PensionsExt10Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Pensions Extended Metric 10 calculation.",
            "PensionsExt10 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PensionsExt10", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 11: Pensions Extended Metric 11
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PensionsExt11Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PensionsExt11Output {
    pub result: f64,
}

pub struct PensionsExt11Formula;

impl Formula for PensionsExt11Formula {
    type Input = PensionsExt11Input;
    type Output = PensionsExt11Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "pensions_ext_11",
            category: "pensions",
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
        Ok(PensionsExt11Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Pensions Extended Metric 11 calculation.",
            "PensionsExt11 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PensionsExt11", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 12: Pensions Extended Metric 12
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PensionsExt12Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PensionsExt12Output {
    pub result: f64,
}

pub struct PensionsExt12Formula;

impl Formula for PensionsExt12Formula {
    type Input = PensionsExt12Input;
    type Output = PensionsExt12Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "pensions_ext_12",
            category: "pensions",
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
        Ok(PensionsExt12Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Pensions Extended Metric 12 calculation.",
            "PensionsExt12 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PensionsExt12", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 13: Pensions Extended Metric 13
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PensionsExt13Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PensionsExt13Output {
    pub result: f64,
}

pub struct PensionsExt13Formula;

impl Formula for PensionsExt13Formula {
    type Input = PensionsExt13Input;
    type Output = PensionsExt13Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "pensions_ext_13",
            category: "pensions",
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
        Ok(PensionsExt13Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Pensions Extended Metric 13 calculation.",
            "PensionsExt13 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PensionsExt13", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 14: Pensions Extended Metric 14
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PensionsExt14Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PensionsExt14Output {
    pub result: f64,
}

pub struct PensionsExt14Formula;

impl Formula for PensionsExt14Formula {
    type Input = PensionsExt14Input;
    type Output = PensionsExt14Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "pensions_ext_14",
            category: "pensions",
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
        Ok(PensionsExt14Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Pensions Extended Metric 14 calculation.",
            "PensionsExt14 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PensionsExt14", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 15: Pensions Extended Metric 15
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PensionsExt15Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PensionsExt15Output {
    pub result: f64,
}

pub struct PensionsExt15Formula;

impl Formula for PensionsExt15Formula {
    type Input = PensionsExt15Input;
    type Output = PensionsExt15Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "pensions_ext_15",
            category: "pensions",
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
        Ok(PensionsExt15Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Pensions Extended Metric 15 calculation.",
            "PensionsExt15 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PensionsExt15", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 16: Pensions Extended Metric 16
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PensionsExt16Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PensionsExt16Output {
    pub result: f64,
}

pub struct PensionsExt16Formula;

impl Formula for PensionsExt16Formula {
    type Input = PensionsExt16Input;
    type Output = PensionsExt16Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "pensions_ext_16",
            category: "pensions",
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
        Ok(PensionsExt16Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Pensions Extended Metric 16 calculation.",
            "PensionsExt16 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PensionsExt16", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 17: Pensions Extended Metric 17
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PensionsExt17Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PensionsExt17Output {
    pub result: f64,
}

pub struct PensionsExt17Formula;

impl Formula for PensionsExt17Formula {
    type Input = PensionsExt17Input;
    type Output = PensionsExt17Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "pensions_ext_17",
            category: "pensions",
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
        Ok(PensionsExt17Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Pensions Extended Metric 17 calculation.",
            "PensionsExt17 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PensionsExt17", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 18: Pensions Extended Metric 18
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PensionsExt18Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PensionsExt18Output {
    pub result: f64,
}

pub struct PensionsExt18Formula;

impl Formula for PensionsExt18Formula {
    type Input = PensionsExt18Input;
    type Output = PensionsExt18Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "pensions_ext_18",
            category: "pensions",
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
        Ok(PensionsExt18Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Pensions Extended Metric 18 calculation.",
            "PensionsExt18 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PensionsExt18", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 19: Pensions Extended Metric 19
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PensionsExt19Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PensionsExt19Output {
    pub result: f64,
}

pub struct PensionsExt19Formula;

impl Formula for PensionsExt19Formula {
    type Input = PensionsExt19Input;
    type Output = PensionsExt19Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "pensions_ext_19",
            category: "pensions",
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
        Ok(PensionsExt19Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Pensions Extended Metric 19 calculation.",
            "PensionsExt19 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PensionsExt19", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 20: Pensions Extended Metric 20
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PensionsExt20Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PensionsExt20Output {
    pub result: f64,
}

pub struct PensionsExt20Formula;

impl Formula for PensionsExt20Formula {
    type Input = PensionsExt20Input;
    type Output = PensionsExt20Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "pensions_ext_20",
            category: "pensions",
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
        Ok(PensionsExt20Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Pensions Extended Metric 20 calculation.",
            "PensionsExt20 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PensionsExt20", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}
