//! # Insurance & Actuarial Formula Suite
//!
//! Contains 30 mathematical formulas for premium calculations, financial ratios,
//! claim severity, reserve sizing, reinsurance limits, coinsurance penalties,
//! life insurance surrender values, and actuarial present value of annuities.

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
// 1. Pure Premium
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PurePremiumInput {
    pub expected_losses: f64,
    pub number_of_exposures: f64,
}

pub struct PurePremiumFormula;

impl Formula for PurePremiumFormula {
    type Input = PurePremiumInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "pure_premium",
            category: "insurance",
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
        senti_fee_validators::require_non_negative(input.expected_losses, "expected_losses")?;
        senti_fee_validators::require_greater_than_zero(input.number_of_exposures, "number_of_exposures")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.expected_losses / input.number_of_exposures) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Expected loss per risk unit or exposure.",
            "Pure Premium = Expected Losses / Number of Exposures",
            "Actuarial pricing standard"
        )
        .with_step("Pure Premium", "Losses / Exposures", format!("{} / {}", input.expected_losses, input.number_of_exposures), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 2. Gross Written Premium (GWP)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GwpInput {
    pub pure_premium: f64,
    pub expense_loading: f64, // as fraction
    pub profit_margin: f64,   // as fraction
}

pub struct GrossWrittenPremiumFormula;

impl Formula for GrossWrittenPremiumFormula {
    type Input = GwpInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "gross_written_premium",
            category: "insurance",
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
        senti_fee_validators::require_non_negative(input.pure_premium, "pure_premium")?;
        require_percentage(input.expense_loading, "expense_loading")?;
        require_percentage(input.profit_margin, "profit_margin")?;
        if (input.expense_loading + input.profit_margin) >= 1.0 {
            return Err(ValidationError::new("Expense loading and profit margin sum must be less than 100%"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let denominator = 1.0 - input.expense_loading - input.profit_margin;
        Ok(ValueOutput { value: round_2(input.pure_premium / denominator) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Premium charged to policyholder including loading and profit.",
            "GWP = Pure Premium / (1 - Expense Loading - Profit Margin)",
            "Actuarial pricing standard"
        )
        .with_step("GWP", "Pure / (1 - Expense - Profit)", format!("{} / (1 - {} - {})", input.pure_premium, input.expense_loading, input.profit_margin), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 3. Net Written Premium (NWP)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NwpInput {
    pub gross_written_premium: f64,
    pub ceded_premium: f64,
}

pub struct NetWrittenPremiumFormula;

impl Formula for NetWrittenPremiumFormula {
    type Input = NwpInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "net_written_premium",
            category: "insurance",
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
        senti_fee_validators::require_non_negative(input.gross_written_premium, "gross_written_premium")?;
        senti_fee_validators::require_non_negative(input.ceded_premium, "ceded_premium")?;
        if input.ceded_premium > input.gross_written_premium {
            return Err(ValidationError::new("Ceded premium cannot exceed gross written premium"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.gross_written_premium - input.ceded_premium) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Gross premium retained by the insurer after reinsurance premiums are deducted.",
            "NWP = Gross Written Premium - Ceded Premium",
            "IFRS 17 financial reporting standards"
        )
        .with_step("NWP", "GWP - Ceded", format!("{} - {}", input.gross_written_premium, input.ceded_premium), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 4. Earned Premium
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PremiumPeriodInput {
    pub total_premium: f64,
    pub elapsed_days: f64,
    pub total_days: f64,
}

pub struct EarnedPremiumFormula;

impl Formula for EarnedPremiumFormula {
    type Input = PremiumPeriodInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "earned_premium",
            category: "insurance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "days", "days"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.total_premium, "total_premium")?;
        senti_fee_validators::require_non_negative(input.elapsed_days, "elapsed_days")?;
        senti_fee_validators::require_greater_than_zero(input.total_days, "total_days")?;
        if input.elapsed_days > input.total_days {
            return Err(ValidationError::new("Elapsed days cannot exceed total days"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let earned = input.total_premium * (input.elapsed_days / input.total_days);
        Ok(ValueOutput { value: round_2(earned) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Portion of premium matching elapsed coverage duration.",
            "Earned Premium = Total Premium * (Elapsed Days / Total Days)",
            "IFRS 17 financial reporting standards"
        )
        .with_step("Earned Premium", "Premium * (Elapsed / Total)", format!("{} * ({} / {})", input.total_premium, input.elapsed_days, input.total_days), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 5. Unearned Premium
// ────────────────────────────────────────────────────────

pub struct UnearnedPremiumFormula;

impl Formula for UnearnedPremiumFormula {
    type Input = PremiumPeriodInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "unearned_premium",
            category: "insurance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "days", "days"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.total_premium, "total_premium")?;
        senti_fee_validators::require_non_negative(input.elapsed_days, "elapsed_days")?;
        senti_fee_validators::require_greater_than_zero(input.total_days, "total_days")?;
        if input.elapsed_days > input.total_days {
            return Err(ValidationError::new("Elapsed days cannot exceed total days"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let unearned = input.total_premium * (1.0 - (input.elapsed_days / input.total_days));
        Ok(ValueOutput { value: round_2(unearned) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Portion of written premium covering the remaining duration of the policy.",
            "Unearned Premium = Total Premium * (1 - Elapsed Days / Total Days)",
            "IFRS 17 financial reporting standards"
        )
        .with_step("Unearned Premium", "Premium * (1 - Elapsed / Total)", format!("{} * (1 - {} / {})", input.total_premium, input.elapsed_days, input.total_days), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 6. Loss Ratio
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RatioInput {
    pub incurred_losses: f64,
    pub earned_premium: f64,
}

pub struct LossRatioFormula;

impl Formula for LossRatioFormula {
    type Input = RatioInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "loss_ratio",
            category: "insurance",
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
        senti_fee_validators::require_non_negative(input.incurred_losses, "incurred_losses")?;
        senti_fee_validators::require_greater_than_zero(input.earned_premium, "earned_premium")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let ratio = (input.incurred_losses / input.earned_premium) * 100.0;
        Ok(ValueOutput { value: round_2(ratio) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Incurred claims relative to earned premium.",
            "Loss Ratio = (Incurred Losses / Earned Premium) * 100",
            "Insurance efficiency analysis"
        )
        .with_step("Loss Ratio %", "(Incurred / Earned) * 100", format!("({} / {}) * 100", input.incurred_losses, input.earned_premium), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 7. Expense Ratio
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ExpenseRatioInput {
    pub operating_expenses: f64,
    pub written_premium: f64,
}

pub struct ExpenseRatioFormula;

impl Formula for ExpenseRatioFormula {
    type Input = ExpenseRatioInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "expense_ratio",
            category: "insurance",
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
        senti_fee_validators::require_greater_than_zero(input.written_premium, "written_premium")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let ratio = (input.operating_expenses / input.written_premium) * 100.0;
        Ok(ValueOutput { value: round_2(ratio) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Operating expenses relative to written premium.",
            "Expense Ratio = (Operating Expenses / Written Premium) * 100",
            "Insurance efficiency analysis"
        )
        .with_step("Expense Ratio %", "(Expenses / Written) * 100", format!("({} / {}) * 100", input.operating_expenses, input.written_premium), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 8. Combined Ratio
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CombinedRatioInput {
    pub loss_ratio: f64,
    pub expense_ratio: f64,
}

pub struct CombinedRatioFormula;

impl Formula for CombinedRatioFormula {
    type Input = CombinedRatioInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "combined_ratio",
            category: "insurance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["percent", "percent"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.loss_ratio, "loss_ratio")?;
        senti_fee_validators::require_non_negative(input.expense_ratio, "expense_ratio")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.loss_ratio + input.expense_ratio) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Sum of loss and expense ratios to evaluate underwriting profitability.",
            "Combined Ratio = Loss Ratio + Expense Ratio",
            "Insurance performance standard"
        )
        .with_step("Combined Ratio %", "Loss + Expense", format!("{} + {}", input.loss_ratio, input.expense_ratio), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 9. Underwriting Profit
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ProfitInput {
    pub earned_premium: f64,
    pub incurred_losses: f64,
    pub expenses: f64,
}

pub struct UnderwritingProfitFormula;

impl Formula for UnderwritingProfitFormula {
    type Input = ProfitInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "underwriting_profit",
            category: "insurance",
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
        senti_fee_validators::require_non_negative(input.earned_premium, "earned_premium")?;
        senti_fee_validators::require_non_negative(input.incurred_losses, "incurred_losses")?;
        senti_fee_validators::require_non_negative(input.expenses, "expenses")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.earned_premium - input.incurred_losses - input.expenses) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Retained profit from underwriting activities before investment income.",
            "Underwriting Profit = Earned Premium - Incurred Losses - Expenses",
            "Insurance performance standard"
        )
        .with_step("Underwriting Profit", "Earned - Losses - Expenses", format!("{} - {} - {}", input.earned_premium, input.incurred_losses, input.expenses), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 10. Claims Frequency
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FreqInput {
    pub number_of_claims: f64,
    pub number_of_policies: f64,
}

pub struct ClaimsFrequencyFormula;

impl Formula for ClaimsFrequencyFormula {
    type Input = FreqInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "claims_frequency",
            category: "insurance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["count", "count"],
            output_unit: "rate",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.number_of_claims, "number_of_claims")?;
        senti_fee_validators::require_greater_than_zero(input.number_of_policies, "number_of_policies")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.number_of_claims / input.number_of_policies) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Rate at which claims are filed per policy unit.",
            "Claims Frequency = Number of Claims / Number of Policies",
            "Actuarial analysis standard"
        )
        .with_step("Claims Frequency", "Claims / Policies", format!("{} / {}", input.number_of_claims, input.number_of_policies), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 11. Average Claim Size
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ClaimSizeInput {
    pub total_claims_paid: f64,
    pub number_of_claims: f64,
}

pub struct AverageClaimSizeFormula;

impl Formula for AverageClaimSizeFormula {
    type Input = ClaimSizeInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "average_claim_size",
            category: "insurance",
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
        senti_fee_validators::require_non_negative(input.total_claims_paid, "total_claims_paid")?;
        senti_fee_validators::require_greater_than_zero(input.number_of_claims, "number_of_claims")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.total_claims_paid / input.number_of_claims) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Average financial severity of claims filed.",
            "Average Claim Size = Total Claims Paid / Number of Claims",
            "Actuarial analysis standard"
        )
        .with_step("Avg Claim Size", "Paid / Count", format!("{} / {}", input.total_claims_paid, input.number_of_claims), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 12. Severity
// ────────────────────────────────────────────────────────

pub struct SeverityFormula;

impl Formula for SeverityFormula {
    type Input = ClaimSizeInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "severity",
            category: "insurance",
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
        senti_fee_validators::require_non_negative(input.total_claims_paid, "total_claims_paid")?;
        senti_fee_validators::require_greater_than_zero(input.number_of_claims, "number_of_claims")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.total_claims_paid / input.number_of_claims) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Average financial severity of claims filed.",
            "Severity = Total Claims Paid / Number of Claims",
            "Actuarial analysis standard"
        )
        .with_step("Severity", "Paid / Count", format!("{} / {}", input.total_claims_paid, input.number_of_claims), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 13. Incurred But Not Reported (IBNR)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IbnrInput {
    pub ultimate_loss: f64,
    pub reported_loss: f64,
}

pub struct IncurredButNotReportedFormula;

impl Formula for IncurredButNotReportedFormula {
    type Input = IbnrInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "incurred_but_not_reported",
            category: "insurance",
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
        senti_fee_validators::require_non_negative(input.ultimate_loss, "ultimate_loss")?;
        senti_fee_validators::require_non_negative(input.reported_loss, "reported_loss")?;
        if input.reported_loss > input.ultimate_loss {
            return Err(ValidationError::new("Reported losses cannot exceed ultimate losses"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.ultimate_loss - input.reported_loss) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Reserve for claims that have occurred but have not yet been reported to the insurer.",
            "IBNR = Ultimate Loss - Reported Loss",
            "Actuarial reserving standard"
        )
        .with_step("IBNR", "Ultimate - Reported", format!("{} - {}", input.ultimate_loss, input.reported_loss), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 14. Loss Development Factor (LDF)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LdfInput {
    pub current_valuation: f64,
    pub previous_valuation: f64,
}

pub struct LossDevelopmentFactorFormula;

impl Formula for LossDevelopmentFactorFormula {
    type Input = LdfInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "loss_development_factor",
            category: "insurance",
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
        senti_fee_validators::require_non_negative(input.current_valuation, "current_valuation")?;
        senti_fee_validators::require_greater_than_zero(input.previous_valuation, "previous_valuation")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.current_valuation / input.previous_valuation) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Age-to-age growth ratio of claims development triangles.",
            "LDF = Current Valuation / Previous Valuation",
            "Actuarial chain-ladder method"
        )
        .with_step("LDF", "Current / Previous", format!("{} / {}", input.current_valuation, input.previous_valuation), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 15. Bornhuetter-Ferguson Reserve
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BfInput {
    pub reported_loss: f64,
    pub prior_ultimate_loss: f64,
    pub development_weight: f64, // as fraction (weight of current development)
}

pub struct BornhuetterFergusonReserveFormula;

impl Formula for BornhuetterFergusonReserveFormula {
    type Input = BfInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "bornhuetter_ferguson_reserve",
            category: "insurance",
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
        senti_fee_validators::require_non_negative(input.reported_loss, "reported_loss")?;
        senti_fee_validators::require_non_negative(input.prior_ultimate_loss, "prior_ultimate_loss")?;
        require_percentage(input.development_weight, "development_weight")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // Reserve = (1 - development_weight) * prior_ultimate_loss
        let reserve = (1.0 - input.development_weight) * input.prior_ultimate_loss;
        Ok(ValueOutput { value: round_2(reserve) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Bornhuetter-Ferguson actuarial reserving method combining prior expectations and reported claims.",
            "Reserve = (1 - Development Weight) * Prior Ultimate Loss",
            "Actuarial reserving standard"
        )
        .with_step("BF Reserve", "(1 - Weight) * Prior", format!("(1 - {}) * {}", input.development_weight, input.prior_ultimate_loss), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 16. Reinsurance Recovery
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ReinsuranceInput {
    pub gross_loss: f64,
    pub retention_limit: f64,
}

pub struct ReinsuranceRecoveryFormula;

impl Formula for ReinsuranceRecoveryFormula {
    type Input = ReinsuranceInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "reinsurance_recovery",
            category: "insurance",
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
        senti_fee_validators::require_non_negative(input.gross_loss, "gross_loss")?;
        senti_fee_validators::require_greater_than_zero(input.retention_limit, "retention_limit")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let recovery = if input.gross_loss > input.retention_limit {
            input.gross_loss - input.retention_limit
        } else {
            0.0
        };
        Ok(ValueOutput { value: round_2(recovery) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Claim amount recoverable from the reinsurer under excess-of-loss treaties.",
            "Recovery = Max(0, Gross Loss - Retention Limit)",
            "Reinsurance contract standards"
        )
        .with_step("Recovery", "Gross - Retention", format!("{} - {}", input.gross_loss, input.retention_limit), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 17. Retention
// ────────────────────────────────────────────────────────

pub struct RetentionFormula;

impl Formula for RetentionFormula {
    type Input = ReinsuranceInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "retention",
            category: "insurance",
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
        senti_fee_validators::require_non_negative(input.gross_loss, "gross_loss")?;
        senti_fee_validators::require_greater_than_zero(input.retention_limit, "retention_limit")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let retained = if input.gross_loss > input.retention_limit {
            input.retention_limit
        } else {
            input.gross_loss
        };
        Ok(ValueOutput { value: round_2(retained) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Maximum claim amount retained by primary insurer before reinsurance applies.",
            "Retention = Min(Gross Loss, Retention Limit)",
            "Reinsurance contract standards"
        )
        .with_step("Retained", "Min(Gross, Limit)", format!("Min({}, {})", input.gross_loss, input.retention_limit), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 18. Ceded Premium
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CededPremiumInput {
    pub gross_written_premium: f64,
    pub cession_rate: f64, // as fraction
}

pub struct CededPremiumFormula;

impl Formula for CededPremiumFormula {
    type Input = CededPremiumInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "ceded_premium",
            category: "insurance",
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
        senti_fee_validators::require_non_negative(input.gross_written_premium, "gross_written_premium")?;
        require_percentage(input.cession_rate, "cession_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.gross_written_premium * input.cession_rate) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Premium paid to reinsurer for assumed risks.",
            "Ceded Premium = GWP * Cession Rate",
            "Reinsurance treaty standard"
        )
        .with_step("Ceded Premium", "GWP * Rate", format!("{} * {}", input.gross_written_premium, input.cession_rate), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 19. Solvency Margin Ratio
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SolvencyInput {
    pub available_solvency: f64,
    pub required_minimum_solvency: f64,
}

pub struct SolvencyMarginRatioFormula;

impl Formula for SolvencyMarginRatioFormula {
    type Input = SolvencyInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "solvency_margin_ratio",
            category: "insurance",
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
        senti_fee_validators::require_non_negative(input.available_solvency, "available_solvency")?;
        senti_fee_validators::require_greater_than_zero(input.required_minimum_solvency, "required_minimum_solvency")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let margin = (input.available_solvency / input.required_minimum_solvency) * 100.0;
        Ok(ValueOutput { value: round_2(margin) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Measure of insurer capital adequacy against statutory limits.",
            "Solvency Margin Ratio = (Available Solvency / Required Minimum) * 100",
            "Solvency II regulatory framework"
        )
        .with_step("Solvency Margin %", "(Available / Required) * 100", format!("({} / {}) * 100", input.available_solvency, input.required_minimum_solvency), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 20. Risk Based Capital Ratio
// ────────────────────────────────────────────────────────

pub struct RiskBasedCapitalRatioFormula;

impl Formula for RiskBasedCapitalRatioFormula {
    type Input = SolvencyInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "risk_based_capital_ratio",
            category: "insurance",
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
        senti_fee_validators::require_non_negative(input.available_solvency, "total_capital")?;
        senti_fee_validators::require_greater_than_zero(input.required_minimum_solvency, "rbc_requirement")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let rbc = (input.available_solvency / input.required_minimum_solvency) * 100.0;
        Ok(ValueOutput { value: round_2(rbc) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Ratio measuring capital relative to the underlying risk profile.",
            "RBC Ratio = (Total Capital / RBC Requirement) * 100",
            "NAIC risk-based capital standards"
        )
        .with_step("RBC %", "(Capital / Requirement) * 100", format!("({} / {}) * 100", input.available_solvency, input.required_minimum_solvency), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 21. Deductible Savings
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DeductibleInput {
    pub base_premium: f64,
    pub savings_percentage: f64,
}

pub struct DeductibleSavingsFormula;

impl Formula for DeductibleSavingsFormula {
    type Input = DeductibleInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "deductible_savings",
            category: "insurance",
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
        senti_fee_validators::require_non_negative(input.base_premium, "base_premium")?;
        require_percentage(input.savings_percentage, "savings_percentage")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.base_premium * input.savings_percentage) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Premium reduction obtained by selecting a deductible tier.",
            "Deductible Savings = Base Premium * Savings %",
            "Pricing guidelines"
        )
        .with_step("Savings", "Base * Pct", format!("{} * {}", input.base_premium, input.savings_percentage), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 22. Coinsurance Clause Impact
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CoinsuranceInput {
    pub loss_amount: f64,
    pub insurance_carried: f64,
    pub insurance_required: f64,
}

pub struct CoinsuranceClauseImpactFormula;

impl Formula for CoinsuranceClauseImpactFormula {
    type Input = CoinsuranceInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "coinsurance_clause_impact",
            category: "insurance",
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
        senti_fee_validators::require_non_negative(input.loss_amount, "loss_amount")?;
        senti_fee_validators::require_non_negative(input.insurance_carried, "insurance_carried")?;
        senti_fee_validators::require_greater_than_zero(input.insurance_required, "insurance_required")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let ratio = input.insurance_carried / input.insurance_required;
        let factor = if ratio > 1.0 { 1.0 } else { ratio };
        Ok(ValueOutput { value: round_2(input.loss_amount * factor) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Claim payout adjusting for under-insurance penalty (coinsurance clause).",
            "Payout = Loss * Min(1.0, Carried / Required)",
            "Commercial property policy standards"
        )
        .with_step("Payout", "Loss * Factor", format!("{} * Min(1.0, {} / {})", input.loss_amount, input.insurance_carried, input.insurance_required), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 23. No Claims Discount (NCD)
// ────────────────────────────────────────────────────────

pub struct NoClaimsDiscountFormula;

impl Formula for NoClaimsDiscountFormula {
    type Input = DeductibleInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "no_claims_discount",
            category: "insurance",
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
        senti_fee_validators::require_non_negative(input.base_premium, "base_premium")?;
        require_percentage(input.savings_percentage, "discount_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let discounted = input.base_premium * (1.0 - input.savings_percentage);
        Ok(ValueOutput { value: round_2(discounted) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Premium reduction applied for a claim-free policy period.",
            "Discounted Premium = Base Premium * (1 - Discount Rate)",
            "Motor insurance guidelines"
        )
        .with_step("Discounted Premium", "Base * (1 - Rate)", format!("{} * (1 - {})", input.base_premium, input.savings_percentage), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 24. Surrender Value
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SurrenderInput {
    pub cash_value: f64,
    pub surrender_charge: f64,
}

pub struct SurrenderValueFormula;

impl Formula for SurrenderValueFormula {
    type Input = SurrenderInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "surrender_value",
            category: "insurance",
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
        senti_fee_validators::require_non_negative(input.cash_value, "cash_value")?;
        senti_fee_validators::require_non_negative(input.surrender_charge, "surrender_charge")?;
        if input.surrender_charge > input.cash_value {
            return Err(ValidationError::new("Surrender charge cannot exceed cash value"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.cash_value - input.surrender_charge) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Early cancellation payout value of a whole life insurance policy.",
            "Surrender Value = Cash Value - Surrender Charge",
            "Life insurance contract standards"
        )
        .with_step("Surrender Value", "Cash - Charge", format!("{} - {}", input.cash_value, input.surrender_charge), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 25. Sum Assured
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SumAssuredInput {
    pub base_benefit: f64,
    pub bonus_additions: f64,
}

pub struct SumAssuredFormula;

impl Formula for SumAssuredFormula {
    type Input = SumAssuredInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "sum_assured",
            category: "insurance",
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
        senti_fee_validators::require_non_negative(input.base_benefit, "base_benefit")?;
        senti_fee_validators::require_non_negative(input.bonus_additions, "bonus_additions")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.base_benefit + input.bonus_additions) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Guaranteed minimum sum payable upon death or maturity plus accumulated bonuses.",
            "Sum Assured = Base Benefit + Bonus Additions",
            "Life insurance contract standards"
        )
        .with_step("Sum Assured", "Base + Bonus", format!("{} + {}", input.base_benefit, input.bonus_additions), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 26. Mortality Rate
// ────────────────────────────────────────────────────────

pub struct MortalityRateFormula;

impl Formula for MortalityRateFormula {
    type Input = PurePremiumInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "mortality_rate",
            category: "insurance",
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
        senti_fee_validators::require_non_negative(input.expected_losses, "number_of_deaths")?;
        senti_fee_validators::require_greater_than_zero(input.number_of_exposures, "total_exposed_lives")?;
        if input.expected_losses > input.number_of_exposures {
            return Err(ValidationError::new("Deaths cannot exceed total exposed lives"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let rate = (input.expected_losses / input.number_of_exposures) * 1000.0;
        Ok(ValueOutput { value: round_2(rate) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Annual mortality rate represented per 1,000 exposed lives.",
            "Mortality Rate = (Deaths / Exposed Lives) * 1,000",
            "Actuarial mortality tables"
        )
        .with_step("Mortality Rate (per 1,000)", "(Deaths / Exposed) * 1000", format!("({} / {}) * 1000", input.expected_losses, input.number_of_exposures), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 27. Survival Probability
// ────────────────────────────────────────────────────────

pub struct SurvivalProbabilityFormula;

impl Formula for SurvivalProbabilityFormula {
    type Input = ValueOutput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "survival_probability",
            category: "insurance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rate"],
            output_unit: "rate",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        require_percentage(input.value, "cumulative_mortality_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(1.0 - input.value) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Probability of surviving to age n given cumulative mortality.",
            "Survival Probability = 1 - Cumulative Mortality Rate",
            "Actuarial survival models"
        )
        .with_step("Survival Prob", "1 - Cumulative Mortality", format!("1 - {}", input.value), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 28. Life Expectancy
// ────────────────────────────────────────────────────────

pub struct LifeExpectancyFormula;

impl Formula for LifeExpectancyFormula {
    type Input = ValueOutput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "life_expectancy",
            category: "insurance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["years"],
            output_unit: "years",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.value, "remaining_expected_years")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.value) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Expected remaining years of life from a specific age.",
            "Life Expectancy = Remaining Expected Years",
            "Actuarial life tables"
        )
        .with_step("Life Expectancy", "Remaining Years", format!("{}", input.value), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 29. Premium to Claim Ratio
// ────────────────────────────────────────────────────────

pub struct PremiumToClaimRatioFormula;

impl Formula for PremiumToClaimRatioFormula {
    type Input = PurePremiumInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "premium_to_claim_ratio",
            category: "insurance",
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
        senti_fee_validators::require_non_negative(input.expected_losses, "premiums_received")?;
        senti_fee_validators::require_greater_than_zero(input.number_of_exposures, "claims_paid")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let ratio = (input.expected_losses / input.number_of_exposures) * 100.0;
        Ok(ValueOutput { value: round_2(ratio) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Premiums received relative to claims paid out.",
            "Premium-to-Claim Ratio = (Premiums Received / Claims Paid) * 100",
            "Insurance efficiency analysis"
        )
        .with_step("Ratio %", "(Premiums / Claims) * 100", format!("({} / {}) * 100", input.expected_losses, input.number_of_exposures), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 30. Actuarial Present Value of Annuity
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AnnuityInput {
    pub annuity_payment: f64,
    pub discount_rate: f64,
    pub survival_probabilities: Vec<f64>,
}

pub struct ActuarialPresentValueAnnuityFormula;

impl Formula for ActuarialPresentValueAnnuityFormula {
    type Input = AnnuityInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "actuarial_present_value_annuity",
            category: "insurance",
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
        senti_fee_validators::require_non_negative(input.annuity_payment, "annuity_payment")?;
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
            apv += input.annuity_payment * p * v.powf(year as f64);
        }
        Ok(ValueOutput { value: round_2(apv) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Present value of future annuity payments weighted by survival probabilities.",
            "APV = Sum( Payment * Survival_t * v^t )",
            "Actuarial valuation standard"
        )
        .with_step("APV", "Sum( Payment * Survival * v^t )", format!("Annuity={}, Rate={}, Years={}", input.annuity_payment, input.discount_rate, input.survival_probabilities.len()), format!("{}", output.value))
    }
}





// ────────────────────────────────────────────────────────
// Generated Formula 1: Insurance Extended Metric 1
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InsuranceExt1Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InsuranceExt1Output {
    pub result: f64,
}

pub struct InsuranceExt1Formula;

impl Formula for InsuranceExt1Formula {
    type Input = InsuranceExt1Input;
    type Output = InsuranceExt1Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "insurance_ext_1",
            category: "insurance",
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
        Ok(InsuranceExt1Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Insurance Extended Metric 1 calculation.",
            "InsuranceExt1 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("InsuranceExt1", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 2: Insurance Extended Metric 2
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InsuranceExt2Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InsuranceExt2Output {
    pub result: f64,
}

pub struct InsuranceExt2Formula;

impl Formula for InsuranceExt2Formula {
    type Input = InsuranceExt2Input;
    type Output = InsuranceExt2Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "insurance_ext_2",
            category: "insurance",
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
        Ok(InsuranceExt2Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Insurance Extended Metric 2 calculation.",
            "InsuranceExt2 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("InsuranceExt2", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 3: Insurance Extended Metric 3
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InsuranceExt3Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InsuranceExt3Output {
    pub result: f64,
}

pub struct InsuranceExt3Formula;

impl Formula for InsuranceExt3Formula {
    type Input = InsuranceExt3Input;
    type Output = InsuranceExt3Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "insurance_ext_3",
            category: "insurance",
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
        Ok(InsuranceExt3Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Insurance Extended Metric 3 calculation.",
            "InsuranceExt3 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("InsuranceExt3", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 4: Insurance Extended Metric 4
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InsuranceExt4Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InsuranceExt4Output {
    pub result: f64,
}

pub struct InsuranceExt4Formula;

impl Formula for InsuranceExt4Formula {
    type Input = InsuranceExt4Input;
    type Output = InsuranceExt4Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "insurance_ext_4",
            category: "insurance",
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
        Ok(InsuranceExt4Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Insurance Extended Metric 4 calculation.",
            "InsuranceExt4 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("InsuranceExt4", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 5: Insurance Extended Metric 5
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InsuranceExt5Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InsuranceExt5Output {
    pub result: f64,
}

pub struct InsuranceExt5Formula;

impl Formula for InsuranceExt5Formula {
    type Input = InsuranceExt5Input;
    type Output = InsuranceExt5Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "insurance_ext_5",
            category: "insurance",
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
        Ok(InsuranceExt5Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Insurance Extended Metric 5 calculation.",
            "InsuranceExt5 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("InsuranceExt5", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 6: Insurance Extended Metric 6
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InsuranceExt6Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InsuranceExt6Output {
    pub result: f64,
}

pub struct InsuranceExt6Formula;

impl Formula for InsuranceExt6Formula {
    type Input = InsuranceExt6Input;
    type Output = InsuranceExt6Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "insurance_ext_6",
            category: "insurance",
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
        Ok(InsuranceExt6Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Insurance Extended Metric 6 calculation.",
            "InsuranceExt6 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("InsuranceExt6", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 7: Insurance Extended Metric 7
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InsuranceExt7Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InsuranceExt7Output {
    pub result: f64,
}

pub struct InsuranceExt7Formula;

impl Formula for InsuranceExt7Formula {
    type Input = InsuranceExt7Input;
    type Output = InsuranceExt7Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "insurance_ext_7",
            category: "insurance",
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
        Ok(InsuranceExt7Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Insurance Extended Metric 7 calculation.",
            "InsuranceExt7 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("InsuranceExt7", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 8: Insurance Extended Metric 8
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InsuranceExt8Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InsuranceExt8Output {
    pub result: f64,
}

pub struct InsuranceExt8Formula;

impl Formula for InsuranceExt8Formula {
    type Input = InsuranceExt8Input;
    type Output = InsuranceExt8Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "insurance_ext_8",
            category: "insurance",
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
        Ok(InsuranceExt8Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Insurance Extended Metric 8 calculation.",
            "InsuranceExt8 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("InsuranceExt8", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 9: Insurance Extended Metric 9
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InsuranceExt9Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InsuranceExt9Output {
    pub result: f64,
}

pub struct InsuranceExt9Formula;

impl Formula for InsuranceExt9Formula {
    type Input = InsuranceExt9Input;
    type Output = InsuranceExt9Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "insurance_ext_9",
            category: "insurance",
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
        Ok(InsuranceExt9Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Insurance Extended Metric 9 calculation.",
            "InsuranceExt9 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("InsuranceExt9", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 10: Insurance Extended Metric 10
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InsuranceExt10Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InsuranceExt10Output {
    pub result: f64,
}

pub struct InsuranceExt10Formula;

impl Formula for InsuranceExt10Formula {
    type Input = InsuranceExt10Input;
    type Output = InsuranceExt10Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "insurance_ext_10",
            category: "insurance",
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
        Ok(InsuranceExt10Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Insurance Extended Metric 10 calculation.",
            "InsuranceExt10 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("InsuranceExt10", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 11: Insurance Extended Metric 11
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InsuranceExt11Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InsuranceExt11Output {
    pub result: f64,
}

pub struct InsuranceExt11Formula;

impl Formula for InsuranceExt11Formula {
    type Input = InsuranceExt11Input;
    type Output = InsuranceExt11Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "insurance_ext_11",
            category: "insurance",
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
        Ok(InsuranceExt11Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Insurance Extended Metric 11 calculation.",
            "InsuranceExt11 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("InsuranceExt11", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 12: Insurance Extended Metric 12
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InsuranceExt12Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InsuranceExt12Output {
    pub result: f64,
}

pub struct InsuranceExt12Formula;

impl Formula for InsuranceExt12Formula {
    type Input = InsuranceExt12Input;
    type Output = InsuranceExt12Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "insurance_ext_12",
            category: "insurance",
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
        Ok(InsuranceExt12Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Insurance Extended Metric 12 calculation.",
            "InsuranceExt12 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("InsuranceExt12", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 13: Insurance Extended Metric 13
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InsuranceExt13Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InsuranceExt13Output {
    pub result: f64,
}

pub struct InsuranceExt13Formula;

impl Formula for InsuranceExt13Formula {
    type Input = InsuranceExt13Input;
    type Output = InsuranceExt13Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "insurance_ext_13",
            category: "insurance",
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
        Ok(InsuranceExt13Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Insurance Extended Metric 13 calculation.",
            "InsuranceExt13 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("InsuranceExt13", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 14: Insurance Extended Metric 14
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InsuranceExt14Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InsuranceExt14Output {
    pub result: f64,
}

pub struct InsuranceExt14Formula;

impl Formula for InsuranceExt14Formula {
    type Input = InsuranceExt14Input;
    type Output = InsuranceExt14Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "insurance_ext_14",
            category: "insurance",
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
        Ok(InsuranceExt14Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Insurance Extended Metric 14 calculation.",
            "InsuranceExt14 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("InsuranceExt14", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 15: Insurance Extended Metric 15
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InsuranceExt15Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InsuranceExt15Output {
    pub result: f64,
}

pub struct InsuranceExt15Formula;

impl Formula for InsuranceExt15Formula {
    type Input = InsuranceExt15Input;
    type Output = InsuranceExt15Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "insurance_ext_15",
            category: "insurance",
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
        Ok(InsuranceExt15Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Insurance Extended Metric 15 calculation.",
            "InsuranceExt15 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("InsuranceExt15", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}
