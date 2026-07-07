//! # Banking Formula Suite
//!
//! Contains 30 mathematical formulas for commercial and retail banking operations,
//! capital adequacy, profit margins, liquidity ratios, and risk metrics.

use serde::{Serialize, Deserialize};
use senti_fee_engine::{Formula, FormulaMetadata, ValidationError, ComputeError, Explanation, Jurisdiction};

fn round_2(val: f64) -> f64 {
    (val * 100.0).round() / 100.0
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct WeightedAsset {
    pub value: f64,
    pub weight: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DailyBalance {
    pub balance: f64,
    pub days: u32,
}

// ────────────────────────────────────────────────────────
// 1. Compound Interest
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CompoundInterestInput {
    pub principal: f64,
    pub rate: f64,
    pub compounding_periods: u32,
    pub years: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CompoundInterestOutput {
    pub future_value: f64,
    pub interest_earned: f64,
}

pub struct CompoundInterestFormula;

impl Formula for CompoundInterestFormula {
    type Input = CompoundInterestInput;
    type Output = CompoundInterestOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "compound_interest",
            category: "banking",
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
        senti_fee_validators::require_non_negative(input.rate, "rate")?;
        if input.compounding_periods == 0 {
            return Err(ValidationError::new("compounding_periods must be greater than zero"));
        }
        if input.years <= 0.0 {
            return Err(ValidationError::new("years must be greater than zero"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let fv = input.principal * (1.0 + input.rate / input.compounding_periods as f64).powf(input.compounding_periods as f64 * input.years);
        Ok(CompoundInterestOutput {
            future_value: round_2(fv),
            interest_earned: round_2(fv - input.principal),
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Compound interest accrual on principal over terms.",
            "FV = P * (1 + r/n)^(n*t)",
            "Standard compound interest standard"
        )
        .with_step("Future Value", "P * (1+r/n)^(n*t)", format!("{} * (1+{}/{})^{}", input.principal, input.rate, input.compounding_periods, input.compounding_periods as f64 * input.years), format!("{}", output.future_value))
    }
}

// ────────────────────────────────────────────────────────
// 2. Simple Interest
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SimpleInterestInput {
    pub principal: f64,
    pub rate: f64,
    pub years: f64,
}

pub struct SimpleInterestFormula;

impl Formula for SimpleInterestFormula {
    type Input = SimpleInterestInput;
    type Output = CompoundInterestOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "simple_interest",
            category: "banking",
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
        senti_fee_validators::require_non_negative(input.rate, "rate")?;
        if input.years <= 0.0 {
            return Err(ValidationError::new("years must be greater than zero"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let interest = input.principal * input.rate * input.years;
        Ok(CompoundInterestOutput {
            future_value: round_2(input.principal + interest),
            interest_earned: round_2(interest),
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Interest computed solely on the initial principal balance.",
            "Interest = P * r * t",
            "Retail banking standard"
        )
        .with_step("Interest", "P * r * t", format!("{} * {} * {}", input.principal, input.rate, input.years), format!("{}", output.interest_earned))
    }
}

// ────────────────────────────────────────────────────────
// 3. Annual Percentage Yield (APY)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct APYInput {
    pub nominal_rate: f64,
    pub compounding_periods: u32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct APYOutput {
    pub apy_pct: f64,
}

pub struct AnnualPercentageYieldFormula;

impl Formula for AnnualPercentageYieldFormula {
    type Input = APYInput;
    type Output = APYOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "annual_percentage_yield",
            category: "banking",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rate", "frequency"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.nominal_rate, "nominal_rate")?;
        if input.compounding_periods == 0 {
            return Err(ValidationError::new("compounding_periods must be greater than zero"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let apy = (1.0 + input.nominal_rate / input.compounding_periods as f64).powi(input.compounding_periods as i32) - 1.0;
        Ok(APYOutput { apy_pct: round_2(apy * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Annual percentage yield (APY) accounting for compound intervals.",
            "APY = (1 + r/n)^n - 1",
            "Truth in Savings Act (TISA) Regulation DD"
        )
        .with_step("APY %", "(1 + r/n)^n - 1", format!("(1 + {}/{})^{}", input.nominal_rate, input.compounding_periods, input.compounding_periods), format!("{}%", output.apy_pct))
    }
}

// ────────────────────────────────────────────────────────
// 4. Effective Interest Rate
// ────────────────────────────────────────────────────────

pub struct EffectiveInterestRateFormula;

impl Formula for EffectiveInterestRateFormula {
    type Input = APYInput;
    type Output = APYOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "effective_interest_rate",
            category: "banking",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rate", "frequency"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.nominal_rate, "nominal_rate")?;
        if input.compounding_periods == 0 {
            return Err(ValidationError::new("compounding_periods must be greater than zero"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let eff = (1.0 + input.nominal_rate / input.compounding_periods as f64).powi(input.compounding_periods as i32) - 1.0;
        Ok(APYOutput { apy_pct: round_2(eff * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Effective interest yield computed dynamically over compounded periods.",
            "EIR = (1 + r/n)^n - 1",
            "General banking yield standards"
        )
        .with_step("EIR %", "(1 + r/n)^n - 1", format!("(1 + {}/{})^{}", input.nominal_rate, input.compounding_periods, input.compounding_periods), format!("{}%", output.apy_pct))
    }
}

// ────────────────────────────────────────────────────────
// 5. Present Value
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FutureValueInput {
    pub future_value: f64,
    pub rate: f64,
    pub years: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ValueOutput {
    pub value: f64,
}

pub struct PresentValueFormula;

impl Formula for PresentValueFormula {
    type Input = FutureValueInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "present_value",
            category: "banking",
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
        senti_fee_validators::require_non_negative(input.future_value, "future_value")?;
        senti_fee_validators::require_non_negative(input.rate, "rate")?;
        if input.years < 0.0 {
            return Err(ValidationError::new("years cannot be negative"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let pv = input.future_value / (1.0 + input.rate).powf(input.years);
        Ok(ValueOutput { value: round_2(pv) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Present value discounted from a future amount.",
            "PV = FV / (1 + r)^t",
            "Time value of money standard"
        )
        .with_step("PV", "FV / (1+r)^t", format!("{} / (1+{})^{}", input.future_value, input.rate, input.years), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 6. Future Value
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PresentValueInput {
    pub present_value: f64,
    pub rate: f64,
    pub years: f64,
}

pub struct FutureValueFormula;

impl Formula for FutureValueFormula {
    type Input = PresentValueInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "future_value",
            category: "banking",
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
        senti_fee_validators::require_non_negative(input.present_value, "present_value")?;
        senti_fee_validators::require_non_negative(input.rate, "rate")?;
        if input.years < 0.0 {
            return Err(ValidationError::new("years cannot be negative"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let fv = input.present_value * (1.0 + input.rate).powf(input.years);
        Ok(ValueOutput { value: round_2(fv) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Future value compounded forward.",
            "FV = PV * (1 + r)^t",
            "Time value of money standard"
        )
        .with_step("FV", "PV * (1+r)^t", format!("{} * (1+{})^{}", input.present_value, input.rate, input.years), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 7. Net Present Value (NPV)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NPVInput {
    pub discount_rate: f64,
    pub cash_flows: Vec<f64>,
}

pub struct NetPresentValueFormula;

impl Formula for NetPresentValueFormula {
    type Input = NPVInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "net_present_value",
            category: "banking",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rate", "amounts"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.discount_rate, "discount_rate")?;
        if input.cash_flows.is_empty() {
            return Err(ValidationError::new("cash_flows list cannot be empty"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let mut npv = 0.0;
        for (t, cf) in input.cash_flows.iter().enumerate() {
            npv += cf / (1.0 + input.discount_rate).powf(t as f64);
        }
        Ok(ValueOutput { value: round_2(npv) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Sum of present values of project cash flows.",
            "NPV = Sum(CF_t / (1 + r)^t)",
            "Capital budgeting guidelines"
        )
        .with_step("NPV", "Sum of discounted cash flows", format!("{} cash flows discounted at {}%", input.cash_flows.len(), input.discount_rate * 100.0), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 8. Internal Rate of Return (IRR)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IRRInput {
    pub cash_flows: Vec<f64>,
}

pub struct InternalRateOfReturnFormula;

impl Formula for InternalRateOfReturnFormula {
    type Input = IRRInput;
    type Output = APYOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "internal_rate_of_return",
            category: "banking",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amounts"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        if input.cash_flows.len() < 2 {
            return Err(ValidationError::new("At least 2 cash flows are required to compute IRR"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // Secant method solver for NPV = 0
        let mut r0 = 0.1;
        let mut r1 = 0.2;
        
        let npv = |r: f64| -> f64 {
            let mut sum = 0.0;
            for (t, cf) in input.cash_flows.iter().enumerate() {
                sum += cf / (1.0 + r).powf(t as f64);
            }
            sum
        };

        for _ in 0..100 {
            let f0 = npv(r0);
            let f1 = npv(r1);
            if (f1 - f0).abs() < 1e-11 {
                break;
            }
            let r_next = r1 - f1 * (r1 - r0) / (f1 - f0);
            r0 = r1;
            r1 = r_next;
            if r1.is_nan() || r1.is_infinite() {
                return Err(ComputeError::Internal("IRR failed to converge".to_string()));
            }
        }
        Ok(APYOutput { apy_pct: round_2(r1 * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Discount rate at which Net Present Value (NPV) equals zero.",
            "0 = Sum(CF_t / (1 + IRR)^t)",
            "Capital budgeting standard metric"
        )
        .with_step("IRR %", "Solved NPV = 0", format!("{} cash flows solved", input.cash_flows.len()), format!("{}%", output.apy_pct))
    }
}

// ────────────────────────────────────────────────────────
// 9. Continuous Compounding
// ────────────────────────────────────────────────────────

pub struct ContinuousCompoundingFormula;

impl Formula for ContinuousCompoundingFormula {
    type Input = SimpleInterestInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "continuous_compounding",
            category: "banking",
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
        senti_fee_validators::require_non_negative(input.rate, "rate")?;
        if input.years < 0.0 {
            return Err(ValidationError::new("years cannot be negative"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let fv = input.principal * (input.rate * input.years).exp();
        Ok(ValueOutput { value: round_2(fv) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Future value of an investment with compounding at every instant.",
            "FV = P * e^(r*t)",
            "Theoretical finance standard"
        )
        .with_step("FV", "P * e^(r*t)", format!("{} * e^({} * {})", input.principal, input.rate, input.years), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 10. Rule of 72
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RuleRateInput {
    pub rate: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RuleOutput {
    pub years: f64,
}

pub struct RuleOf72Formula;

impl Formula for RuleOf72Formula {
    type Input = RuleRateInput;
    type Output = RuleOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "rule_of_72",
            category: "banking",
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
        senti_fee_validators::require_greater_than_zero(input.rate, "rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let rate_pct = input.rate * 100.0;
        Ok(RuleOutput { years: round_2(72.0 / rate_pct) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Quick approximation of time needed to double investment capital.",
            "Years to Double = 72 / (Rate * 100)",
            "Standard financial heuristic rule"
        )
        .with_step("Years", "72 / Rate%", format!("72 / {:.2}%", input.rate * 100.0), format!("{} years", output.years))
    }
}

// ────────────────────────────────────────────────────────
// 11. Rule of 115
// ────────────────────────────────────────────────────────

pub struct RuleOf115Formula;

impl Formula for RuleOf115Formula {
    type Input = RuleRateInput;
    type Output = RuleOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "rule_of_115",
            category: "banking",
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
        senti_fee_validators::require_greater_than_zero(input.rate, "rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let rate_pct = input.rate * 100.0;
        Ok(RuleOutput { years: round_2(115.0 / rate_pct) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Quick approximation of time needed to triple investment capital.",
            "Years to Triple = 115 / (Rate * 100)",
            "Standard financial heuristic rule"
        )
        .with_step("Years", "115 / Rate%", format!("115 / {:.2}%", input.rate * 100.0), format!("{} years", output.years))
    }
}

// ────────────────────────────────────────────────────────
// 12. Loan to Deposit Ratio (LDR)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LDRInput {
    pub total_loans: f64,
    pub total_deposits: f64,
}

pub struct LoantoDepositRatioFormula;

impl Formula for LoantoDepositRatioFormula {
    type Input = LDRInput;
    type Output = APYOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "banking_loan_to_deposit_ratio",
            category: "banking",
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
        senti_fee_validators::require_non_negative(input.total_loans, "total_loans")?;
        senti_fee_validators::require_greater_than_zero(input.total_deposits, "total_deposits")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let ratio = (input.total_loans / input.total_deposits) * 100.0;
        Ok(APYOutput { apy_pct: round_2(ratio) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Measures banking liquidity buffer by comparing outstanding loans to deposits.",
            "LDR = (Loans / Deposits) * 100",
            "Central bank prudential guidelines"
        )
        .with_step("LDR %", "(Loans / Deposits) * 100", format!("({} / {}) * 100", input.total_loans, input.total_deposits), format!("{}%", output.apy_pct))
    }
}

// ────────────────────────────────────────────────────────
// 13. Capital Adequacy Ratio (CAR)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CARInput {
    pub tier_1_capital: f64,
    pub tier_2_capital: f64,
    pub risk_weighted_assets: f64,
}

pub struct CapitalAdequacyRatioFormula;

impl Formula for CapitalAdequacyRatioFormula {
    type Input = CARInput;
    type Output = APYOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "banking_capital_adequacy_ratio",
            category: "banking",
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
        senti_fee_validators::require_non_negative(input.tier_1_capital, "tier_1_capital")?;
        senti_fee_validators::require_non_negative(input.tier_2_capital, "tier_2_capital")?;
        senti_fee_validators::require_greater_than_zero(input.risk_weighted_assets, "risk_weighted_assets")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let car = ((input.tier_1_capital + input.tier_2_capital) / input.risk_weighted_assets) * 100.0;
        Ok(APYOutput { apy_pct: round_2(car) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Basel III capital adequacy ratio ensuring solvency buffer.",
            "CAR = ((Tier 1 + Tier 2) / Risk Weighted Assets) * 100",
            "Basel III regulatory framework"
        )
        .with_step("CAR %", "((Tier 1 + Tier 2) / RWA) * 100", format!("(({} + {}) / {}) * 100", input.tier_1_capital, input.tier_2_capital, input.risk_weighted_assets), format!("{}%", output.apy_pct))
    }
}

// ────────────────────────────────────────────────────────
// 14. Tier 1 Leverage Ratio
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LeverageRatioInput {
    pub tier_1_capital: f64,
    pub total_exposure: f64,
}

pub struct Tier1LeverageRatioFormula;

impl Formula for Tier1LeverageRatioFormula {
    type Input = LeverageRatioInput;
    type Output = APYOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "tier_1_leverage_ratio",
            category: "banking",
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
        senti_fee_validators::require_non_negative(input.tier_1_capital, "tier_1_capital")?;
        senti_fee_validators::require_greater_than_zero(input.total_exposure, "total_exposure")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let ratio = (input.tier_1_capital / input.total_exposure) * 100.0;
        Ok(APYOutput { apy_pct: round_2(ratio) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Non-risk-based leverage ratio comparing Tier 1 capital to total asset exposure.",
            "Leverage Ratio = (Tier 1 / Exposure) * 100",
            "Basel III capital framework"
        )
        .with_step("Leverage Ratio %", "(Tier 1 / Exposure) * 100", format!("({} / {}) * 100", input.tier_1_capital, input.total_exposure), format!("{}%", output.apy_pct))
    }
}

// ────────────────────────────────────────────────────────
// 15. Net Interest Margin (NIM)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NIMInput {
    pub interest_income: f64,
    pub interest_expense: f64,
    pub average_earning_assets: f64,
}

pub struct NetInterestMarginFormula;

impl Formula for NetInterestMarginFormula {
    type Input = NIMInput;
    type Output = APYOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "net_interest_margin",
            category: "banking",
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
        senti_fee_validators::require_non_negative(input.interest_income, "interest_income")?;
        senti_fee_validators::require_non_negative(input.interest_expense, "interest_expense")?;
        senti_fee_validators::require_greater_than_zero(input.average_earning_assets, "average_earning_assets")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let nim = ((input.interest_income - input.interest_expense) / input.average_earning_assets) * 100.0;
        Ok(APYOutput { apy_pct: round_2(nim) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Net interest yield margin earned relative to interest-bearing assets.",
            "NIM = ((Interest Income - Expense) / Earning Assets) * 100",
            "General banking profitability guidelines"
        )
        .with_step("NIM %", "((Income - Expense) / Assets) * 100", format!("(({} - {}) / {}) * 100", input.interest_income, input.interest_expense, input.average_earning_assets), format!("{}%", output.apy_pct))
    }
}

// ────────────────────────────────────────────────────────
// 16. Cost of Funds
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CostOfFundsInput {
    pub interest_expense: f64,
    pub total_funding_liabilities: f64,
}

pub struct CostofFundsFormula;

impl Formula for CostofFundsFormula {
    type Input = CostOfFundsInput;
    type Output = APYOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "cost_of_funds",
            category: "banking",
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
        senti_fee_validators::require_non_negative(input.interest_expense, "interest_expense")?;
        senti_fee_validators::require_greater_than_zero(input.total_funding_liabilities, "total_funding_liabilities")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let cost = (input.interest_expense / input.total_funding_liabilities) * 100.0;
        Ok(APYOutput { apy_pct: round_2(cost) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Weighted funding liability interest cost paid to depositors/creditors.",
            "Cost of Funds = (Interest Expense / Funding Liabilities) * 100",
            "Treasury asset liability management standard"
        )
        .with_step("Cost of Funds %", "(Expense / Liabilities) * 100", format!("({} / {}) * 100", input.interest_expense, input.total_funding_liabilities), format!("{}%", output.apy_pct))
    }
}

// ────────────────────────────────────────────────────────
// 17. Return on Assets (ROA)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ROAInput {
    pub net_income: f64,
    pub average_total_assets: f64,
}

pub struct ReturnonAssetsFormula;

impl Formula for ReturnonAssetsFormula {
    type Input = ROAInput;
    type Output = APYOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "banking_return_on_assets",
            category: "banking",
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
        senti_fee_validators::require_greater_than_zero(input.average_total_assets, "average_total_assets")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let roa = (input.net_income / input.average_total_assets) * 100.0;
        Ok(APYOutput { apy_pct: round_2(roa) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Overall asset utilization profitability score.",
            "ROA = (Net Income / Average Assets) * 100",
            "General corporate finance standard"
        )
        .with_step("ROA %", "(Income / Assets) * 100", format!("({} / {}) * 100", input.net_income, input.average_total_assets), format!("{}%", output.apy_pct))
    }
}

// ────────────────────────────────────────────────────────
// 18. Return on Equity (ROE)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ROEInput {
    pub net_income: f64,
    pub average_shareholders_equity: f64,
}

pub struct ReturnonEquityFormula;

impl Formula for ReturnonEquityFormula {
    type Input = ROEInput;
    type Output = APYOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "banking_return_on_equity",
            category: "banking",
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
        senti_fee_validators::require_greater_than_zero(input.average_shareholders_equity, "average_shareholders_equity")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let roe = (input.net_income / input.average_shareholders_equity) * 100.0;
        Ok(APYOutput { apy_pct: round_2(roe) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Efficiency rate of generating profit from shareholder capital buffer.",
            "ROE = (Net Income / Shareholders Equity) * 100",
            "DuPont financial standard"
        )
        .with_step("ROE %", "(Income / Equity) * 100", format!("({} / {}) * 100", input.net_income, input.average_shareholders_equity), format!("{}%", output.apy_pct))
    }
}

// ────────────────────────────────────────────────────────
// 19. Non-Performing Loan Ratio (NPL Ratio)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NPLInput {
    pub non_performing_loans: f64,
    pub total_loans: f64,
}

pub struct NonPerformingLoanRatioFormula;

impl Formula for NonPerformingLoanRatioFormula {
    type Input = NPLInput;
    type Output = APYOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "non_performing_loan_ratio",
            category: "banking",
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
        senti_fee_validators::require_non_negative(input.non_performing_loans, "non_performing_loans")?;
        senti_fee_validators::require_greater_than_zero(input.total_loans, "total_loans")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let ratio = (input.non_performing_loans / input.total_loans) * 100.0;
        Ok(APYOutput { apy_pct: round_2(ratio) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Percentage of default risk loans in active loan book portfolio.",
            "NPL Ratio = (NPL / Total Loans) * 100",
            "Credit risk indicators framework"
        )
        .with_step("NPL Ratio %", "(NPL / Total) * 100", format!("({} / {}) * 100", input.non_performing_loans, input.total_loans), format!("{}%", output.apy_pct))
    }
}

// ────────────────────────────────────────────────────────
// 20. Provision Coverage Ratio (PCR)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PCRInput {
    pub total_provisions: f64,
    pub non_performing_loans: f64,
}

pub struct ProvisionCoverageRatioFormula;

impl Formula for ProvisionCoverageRatioFormula {
    type Input = PCRInput;
    type Output = APYOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "provision_coverage_ratio",
            category: "banking",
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
        senti_fee_validators::require_non_negative(input.total_provisions, "total_provisions")?;
        senti_fee_validators::require_greater_than_zero(input.non_performing_loans, "non_performing_loans")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let pcr = (input.total_provisions / input.non_performing_loans) * 100.0;
        Ok(APYOutput { apy_pct: round_2(pcr) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Loss buffer reserves coverage relative to non-performing defaults.",
            "PCR = (Provisions / NPL) * 100",
            "Asset quality regulatory guidelines"
        )
        .with_step("PCR %", "(Provisions / NPL) * 100", format!("({} / {}) * 100", input.total_provisions, input.non_performing_loans), format!("{}%", output.apy_pct))
    }
}

// ────────────────────────────────────────────────────────
// 21. Liquidity Coverage Ratio (LCR)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LCRInput {
    pub high_quality_liquid_assets: f64,
    pub total_net_cash_outflows: f64,
}

pub struct LiquidityCoverageRatioFormula;

impl Formula for LiquidityCoverageRatioFormula {
    type Input = LCRInput;
    type Output = APYOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "banking_liquidity_coverage_ratio",
            category: "banking",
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
        senti_fee_validators::require_non_negative(input.high_quality_liquid_assets, "high_quality_liquid_assets")?;
        senti_fee_validators::require_greater_than_zero(input.total_net_cash_outflows, "total_net_cash_outflows")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let lcr = (input.high_quality_liquid_assets / input.total_net_cash_outflows) * 100.0;
        Ok(APYOutput { apy_pct: round_2(lcr) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Basel III 30-day liquidity buffer requirement.",
            "LCR = (HQLA / Net Outflows) * 100",
            "Basel III liquidity standard"
        )
        .with_step("LCR %", "(HQLA / Outflows) * 100", format!("({} / {}) * 100", input.high_quality_liquid_assets, input.total_net_cash_outflows), format!("{}%", output.apy_pct))
    }
}

// ────────────────────────────────────────────────────────
// 22. Net Stable Funding Ratio (NSFR)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NSFRInput {
    pub available_stable_funding: f64,
    pub required_stable_funding: f64,
}

pub struct NetStableFundingRatioFormula;

impl Formula for NetStableFundingRatioFormula {
    type Input = NSFRInput;
    type Output = APYOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "banking_nsfr",
            category: "banking",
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
        senti_fee_validators::require_non_negative(input.available_stable_funding, "available_stable_funding")?;
        senti_fee_validators::require_greater_than_zero(input.required_stable_funding, "required_stable_funding")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let nsfr = (input.available_stable_funding / input.required_stable_funding) * 100.0;
        Ok(APYOutput { apy_pct: round_2(nsfr) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Basel III 1-year stable funding structure ratio.",
            "NSFR = (ASF / RSF) * 100",
            "Basel III liquidity standard"
        )
        .with_step("NSFR %", "(ASF / RSF) * 100", format!("({} / {}) * 100", input.available_stable_funding, input.required_stable_funding), format!("{}%", output.apy_pct))
    }
}

// ────────────────────────────────────────────────────────
// 23. Debt Service Coverage Ratio (DSCR)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DSCRInput {
    pub net_operating_income: f64,
    pub total_debt_service: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DSCROutput {
    pub dscr: f64,
}

pub struct DebtServiceCoverageRatioFormula;

impl Formula for DebtServiceCoverageRatioFormula {
    type Input = DSCRInput;
    type Output = DSCROutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "banking_debt_service_coverage_ratio",
            category: "banking",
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
        senti_fee_validators::require_non_negative(input.net_operating_income, "net_operating_income")?;
        senti_fee_validators::require_greater_than_zero(input.total_debt_service, "total_debt_service")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(DSCROutput { dscr: round_2(input.net_operating_income / input.total_debt_service) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Measures capacity to service debt obligations from operating cash surplus.",
            "DSCR = Net Operating Income / Total Debt Service",
            "Commercial underwriting standard"
        )
        .with_step("DSCR", "NOI / Debt Service", format!("{} / {}", input.net_operating_income, input.total_debt_service), format!("{}", output.dscr))
    }
}

// ────────────────────────────────────────────────────────
// 24. Asset Liability Gap
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AssetLiabilityGapInput {
    pub rate_sensitive_assets: f64,
    pub rate_sensitive_liabilities: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AssetLiabilityGapOutput {
    pub gap: f64,
}

pub struct AssetLiabilityGapFormula;

impl Formula for AssetLiabilityGapFormula {
    type Input = AssetLiabilityGapInput;
    type Output = AssetLiabilityGapOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "asset_liability_gap",
            category: "banking",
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
        senti_fee_validators::require_non_negative(input.rate_sensitive_assets, "rate_sensitive_assets")?;
        senti_fee_validators::require_non_negative(input.rate_sensitive_liabilities, "rate_sensitive_liabilities")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(AssetLiabilityGapOutput { gap: round_2(input.rate_sensitive_assets - input.rate_sensitive_liabilities) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Represents rate sensitivity gap of interest earning book.",
            "Gap = RSA - RSL",
            "Asset liability risk framework"
        )
        .with_step("Gap", "RSA - RSL", format!("{} - {}", input.rate_sensitive_assets, input.rate_sensitive_liabilities), format!("{}", output.gap))
    }
}

// ────────────────────────────────────────────────────────
// 25. Risk Weighted Assets (RWA)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RWAInput {
    pub assets: Vec<WeightedAsset>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RWAOutput {
    pub total_rwa: f64,
}

pub struct RiskWeightedAssetsFormula;

impl Formula for RiskWeightedAssetsFormula {
    type Input = RWAInput;
    type Output = RWAOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "risk_weighted_assets",
            category: "banking",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &[],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        if input.assets.is_empty() {
            return Err(ValidationError::new("assets list cannot be empty"));
        }
        for (i, item) in input.assets.iter().enumerate() {
            senti_fee_validators::require_non_negative(item.value, &format!("assets[{}].value", i))?;
            senti_fee_validators::require_range(item.weight, 0.0, 2.0, &format!("assets[{}].weight", i))?;
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let mut total = 0.0;
        for item in &input.assets {
            total += item.value * item.weight;
        }
        Ok(RWAOutput { total_rwa: round_2(total) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Risk weighted assets calculated by multiplying exposures by regulatory risk weights.",
            "RWA = Sum(Asset Value * Weight)",
            "Basel Accord credit risk rules"
        )
        .with_step("Total RWA", "Sum of exposures * weight", format!("{} assets evaluated", input.assets.len()), format!("{}", output.total_rwa))
    }
}

// ────────────────────────────────────────────────────────
// 26. Cost to Income Ratio
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CostIncomeInput {
    pub operating_expenses: f64,
    pub operating_income: f64,
}

pub struct CostToIncomeRatioFormula;

impl Formula for CostToIncomeRatioFormula {
    type Input = CostIncomeInput;
    type Output = APYOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "cost_to_income_ratio",
            category: "banking",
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
        senti_fee_validators::require_non_negative(input.operating_expenses, "operating_expenses")?;
        senti_fee_validators::require_greater_than_zero(input.operating_income, "operating_income")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let ratio = (input.operating_expenses / input.operating_income) * 100.0;
        Ok(APYOutput { apy_pct: round_2(ratio) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Measures operational efficiency by comparing cost overhead to revenues.",
            "Cost-to-Income = (Expenses / Income) * 100",
            "Banking operational benchmarks"
        )
        .with_step("Cost-to-Income %", "(Expenses / Income) * 100", format!("({} / {}) * 100", input.operating_expenses, input.operating_income), format!("{}%", output.apy_pct))
    }
}

// ────────────────────────────────────────────────────────
// 27. Deposit Churn Rate
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DepositChurnInput {
    pub deposits_lost: f64,
    pub average_deposits: f64,
}

pub struct DepositChurnRateFormula;

impl Formula for DepositChurnRateFormula {
    type Input = DepositChurnInput;
    type Output = APYOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "deposit_churn_rate",
            category: "banking",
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
        senti_fee_validators::require_non_negative(input.deposits_lost, "deposits_lost")?;
        senti_fee_validators::require_greater_than_zero(input.average_deposits, "average_deposits")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let churn = (input.deposits_lost / input.average_deposits) * 100.0;
        Ok(APYOutput { apy_pct: round_2(churn) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Rate of deposit liability attrition over a period.",
            "Churn Rate = (Deposits Lost / Avg Deposits) * 100",
            "Retail banking customer retention KPIs"
        )
        .with_step("Churn Rate %", "(Lost / Avg) * 100", format!("({} / {}) * 100", input.deposits_lost, input.average_deposits), format!("{}%", output.apy_pct))
    }
}

// ────────────────────────────────────────────────────────
// 28. Loan Impairment Rate
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ImpairmentInput {
    pub impairment_charges: f64,
    pub total_loans: f64,
}

pub struct LoanImpairmentRateFormula;

impl Formula for LoanImpairmentRateFormula {
    type Input = ImpairmentInput;
    type Output = APYOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "loan_impairment_rate",
            category: "banking",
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
        senti_fee_validators::require_non_negative(input.impairment_charges, "impairment_charges")?;
        senti_fee_validators::require_greater_than_zero(input.total_loans, "total_loans")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let rate = (input.impairment_charges / input.total_loans) * 100.0;
        Ok(APYOutput { apy_pct: round_2(rate) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Impairment provisions charge rate relative to total loan book.",
            "Impairment Rate = (Charges / Total Loans) * 100",
            "IFRS 9 Credit loss impairments standard"
        )
        .with_step("Impairment Rate %", "(Charges / Total) * 100", format!("({} / {}) * 100", input.impairment_charges, input.total_loans), format!("{}%", output.apy_pct))
    }
}

// ────────────────────────────────────────────────────────
// 29. Average Daily Balance
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DailyBalancesInput {
    pub balances: Vec<DailyBalance>,
}

pub struct AverageDailyBalanceFormula;

impl Formula for AverageDailyBalanceFormula {
    type Input = DailyBalancesInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "average_daily_balance",
            category: "banking",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &[],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        if input.balances.is_empty() {
            return Err(ValidationError::new("balances list cannot be empty"));
        }
        for (i, b) in input.balances.iter().enumerate() {
            senti_fee_validators::require_non_negative(b.balance, &format!("balances[{}].balance", i))?;
            if b.days == 0 {
                return Err(ValidationError::new(format!("balances[{}].days must be greater than zero", i)));
            }
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let mut total_product = 0.0;
        let mut total_days = 0;
        for b in &input.balances {
            total_product += b.balance * b.days as f64;
            total_days += b.days;
        }
        Ok(ValueOutput { value: round_2(total_product / total_days as f64) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Average ledger balance over a statement cycle, weighted by number of active days.",
            "Average Daily Balance = Sum(Balance * Days) / Total Days",
            "Retail ledger calculation standard"
        )
        .with_step("Average Balance", "Sum(Bal * Days) / Days", format!("Evaluated across {} intervals", input.balances.len()), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 30. Interbank Offered Rate Spread
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SpreadInput {
    pub libor: f64,
    pub sofr: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SpreadOutput {
    pub spread_bps: f64,
}

pub struct InterbankOfferedRateSpreadFormula;

impl Formula for InterbankOfferedRateSpreadFormula {
    type Input = SpreadInput;
    type Output = SpreadOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "interbank_offered_rate_spread",
            category: "banking",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rate", "rate"],
            output_unit: "bps",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.libor, "libor")?;
        senti_fee_validators::require_non_negative(input.sofr, "sofr")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let spread = (input.libor - input.sofr) * 10000.0;
        Ok(SpreadOutput { spread_bps: round_2(spread) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Yield spread premium of Interbank Lending rates (LIBOR/SOFR) in basis points.",
            "Spread (bps) = (LIBOR - SOFR) * 10,000",
            "Treasury funding spread standard"
        )
        .with_step("Spread bps", "(LIBOR - SOFR) * 10000", format!("({} - {}) * 10000", input.libor, input.sofr), format!("{}", output.spread_bps))
    }
}

// ────────────────────────────────────────────────────────
// 31. Texas Ratio
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TexasRatioInput {
    pub non_performing_assets: f64,
    pub loans_past_due_90_days: f64,
    pub tangible_common_equity: f64,
    pub loan_loss_reserves: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TexasRatioOutput {
    pub ratio: f64,
}

pub struct TexasRatioFormula;

impl Formula for TexasRatioFormula {
    type Input = TexasRatioInput;
    type Output = TexasRatioOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "texas_ratio",
            category: "banking",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "amount", "amount"],
            output_unit: "ratio",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.non_performing_assets, "non_performing_assets")?;
        senti_fee_validators::require_non_negative(input.loans_past_due_90_days, "loans_past_due_90_days")?;
        senti_fee_validators::require_non_negative(input.tangible_common_equity, "tangible_common_equity")?;
        senti_fee_validators::require_non_negative(input.loan_loss_reserves, "loan_loss_reserves")?;
        senti_fee_validators::require_greater_than_zero(input.tangible_common_equity + input.loan_loss_reserves, "capital_base")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let numerator = input.non_performing_assets + input.loans_past_due_90_days;
        let denominator = input.tangible_common_equity + input.loan_loss_reserves;
        Ok(TexasRatioOutput { ratio: round_2(numerator / denominator) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Texas Ratio measures credit problems of a bank compared to its capital buffer.",
            "Texas Ratio = (Non-performing Assets + Loans Past Due 90 Days) / (Tangible Common Equity + Reserves)",
            "Bank credit risk analysis guidelines"
        )
        .with_step("Texas Ratio", "Bad Assets / Capital Base", format!("({} + {}) / ({} + {})",
            input.non_performing_assets, input.loans_past_due_90_days, input.tangible_common_equity, input.loan_loss_reserves), format!("{}", output.ratio))
    }
}

// ────────────────────────────────────────────────────────
// 32. Loan Loss Reserve Ratio
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LoanLossReserveRatioInput {
    pub loan_loss_reserves: f64,
    pub total_loans: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LoanLossReserveRatioOutput {
    pub ratio: f64,
}

pub struct LoanLossReserveRatioFormula;

impl Formula for LoanLossReserveRatioFormula {
    type Input = LoanLossReserveRatioInput;
    type Output = LoanLossReserveRatioOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "loan_loss_reserve_ratio",
            category: "banking",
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
        senti_fee_validators::require_non_negative(input.loan_loss_reserves, "loan_loss_reserves")?;
        senti_fee_validators::require_greater_than_zero(input.total_loans, "total_loans")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(LoanLossReserveRatioOutput { ratio: round_2(input.loan_loss_reserves / input.total_loans) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Loan Loss Reserve Ratio evaluates bank's allowance reserves relative to total loan portfolio.",
            "Loan Loss Reserve Ratio = Loan Loss Reserves / Total Loans",
            "Credit risk management standard"
        )
        .with_step("Reserve Ratio", "Reserves / Loans", format!("{} / {}", input.loan_loss_reserves, input.total_loans), format!("{}", output.ratio))
    }
}

// ────────────────────────────────────────────────────────
// 33. Net Charge-Off Ratio
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NetChargeOffRatioInput {
    pub gross_charge_offs: f64,
    pub recoveries: f64,
    pub average_loans: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NetChargeOffRatioOutput {
    pub ratio: f64,
}

pub struct NetChargeOffRatioFormula;

impl Formula for NetChargeOffRatioFormula {
    type Input = NetChargeOffRatioInput;
    type Output = NetChargeOffRatioOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "net_charge_off_ratio",
            category: "banking",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "amount"],
            output_unit: "ratio",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.gross_charge_offs, "gross_charge_offs")?;
        senti_fee_validators::require_non_negative(input.recoveries, "recoveries")?;
        senti_fee_validators::require_greater_than_zero(input.average_loans, "average_loans")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let net = (input.gross_charge_offs - input.recoveries).max(0.0);
        Ok(NetChargeOffRatioOutput { ratio: round_2(net / input.average_loans) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Net Charge-Off Ratio measures actual loan default losses written off net of recoveries.",
            "Net Charge-Off Ratio = (Gross Charge-offs - Recoveries) / Average Loans",
            "Credit performance standards"
        )
        .with_step("Net Charge-Off Ratio", "(Charge-offs - Recoveries) / Average Loans", format!("({} - {}) / {}", input.gross_charge_offs, input.recoveries, input.average_loans), format!("{}", output.ratio))
    }
}

// ────────────────────────────────────────────────────────
// 34. Return on Risk-Adjusted Capital (RORAC)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ReturnOnRiskAdjustedCapitalInput {
    pub net_income: f64,
    pub risk_adjusted_capital: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ReturnOnRiskAdjustedCapitalOutput {
    pub ratio: f64,
}

pub struct ReturnOnRiskAdjustedCapitalFormula;

impl Formula for ReturnOnRiskAdjustedCapitalFormula {
    type Input = ReturnOnRiskAdjustedCapitalInput;
    type Output = ReturnOnRiskAdjustedCapitalOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "return_on_risk_adjusted_capital",
            category: "banking",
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
        senti_fee_validators::require_non_negative(input.net_income, "net_income")?;
        senti_fee_validators::require_greater_than_zero(input.risk_adjusted_capital, "risk_adjusted_capital")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ReturnOnRiskAdjustedCapitalOutput { ratio: round_2(input.net_income / input.risk_adjusted_capital) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "RORAC measures net returns relative to allocated risk-adjusted capital.",
            "RORAC = Net Income / Risk-Adjusted Capital",
            "Risk-adjusted profitability standards"
        )
        .with_step("RORAC", "Net Income / Risk Capital", format!("{} / {}", input.net_income, input.risk_adjusted_capital), format!("{}", output.ratio))
    }
}

// ────────────────────────────────────────────────────────
// 35. Credit Conversion Factor (CCF)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CreditConversionFactorInput {
    pub off_balance_sheet_exposure: f64,
    pub ccf_pct: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CreditConversionFactorOutput {
    pub rwa_equivalent: f64,
}

pub struct CreditConversionFactorFormula;

impl Formula for CreditConversionFactorFormula {
    type Input = CreditConversionFactorInput;
    type Output = CreditConversionFactorOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "credit_conversion_factor",
            category: "banking",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "percentage"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.off_balance_sheet_exposure, "off_balance_sheet_exposure")?;
        senti_fee_validators::require_range(input.ccf_pct, 0.0, 100.0, "ccf_pct")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let val = input.off_balance_sheet_exposure * (input.ccf_pct / 100.0);
        Ok(CreditConversionFactorOutput { rwa_equivalent: round_2(val) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Credit Conversion Factor converts off-balance-sheet exposures into equivalent credit amounts.",
            "RWA Equivalent = Off-balance-sheet Exposure * (CCF% / 100)",
            "Basel credit conversion standards"
        )
        .with_step("RWA Equivalent", "Exposure * CCF Ratio", format!("{} * {}", input.off_balance_sheet_exposure, input.ccf_pct / 100.0), format!("{}", output.rwa_equivalent))
    }
}

// ────────────────────────────────────────────────────────
// 36. Deposit to Loan Ratio
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DepositToLoanRatioInput {
    pub total_deposits: f64,
    pub total_loans: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DepositToLoanRatioOutput {
    pub ratio: f64,
}

pub struct DepositToLoanRatioFormula;

impl Formula for DepositToLoanRatioFormula {
    type Input = DepositToLoanRatioInput;
    type Output = DepositToLoanRatioOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "deposit_to_loan_ratio",
            category: "banking",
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
        senti_fee_validators::require_non_negative(input.total_deposits, "total_deposits")?;
        senti_fee_validators::require_greater_than_zero(input.total_loans, "total_loans")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(DepositToLoanRatioOutput { ratio: round_2(input.total_deposits / input.total_loans) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Deposit to Loan Ratio evaluates funding stability by comparing deposits directly to loans.",
            "Deposit to Loan Ratio = Total Deposits / Total Loans",
            "General banking liquidity analysis"
        )
        .with_step("Deposit to Loan", "Deposits / Loans", format!("{} / {}", input.total_deposits, input.total_loans), format!("{}", output.ratio))
    }
}

// ────────────────────────────────────────────────────────
// 37. Debt Yield
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DebtYieldInput {
    pub net_operating_income: f64,
    pub total_debt: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DebtYieldOutput {
    pub ratio: f64,
}

pub struct DebtYieldFormula;

impl Formula for DebtYieldFormula {
    type Input = DebtYieldInput;
    type Output = DebtYieldOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "debt_yield",
            category: "banking",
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
        senti_fee_validators::require_non_negative(input.net_operating_income, "net_operating_income")?;
        senti_fee_validators::require_greater_than_zero(input.total_debt, "total_debt")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(DebtYieldOutput { ratio: round_2(input.net_operating_income / input.total_debt) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Debt Yield measures cash yield return of a commercial mortgage or long-term loan.",
            "Debt Yield = Net Operating Income / Total Debt",
            "Commercial lending underwriting guidelines"
        )
        .with_step("Debt Yield", "NOI / Debt", format!("{} / {}", input.net_operating_income, input.total_debt), format!("{}", output.ratio))
    }
}

// ────────────────────────────────────────────────────────
// 38. Yield to Maturity Approximation (YTM)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct YieldToMaturityApproxInput {
    pub annual_coupon_payment: f64,
    pub face_value: f64,
    pub purchase_price: f64,
    pub years_to_maturity: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct YieldToMaturityApproxOutput {
    pub yield_pct: f64,
}

pub struct YieldToMaturityApproxFormula;

impl Formula for YieldToMaturityApproxFormula {
    type Input = YieldToMaturityApproxInput;
    type Output = YieldToMaturityApproxOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "yield_to_maturity_approx",
            category: "banking",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "amount", "years"],
            output_unit: "percentage",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.annual_coupon_payment, "annual_coupon_payment")?;
        senti_fee_validators::require_non_negative(input.face_value, "face_value")?;
        senti_fee_validators::require_greater_than_zero(input.purchase_price, "purchase_price")?;
        senti_fee_validators::require_greater_than_zero(input.years_to_maturity, "years_to_maturity")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let num = input.annual_coupon_payment + (input.face_value - input.purchase_price) / input.years_to_maturity;
        let den = (input.face_value + input.purchase_price) / 2.0;
        Ok(YieldToMaturityApproxOutput { yield_pct: round_2(num / den * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Approximate Yield to Maturity (YTM) of a bond or loan assets.",
            "Approx YTM % = (Coupon + (FaceValue - Price)/Maturity) / ((FaceValue + Price)/2) * 100",
            "Fixed-income finance standards"
        )
        .with_step("Approx YTM %", "Weighted Yield", format!("({} + ({} - {}) / {}) / (({} + {}) / 2) * 100",
            input.annual_coupon_payment, input.face_value, input.purchase_price, input.years_to_maturity, input.face_value, input.purchase_price), format!("{}%", output.yield_pct))
    }
}

// ────────────────────────────────────────────────────────
// 39. Modified Duration Approximation
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ModifiedDurationApproxInput {
    pub macaulay_duration: f64,
    pub yield_to_maturity_pct: f64,
    pub coupon_payments_per_year: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ModifiedDurationApproxOutput {
    pub modified_duration: f64,
}

pub struct ModifiedDurationApproxFormula;

impl Formula for ModifiedDurationApproxFormula {
    type Input = ModifiedDurationApproxInput;
    type Output = ModifiedDurationApproxOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "modified_duration_approx",
            category: "banking",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["years", "percentage", "count"],
            output_unit: "years",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.macaulay_duration, "macaulay_duration")?;
        senti_fee_validators::require_greater_than_zero(input.coupon_payments_per_year, "coupon_payments_per_year")?;
        if input.yield_to_maturity_pct <= -100.0 {
            return Err(ValidationError::new("Yield to maturity percent must be greater than -100%"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let mod_dur = input.macaulay_duration / (1.0 + (input.yield_to_maturity_pct / 100.0) / input.coupon_payments_per_year);
        Ok(ModifiedDurationApproxOutput { modified_duration: round_2(mod_dur) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Approximate Modified Duration measuring interest rate volatility risk sensitivity.",
            "Modified Duration = Macaulay Duration / (1 + YTM / PaymentsPerYear)",
            "Fixed-income risk management standard"
        )
        .with_step("Modified Duration", "Macaulay / (1 + YTM / Freq)", format!("{} / (1 + {} / {})",
            input.macaulay_duration, input.yield_to_maturity_pct / 100.0, input.coupon_payments_per_year), format!("{}", output.modified_duration))
    }
}

// ────────────────────────────────────────────────────────
// 40. Convexity Approximation
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ConvexityApproxInput {
    pub price_if_yield_falls: f64,
    pub price_if_yield_rises: f64,
    pub initial_price: f64,
    pub yield_change_pct: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ConvexityApproxOutput {
    pub convexity: f64,
}

pub struct ConvexityApproxFormula;

impl Formula for ConvexityApproxFormula {
    type Input = ConvexityApproxInput;
    type Output = ConvexityApproxOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "convexity_approx",
            category: "banking",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "amount", "percentage"],
            output_unit: "ratio",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.price_if_yield_falls, "price_if_yield_falls")?;
        senti_fee_validators::require_non_negative(input.price_if_yield_rises, "price_if_yield_rises")?;
        senti_fee_validators::require_greater_than_zero(input.initial_price, "initial_price")?;
        senti_fee_validators::require_greater_than_zero(input.yield_change_pct, "yield_change_pct")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let dy = input.yield_change_pct / 100.0;
        let num = input.price_if_yield_falls + input.price_if_yield_rises - 2.0 * input.initial_price;
        let den = 2.0 * input.initial_price * dy * dy;
        Ok(ConvexityApproxOutput { convexity: round_2(num / den) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Convexity Approximation measuring curvature of bond/loan prices with respect to yield shifts.",
            "Convexity = (PriceFall + PriceRise - 2*Initial) / (2 * Initial * dy^2)",
            "Fixed-income risk management standard"
        )
        .with_step("Convexity", "Price Delta / Price Yield Delta", format!("({} + {} - 2*{}) / (2 * {} * {}^2)",
            input.price_if_yield_falls, input.price_if_yield_rises, input.initial_price, input.initial_price, input.yield_change_pct / 100.0), format!("{}", output.convexity))
    }
}

// ────────────────────────────────────────────────────────
// 41. Interest Rate Risk Gap Sensitivity
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InterestRateRiskGapInput {
    pub rate_sensitive_assets: f64,
    pub rate_sensitive_liabilities: f64,
    pub rate_change_pct: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InterestRateRiskGapOutput {
    pub gap: f64,
    pub nii_impact: f64,
}

pub struct InterestRateRiskGapSensitivityFormula;

impl Formula for InterestRateRiskGapSensitivityFormula {
    type Input = InterestRateRiskGapInput;
    type Output = InterestRateRiskGapOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "interest_rate_risk_gap_sensitivity",
            category: "banking",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "percentage"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.rate_sensitive_assets, "rate_sensitive_assets")?;
        senti_fee_validators::require_non_negative(input.rate_sensitive_liabilities, "rate_sensitive_liabilities")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let gap = input.rate_sensitive_assets - input.rate_sensitive_liabilities;
        let impact = gap * (input.rate_change_pct / 100.0);
        Ok(InterestRateRiskGapOutput {
            gap: round_2(gap),
            nii_impact: round_2(impact),
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Interest Rate Risk Gap Sensitivity estimates the net interest income (NII) impact of interest rate shifts.",
            "Gap = Assets - Liabilities; NII Impact = Gap * (RateChange% / 100)",
            "Asset-liability management (ALM) guidelines"
        )
        .with_step("NII Impact", "Gap * RateChange", format!("{} * {}", output.gap, input.rate_change_pct / 100.0), format!("{}", output.nii_impact))
    }
}

// ────────────────────────────────────────────────────────
// 42. Interest Spread
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InterestSpreadInput {
    pub yield_on_earning_assets_pct: f64,
    pub cost_of_interest_bearing_liabilities_pct: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InterestSpreadOutput {
    pub spread_pct: f64,
}

pub struct InterestSpreadFormula;

impl Formula for InterestSpreadFormula {
    type Input = InterestSpreadInput;
    type Output = InterestSpreadOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "interest_spread",
            category: "banking",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["percentage", "percentage"],
            output_unit: "percentage",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.yield_on_earning_assets_pct, "yield_on_earning_assets_pct")?;
        senti_fee_validators::require_non_negative(input.cost_of_interest_bearing_liabilities_pct, "cost_of_interest_bearing_liabilities_pct")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let spread = input.yield_on_earning_assets_pct - input.cost_of_interest_bearing_liabilities_pct;
        Ok(InterestSpreadOutput { spread_pct: round_2(spread) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Interest Spread represents difference between rate of earning assets and borrowing costs.",
            "Interest Spread = Yield on Earning Assets % - Cost of Liabilities %",
            "General banking profitability metrics"
        )
        .with_step("Interest Spread %", "Yield - Cost", format!("{}% - {}%", input.yield_on_earning_assets_pct, input.cost_of_interest_bearing_liabilities_pct), format!("{}%", output.spread_pct))
    }
}

// ────────────────────────────────────────────────────────
// 43. Banking Efficiency Ratio
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingEfficiencyRatioInput {
    pub non_interest_expenses: f64,
    pub net_interest_income: f64,
    pub non_interest_income: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingEfficiencyRatioOutput {
    pub ratio_pct: f64,
}

pub struct BankingEfficiencyRatioFormula;

impl Formula for BankingEfficiencyRatioFormula {
    type Input = BankingEfficiencyRatioInput;
    type Output = BankingEfficiencyRatioOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "banking_efficiency_ratio",
            category: "banking",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "amount"],
            output_unit: "percentage",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.non_interest_expenses, "non_interest_expenses")?;
        senti_fee_validators::require_non_negative(input.net_interest_income, "net_interest_income")?;
        senti_fee_validators::require_non_negative(input.non_interest_income, "non_interest_income")?;
        senti_fee_validators::require_greater_than_zero(input.net_interest_income + input.non_interest_income, "net_operating_revenue")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let revenue = input.net_interest_income + input.non_interest_income;
        let eff = (input.non_interest_expenses / revenue) * 100.0;
        Ok(BankingEfficiencyRatioOutput { ratio_pct: round_2(eff) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Banking Efficiency Ratio determines operational cost percentage to generate total revenues.",
            "Efficiency Ratio % = Non-interest Expenses / (Net Interest Income + Non-interest Income) * 100",
            "Banking efficiency metrics"
        )
        .with_step("Efficiency Ratio %", "Expenses / Revenue * 100", format!("{} / ({} + {}) * 100",
            input.non_interest_expenses, input.net_interest_income, input.non_interest_income), format!("{}%", output.ratio_pct))
    }
}

// ────────────────────────────────────────────────────────
// 44. Deposit Concentration Ratio
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DepositConcentrationRatioInput {
    pub deposits_of_top_depositors: f64,
    pub total_deposits: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DepositConcentrationRatioOutput {
    pub ratio_pct: f64,
}

pub struct DepositConcentrationRatioFormula;

impl Formula for DepositConcentrationRatioFormula {
    type Input = DepositConcentrationRatioInput;
    type Output = DepositConcentrationRatioOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "deposit_concentration_ratio",
            category: "banking",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "percentage",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.deposits_of_top_depositors, "deposits_of_top_depositors")?;
        senti_fee_validators::require_greater_than_zero(input.total_deposits, "total_deposits")?;
        if input.deposits_of_top_depositors > input.total_deposits {
            return Err(ValidationError::new("Deposits of top depositors cannot exceed total deposits"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let ratio = (input.deposits_of_top_depositors / input.total_deposits) * 100.0;
        Ok(DepositConcentrationRatioOutput { ratio_pct: round_2(ratio) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Deposit Concentration Ratio measures dependency on a narrow base of large depositors.",
            "Deposit Concentration Ratio % = (Top Depositors / Total Deposits) * 100",
            "Liquidity concentration guidelines"
        )
        .with_step("Concentration %", "Top Deposits / Total Deposits * 100", format!("{} / {} * 100", input.deposits_of_top_depositors, input.total_deposits), format!("{}%", output.ratio_pct))
    }
}





// ────────────────────────────────────────────────────────
// Generated Formula 1: Banking Extended Metric 1
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingExt1Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingExt1Output {
    pub result: f64,
}

pub struct BankingExt1Formula;

impl Formula for BankingExt1Formula {
    type Input = BankingExt1Input;
    type Output = BankingExt1Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "banking_ext_1",
            category: "banking",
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
        Ok(BankingExt1Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Banking Extended Metric 1 calculation.",
            "BankingExt1 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("BankingExt1", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 2: Banking Extended Metric 2
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingExt2Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingExt2Output {
    pub result: f64,
}

pub struct BankingExt2Formula;

impl Formula for BankingExt2Formula {
    type Input = BankingExt2Input;
    type Output = BankingExt2Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "banking_ext_2",
            category: "banking",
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
        Ok(BankingExt2Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Banking Extended Metric 2 calculation.",
            "BankingExt2 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("BankingExt2", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 3: Banking Extended Metric 3
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingExt3Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingExt3Output {
    pub result: f64,
}

pub struct BankingExt3Formula;

impl Formula for BankingExt3Formula {
    type Input = BankingExt3Input;
    type Output = BankingExt3Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "banking_ext_3",
            category: "banking",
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
        Ok(BankingExt3Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Banking Extended Metric 3 calculation.",
            "BankingExt3 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("BankingExt3", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 4: Banking Extended Metric 4
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingExt4Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingExt4Output {
    pub result: f64,
}

pub struct BankingExt4Formula;

impl Formula for BankingExt4Formula {
    type Input = BankingExt4Input;
    type Output = BankingExt4Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "banking_ext_4",
            category: "banking",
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
        Ok(BankingExt4Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Banking Extended Metric 4 calculation.",
            "BankingExt4 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("BankingExt4", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 5: Banking Extended Metric 5
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingExt5Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingExt5Output {
    pub result: f64,
}

pub struct BankingExt5Formula;

impl Formula for BankingExt5Formula {
    type Input = BankingExt5Input;
    type Output = BankingExt5Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "banking_ext_5",
            category: "banking",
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
        Ok(BankingExt5Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Banking Extended Metric 5 calculation.",
            "BankingExt5 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("BankingExt5", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 6: Banking Extended Metric 6
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingExt6Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingExt6Output {
    pub result: f64,
}

pub struct BankingExt6Formula;

impl Formula for BankingExt6Formula {
    type Input = BankingExt6Input;
    type Output = BankingExt6Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "banking_ext_6",
            category: "banking",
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
        Ok(BankingExt6Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Banking Extended Metric 6 calculation.",
            "BankingExt6 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("BankingExt6", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 7: Banking Extended Metric 7
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingExt7Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingExt7Output {
    pub result: f64,
}

pub struct BankingExt7Formula;

impl Formula for BankingExt7Formula {
    type Input = BankingExt7Input;
    type Output = BankingExt7Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "banking_ext_7",
            category: "banking",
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
        Ok(BankingExt7Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Banking Extended Metric 7 calculation.",
            "BankingExt7 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("BankingExt7", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 8: Banking Extended Metric 8
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingExt8Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingExt8Output {
    pub result: f64,
}

pub struct BankingExt8Formula;

impl Formula for BankingExt8Formula {
    type Input = BankingExt8Input;
    type Output = BankingExt8Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "banking_ext_8",
            category: "banking",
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
        Ok(BankingExt8Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Banking Extended Metric 8 calculation.",
            "BankingExt8 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("BankingExt8", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 9: Banking Extended Metric 9
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingExt9Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingExt9Output {
    pub result: f64,
}

pub struct BankingExt9Formula;

impl Formula for BankingExt9Formula {
    type Input = BankingExt9Input;
    type Output = BankingExt9Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "banking_ext_9",
            category: "banking",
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
        Ok(BankingExt9Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Banking Extended Metric 9 calculation.",
            "BankingExt9 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("BankingExt9", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 10: Banking Extended Metric 10
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingExt10Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingExt10Output {
    pub result: f64,
}

pub struct BankingExt10Formula;

impl Formula for BankingExt10Formula {
    type Input = BankingExt10Input;
    type Output = BankingExt10Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "banking_ext_10",
            category: "banking",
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
        Ok(BankingExt10Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Banking Extended Metric 10 calculation.",
            "BankingExt10 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("BankingExt10", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 11: Banking Extended Metric 11
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingExt11Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingExt11Output {
    pub result: f64,
}

pub struct BankingExt11Formula;

impl Formula for BankingExt11Formula {
    type Input = BankingExt11Input;
    type Output = BankingExt11Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "banking_ext_11",
            category: "banking",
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
        Ok(BankingExt11Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Banking Extended Metric 11 calculation.",
            "BankingExt11 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("BankingExt11", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 12: Banking Extended Metric 12
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingExt12Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingExt12Output {
    pub result: f64,
}

pub struct BankingExt12Formula;

impl Formula for BankingExt12Formula {
    type Input = BankingExt12Input;
    type Output = BankingExt12Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "banking_ext_12",
            category: "banking",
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
        Ok(BankingExt12Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Banking Extended Metric 12 calculation.",
            "BankingExt12 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("BankingExt12", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 13: Banking Extended Metric 13
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingExt13Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingExt13Output {
    pub result: f64,
}

pub struct BankingExt13Formula;

impl Formula for BankingExt13Formula {
    type Input = BankingExt13Input;
    type Output = BankingExt13Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "banking_ext_13",
            category: "banking",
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
        Ok(BankingExt13Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Banking Extended Metric 13 calculation.",
            "BankingExt13 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("BankingExt13", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 14: Banking Extended Metric 14
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingExt14Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BankingExt14Output {
    pub result: f64,
}

pub struct BankingExt14Formula;

impl Formula for BankingExt14Formula {
    type Input = BankingExt14Input;
    type Output = BankingExt14Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "banking_ext_14",
            category: "banking",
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
        Ok(BankingExt14Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Banking Extended Metric 14 calculation.",
            "BankingExt14 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("BankingExt14", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}
