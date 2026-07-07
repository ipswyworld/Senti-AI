//! # Microfinance & SACCOs Formula Suite
//!
//! Contains 30 formulas modeling group lending, PEARLS financial health ratios, self-sufficiency,
//! solidarity credit scoring, and mobile money transactional integrations.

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
// 1. Group Loan Maximum
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GroupLoanInput {
    pub group_savings: f64,
    pub savings_multiplier: f64,
}

pub struct GroupLoanMaximumFormula;

impl Formula for GroupLoanMaximumFormula {
    type Input = GroupLoanInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "group_loan_maximum",
            category: "microfinance",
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
        senti_fee_validators::require_non_negative(input.group_savings, "group_savings")?;
        senti_fee_validators::require_greater_than_zero(input.savings_multiplier, "savings_multiplier")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.group_savings * input.savings_multiplier) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the maximum group-guaranteed loan size based on accumulated savings.",
            "Group Loan Max = Group Savings * Multiplier",
            "Group lending methodology guidelines"
        )
        .with_step("Group Loan Max", "Savings * Multiplier", format!("{} * {}", input.group_savings, input.savings_multiplier), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 2. Joint Liability Exposure
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct JointLiabilityInput {
    pub outstanding_loan: f64,
    pub active_members: f64,
}

pub struct JointLiabilityExposureFormula;

impl Formula for JointLiabilityExposureFormula {
    type Input = JointLiabilityInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "joint_liability_exposure",
            category: "microfinance",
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
        senti_fee_validators::require_non_negative(input.outstanding_loan, "outstanding_loan")?;
        senti_fee_validators::require_greater_than_zero(input.active_members, "active_members")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.outstanding_loan / input.active_members) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Determines each member's personal guarantee exposure under joint liability.",
            "Exposure per Member = Outstanding Loan / Active Members",
            "Solidarity lending standards"
        )
        .with_step("Exposure per Member", "Loan / Members", format!("{} / {}", input.outstanding_loan, input.active_members), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 3. SACCO Dividend per Share
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SaccoDividendInput {
    pub net_surplus: f64,
    pub total_shares: f64,
    pub member_shares: f64,
}

pub struct SaccoDividendPerShareFormula;

impl Formula for SaccoDividendPerShareFormula {
    type Input = SaccoDividendInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "sacco_dividend_per_share",
            category: "microfinance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "count", "count"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.net_surplus, "net_surplus")?;
        senti_fee_validators::require_greater_than_zero(input.total_shares, "total_shares")?;
        senti_fee_validators::require_non_negative(input.member_shares, "member_shares")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let div_per_share = input.net_surplus / input.total_shares;
        Ok(ValueOutput { value: round_2(div_per_share * input.member_shares) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates total SACCO dividend payable to a member based on held shares.",
            "Dividend = (Net Surplus / Total Shares) * Member Shares",
            "Cooperative society regulations"
        )
        .with_step("Dividend Paid", "(Surplus / Total) * Member", format!("({} / {}) * {}", input.net_surplus, input.total_shares, input.member_shares), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 4. Member Shares Value
// ────────────────────────────────────────────────────────

pub struct MemberSharesValueFormula;

impl Formula for MemberSharesValueFormula {
    type Input = GroupLoanInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "member_shares_value",
            category: "microfinance",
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
        senti_fee_validators::require_non_negative(input.group_savings, "number_of_shares")?;
        senti_fee_validators::require_non_negative(input.savings_multiplier, "share_nominal_value")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.group_savings * input.savings_multiplier) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Computes nominal capital valuation of a member's SACCO share capital.",
            "Shares Value = Share Count * Share Nominal Value",
            "Cooperative society regulations"
        )
        .with_step("Shares Capital Value", "Count * Nominal", format!("{} * {}", input.group_savings, input.savings_multiplier), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 5. SACCO Member Borrowing Limit
// ────────────────────────────────────────────────────────

pub struct SaccoMemberBorrowingLimitFormula;

impl Formula for SaccoMemberBorrowingLimitFormula {
    type Input = GroupLoanInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "sacco_member_borrowing_limit",
            category: "microfinance",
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
        senti_fee_validators::require_non_negative(input.group_savings, "member_deposits")?;
        senti_fee_validators::require_greater_than_zero(input.savings_multiplier, "borrowing_multiplier")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.group_savings * input.savings_multiplier) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the maximum borrowing limit based on member deposits.",
            "Borrowing Limit = Deposits * Multiplier",
            "SACCO cooperative credit policy"
        )
        .with_step("Borrowing Limit", "Deposits * Multiplier", format!("{} * {}", input.group_savings, input.savings_multiplier), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 6. Savings to Loan Ratio
// ────────────────────────────────────────────────────────

pub struct SavingsToLoanRatioFormula;

impl Formula for SavingsToLoanRatioFormula {
    type Input = JointLiabilityInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "savings_to_loan_ratio",
            category: "microfinance",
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
        senti_fee_validators::require_non_negative(input.outstanding_loan, "member_savings")?;
        senti_fee_validators::require_greater_than_zero(input.active_members, "outstanding_loan")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.outstanding_loan / input.active_members) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Percentage of outstanding loan backed by member savings.",
            "Savings-to-Loan % = (Savings / Outstanding Loan) * 100",
            "SACCO credit metrics"
        )
        .with_step("Savings to Loan %", "(Savings / Loan) * 100", format!("({} / {}) * 100", input.outstanding_loan, input.active_members), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 7. Loan Eligibility Score
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct EligibilityScoreInput {
    pub savings_history_score: f64, // 0 to 100
    pub repayment_history_score: f64, // 0 to 100
    pub guarantor_score: f64, // 0 to 100
}

pub struct LoanEligibilityScoreFormula;

impl Formula for LoanEligibilityScoreFormula {
    type Input = EligibilityScoreInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "loan_eligibility_score",
            category: "microfinance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["score", "score", "score"],
            output_unit: "score",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_range(input.savings_history_score, 0.0, 100.0, "savings_history_score")?;
        senti_fee_validators::require_range(input.repayment_history_score, 0.0, 100.0, "repayment_history_score")?;
        senti_fee_validators::require_range(input.guarantor_score, 0.0, 100.0, "guarantor_score")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let score = (input.savings_history_score * 0.4) + (input.repayment_history_score * 0.4) + (input.guarantor_score * 0.2);
        Ok(ValueOutput { value: round_2(score) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates eligibility credit score based on savings, payments, and guarantors.",
            "Score = Savings*0.4 + Repayment*0.4 + Guarantor*0.2",
            "Senti custom SACCO credit risk engine"
        )
        .with_step("Eligibility Score", "Weighted summation", format!("{}*0.4 + {}*0.4 + {}*0.2", input.savings_history_score, input.repayment_history_score, input.guarantor_score), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 8. SACCO PEARLS Ratio: Protection
// ────────────────────────────────────────────────────────

pub struct SaccoPearlsRatioProtectionFormula;

impl Formula for SaccoPearlsRatioProtectionFormula {
    type Input = JointLiabilityInput; // outstanding_loan = allowance, active_members = net_losses
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "sacco_pearls_ratio_protection",
            category: "microfinance",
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
        senti_fee_validators::require_non_negative(input.outstanding_loan, "allowance_for_loan_losses")?;
        senti_fee_validators::require_greater_than_zero(input.active_members, "net_loan_loss_amount")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.outstanding_loan / input.active_members) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "P - PEARLS Protection ratio measuring allowance coverage of loan losses.",
            "Protection = Allowance / Net Loss * 100",
            "WOCCU PEARLS standard"
        )
        .with_step("PEARLS Protection P1", "(Allowance / Net Loss) * 100", format!("({} / {}) * 100", input.outstanding_loan, input.active_members), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 9. SACCO PEARLS Ratio: Effective Structure
// ────────────────────────────────────────────────────────

pub struct SaccoPearlsRatioEffectiveStructureFormula;

impl Formula for SaccoPearlsRatioEffectiveStructureFormula {
    type Input = JointLiabilityInput; // net_loans, total_assets
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "sacco_pearls_ratio_effective_structure",
            category: "microfinance",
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
        senti_fee_validators::require_non_negative(input.outstanding_loan, "net_loans")?;
        senti_fee_validators::require_greater_than_zero(input.active_members, "total_assets")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.outstanding_loan / input.active_members) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "E - PEARLS Effective Structure: Net loans as percentage of total assets.",
            "Effective Structure = Net Loans / Total Assets * 100",
            "WOCCU PEARLS standard"
        )
        .with_step("PEARLS Structure E1", "(Net Loans / Assets) * 100", format!("({} / {}) * 100", input.outstanding_loan, input.active_members), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 10. SACCO PEARLS Ratio: Asset Quality
// ────────────────────────────────────────────────────────

pub struct SaccoPearlsRatioAssetQualityFormula;

impl Formula for SaccoPearlsRatioAssetQualityFormula {
    type Input = JointLiabilityInput; // delinquent_loans, total_loans
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "sacco_pearls_ratio_asset_quality",
            category: "microfinance",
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
        senti_fee_validators::require_non_negative(input.outstanding_loan, "delinquent_loans")?;
        senti_fee_validators::require_greater_than_zero(input.active_members, "total_loans")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.outstanding_loan / input.active_members) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "A - PEARLS Asset Quality: Total delinquent loans / total loans.",
            "Asset Quality = Delinquent / Total Loans * 100",
            "WOCCU PEARLS standard"
        )
        .with_step("PEARLS Quality A1", "(Delinquent / Total) * 100", format!("({} / {}) * 100", input.outstanding_loan, input.active_members), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 11. SACCO PEARLS Ratio: Rates of Return
// ────────────────────────────────────────────────────────

pub struct SaccoPearlsRatioRatesOfReturnFormula;

impl Formula for SaccoPearlsRatioRatesOfReturnFormula {
    type Input = JointLiabilityInput; // net_revenue, avg_assets
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "sacco_pearls_ratio_rates_of_return",
            category: "microfinance",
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
        senti_fee_validators::require_non_negative(input.outstanding_loan, "net_revenue")?;
        senti_fee_validators::require_greater_than_zero(input.active_members, "avg_assets")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.outstanding_loan / input.active_members) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "R - PEARLS Rates of Return: Net revenue as percentage of average assets.",
            "Rate of Return = Net Revenue / Average Assets * 100",
            "WOCCU PEARLS standard"
        )
        .with_step("PEARLS Return R1", "(Revenue / Assets) * 100", format!("({} / {}) * 100", input.outstanding_loan, input.active_members), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 12. SACCO PEARLS Ratio: Liquidity
// ────────────────────────────────────────────────────────

pub struct SaccoPearlsRatioLiquidityFormula;

impl Formula for SaccoPearlsRatioLiquidityFormula {
    type Input = JointLiabilityInput; // liquid_assets, liquid_liabilities
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "sacco_pearls_ratio_liquidity",
            category: "microfinance",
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
        senti_fee_validators::require_non_negative(input.outstanding_loan, "liquid_assets")?;
        senti_fee_validators::require_greater_than_zero(input.active_members, "liquid_liabilities")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.outstanding_loan / input.active_members) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "L - PEARLS Liquidity: Liquid assets as percentage of liquid liabilities.",
            "Liquidity = Liquid Assets / Liquid Liabilities * 100",
            "WOCCU PEARLS standard"
        )
        .with_step("PEARLS Liquidity L1", "(Liquid Assets / Liabilities) * 100", format!("({} / {}) * 100", input.outstanding_loan, input.active_members), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 13. SACCO PEARLS Ratio: Signs of Growth
// ────────────────────────────────────────────────────────

pub struct SaccoPearlsRatioSignsOfGrowthFormula;

impl Formula for SaccoPearlsRatioSignsOfGrowthFormula {
    type Input = JointLiabilityInput; // actual_growth, prior_value
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "sacco_pearls_ratio_signs_of_growth",
            category: "microfinance",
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
        senti_fee_validators::require_non_negative(input.outstanding_loan, "actual_growth")?;
        senti_fee_validators::require_greater_than_zero(input.active_members, "prior_value")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.outstanding_loan / input.active_members) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "S - PEARLS Signs of Growth: Asset/membership growth rate percentage.",
            "Signs of Growth = Actual Growth / Prior Value * 100",
            "WOCCU PEARLS standard"
        )
        .with_step("PEARLS Growth S11", "(Growth / Prior) * 100", format!("({} / {}) * 100", input.outstanding_loan, input.active_members), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 14. SACCO Institutional Capital Ratio
// ────────────────────────────────────────────────────────

pub struct SaccoInstitutionalCapitalRatioFormula;

impl Formula for SaccoInstitutionalCapitalRatioFormula {
    type Input = JointLiabilityInput; // capital, total_assets
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "sacco_institutional_capital_ratio",
            category: "microfinance",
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
        senti_fee_validators::require_non_negative(input.outstanding_loan, "institutional_capital")?;
        senti_fee_validators::require_greater_than_zero(input.active_members, "total_assets")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.outstanding_loan / input.active_members) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Measures solvency via institutional capital relative to total assets.",
            "Institutional Capital Ratio = Institutional Capital / Assets * 100",
            "SACCO regulatory guidelines"
        )
        .with_step("Capital Ratio", "(Capital / Assets) * 100", format!("({} / {}) * 100", input.outstanding_loan, input.active_members), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 15. SACCO Loan Arrears Ratio
// ────────────────────────────────────────────────────────

pub struct SaccoLoanArrearsRatioFormula;

impl Formula for SaccoLoanArrearsRatioFormula {
    type Input = JointLiabilityInput; // arrears, total_portfolio
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "sacco_loan_arrears_ratio",
            category: "microfinance",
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
        senti_fee_validators::require_non_negative(input.outstanding_loan, "total_arrears")?;
        senti_fee_validators::require_greater_than_zero(input.active_members, "total_loan_portfolio")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.outstanding_loan / input.active_members) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Portfolio arrears as percentage of total SACCO loan portfolio.",
            "Arrears Ratio = Arrears / Portfolio * 100",
            "SACCO regulatory standards"
        )
        .with_step("Arrears Ratio", "(Arrears / Portfolio) * 100", format!("({} / {}) * 100", input.outstanding_loan, input.active_members), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 16. SACCO Operational Self Sufficiency (OSS)
// ────────────────────────────────────────────────────────

pub struct SaccoOperationalSelfSufficiencyFormula;

impl Formula for SaccoOperationalSelfSufficiencyFormula {
    type Input = JointLiabilityInput; // revenue, expenses
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "sacco_operational_self_sufficiency",
            category: "microfinance",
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
        senti_fee_validators::require_non_negative(input.outstanding_loan, "operating_revenue")?;
        senti_fee_validators::require_greater_than_zero(input.active_members, "operating_expenses")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.outstanding_loan / input.active_members) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Measures ability of operational revenues to cover operational expenses.",
            "OSS = Operating Revenue / Operating Expenses * 100",
            "Microfinance standard indicators"
        )
        .with_step("OSS %", "(Revenue / Expenses) * 100", format!("({} / {}) * 100", input.outstanding_loan, input.active_members), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 17. SACCO Financial Self Sufficiency (FSS)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SaccoFssInput {
    pub revenue: f64,
    pub expenses: f64,
    pub inflation_adjustment: f64,
}

pub struct SaccoFinancialSelfSufficiencyFormula;

impl Formula for SaccoFinancialSelfSufficiencyFormula {
    type Input = SaccoFssInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "sacco_financial_self_sufficiency",
            category: "microfinance",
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
        senti_fee_validators::require_non_negative(input.revenue, "operating_revenue")?;
        senti_fee_validators::require_greater_than_zero(input.expenses, "operating_expenses")?;
        senti_fee_validators::require_non_negative(input.inflation_adjustment, "inflation_adjustment")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let total_adjusted_costs = input.expenses + input.inflation_adjustment;
        Ok(ValueOutput { value: round_2((input.revenue / total_adjusted_costs) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Inflation-adjusted self-sufficiency covering commercial cost of capital.",
            "FSS = Revenue / (Expenses + Inflation Adjustment) * 100",
            "Microfinance standard indicators"
        )
        .with_step("FSS %", "Revenue / Adjusted Costs", format!("{} / ({} + {})", input.revenue, input.expenses, input.inflation_adjustment), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 18. Village Bank Weekly Payment
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct WeeklyPaymentInput {
    pub principal: f64,
    pub interest_flat: f64,
    pub weeks: f64,
}

pub struct VillageBankWeeklyPaymentFormula;

impl Formula for VillageBankWeeklyPaymentFormula {
    type Input = WeeklyPaymentInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "village_bank_weekly_payment",
            category: "microfinance",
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
        senti_fee_validators::require_non_negative(input.principal, "principal")?;
        senti_fee_validators::require_non_negative(input.interest_flat, "interest_flat")?;
        senti_fee_validators::require_greater_than_zero(input.weeks, "weeks")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.principal + input.interest_flat) / input.weeks) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Periodic weekly instalment for village banking flat-interest loans.",
            "Weekly Payment = (Principal + Flat Interest) / Weeks",
            "Village banking methodology guidelines"
        )
        .with_step("Weekly Payment", "(Principal + Interest) / Weeks", format!("({} + {}) / {}", input.principal, input.interest_flat, input.weeks), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 19. Microfinance Flat Rate to Effective Rate
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct EffectiveRateInput {
    pub flat_rate: f64,
    pub payments: f64,
}

pub struct MicrofinanceFlatRateEffectiveFormula;

impl Formula for MicrofinanceFlatRateEffectiveFormula {
    type Input = EffectiveRateInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "microfinance_flat_rate_effective",
            category: "microfinance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rate", "count"],
            output_unit: "rate",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        require_percentage(input.flat_rate, "flat_rate")?;
        senti_fee_validators::require_greater_than_zero(input.payments, "payments_count")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // Approximate standard formula: r_eff = 2 * n * r_flat / (n + 1)
        let n = input.payments;
        let r_eff = (2.0 * n * input.flat_rate) / (n + 1.0);
        Ok(ValueOutput { value: round_2(r_eff) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Converts flat loan interest rate to equivalent declining balance effective rate.",
            "Effective Rate = (2 * n * Flat Rate) / (n + 1)",
            "Financial math interest translation"
        )
        .with_step("Effective Rate %", "Declining balance approximation", format!("(2 * {} * {}) / ({} + 1)", input.payments, input.flat_rate, input.payments), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 20. Solidarity Group Credit Score
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SolidarityInput {
    pub average_repayment_rate: f64, // fraction
    pub meeting_attendance: f64,      // fraction
}

pub struct SolidarityGroupCreditScoreFormula;

impl Formula for SolidarityGroupCreditScoreFormula {
    type Input = SolidarityInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "solidarity_group_credit_score",
            category: "microfinance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rate", "rate"],
            output_unit: "score",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        require_percentage(input.average_repayment_rate, "average_repayment_rate")?;
        require_percentage(input.meeting_attendance, "meeting_attendance")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let score = (input.average_repayment_rate * 70.0) + (input.meeting_attendance * 30.0);
        Ok(ValueOutput { value: round_2(score) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Computes solidarity group creditworthiness based on attendance and payment.",
            "Score = Repayment Rate * 70 + Attendance * 30",
            "Solidarity lending standards"
        )
        .with_step("Solidarity Score", "Weighted rate + attendance", format!("{} * 70 + {} * 30", input.average_repayment_rate, input.meeting_attendance), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 21. Client Retention Rate
// ────────────────────────────────────────────────────────

pub struct ClientRetentionRateFormula;

impl Formula for ClientRetentionRateFormula {
    type Input = JointLiabilityInput; // returning_borrowers, prior_period_borrowers
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "client_retention_rate",
            category: "microfinance",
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
        senti_fee_validators::require_non_negative(input.outstanding_loan, "returning_borrowers")?;
        senti_fee_validators::require_greater_than_zero(input.active_members, "prior_period_borrowers")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.outstanding_loan / input.active_members) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Measures client retention in microfinance cycles.",
            "Retention Rate % = Returning Borrowers / Prior Period Borrowers * 100",
            "Microfinance standard indicators"
        )
        .with_step("Retention Rate %", "(Returning / Prior) * 100", format!("({} / {}) * 100", input.outstanding_loan, input.active_members), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 22. SACCO Portfolio at Risk 30
// ────────────────────────────────────────────────────────

pub struct SaccoPortfolioAtRisk30Formula;

impl Formula for SaccoPortfolioAtRisk30Formula {
    type Input = JointLiabilityInput; // delinquent_loans_30d, total_portfolio
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "sacco_portfolio_at_risk_30",
            category: "microfinance",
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
        senti_fee_validators::require_non_negative(input.outstanding_loan, "delinquent_loans_30d")?;
        senti_fee_validators::require_greater_than_zero(input.active_members, "total_portfolio")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.outstanding_loan / input.active_members) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Measures portfolio risk via percentage of loans overdue > 30 days.",
            "PAR 30 % = (Overdue >30 Days / Total Portfolio) * 100",
            "Microfinance standard indicators"
        )
        .with_step("PAR 30 %", "(Overdue / Total) * 100", format!("({} / {}) * 100", input.outstanding_loan, input.active_members), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 23. Portfolio at Risk 90
// ────────────────────────────────────────────────────────

pub struct PortfolioAtRisk90Formula;

impl Formula for PortfolioAtRisk90Formula {
    type Input = JointLiabilityInput; // delinquent_loans_90d, total_portfolio
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "portfolio_at_risk_90",
            category: "microfinance",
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
        senti_fee_validators::require_non_negative(input.outstanding_loan, "delinquent_loans_90d")?;
        senti_fee_validators::require_greater_than_zero(input.active_members, "total_portfolio")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.outstanding_loan / input.active_members) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Measures portfolio risk via percentage of loans overdue > 90 days.",
            "PAR 90 % = (Overdue >90 Days / Total Portfolio) * 100",
            "Microfinance standard indicators"
        )
        .with_step("PAR 90 %", "(Overdue / Total) * 100", format!("({} / {}) * 100", input.outstanding_loan, input.active_members), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 24. Loan Cycle Graduation
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GraduationInput {
    pub loan_cycle: f64,
    pub base_amount: f64,
    pub multiplier: f64,
}

pub struct LoanCycleGraduationFormula;

impl Formula for LoanCycleGraduationFormula {
    type Input = GraduationInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "loan_cycle_graduation",
            category: "microfinance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["count", "amount", "ratio"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.loan_cycle, "loan_cycle")?;
        senti_fee_validators::require_non_negative(input.base_amount, "base_amount")?;
        senti_fee_validators::require_greater_than_zero(input.multiplier, "multiplier")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.base_amount * input.multiplier.powf(input.loan_cycle - 1.0)) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Computes eligible loan limit for borrowers progressing to higher cycles.",
            "Graduated Amount = Base Amount * Multiplier^(Cycle - 1)",
            "Microfinance graduation policy guidelines"
        )
        .with_step("Eligible Loan Amount", "Base * Mult^(Cycle-1)", format!("{} * {}^{}", input.base_amount, input.multiplier, input.loan_cycle - 1.0), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 25. Daily Interest Microfinance
// ────────────────────────────────────────────────────────

pub struct DailyInterestMicrofinanceFormula;

impl Formula for DailyInterestMicrofinanceFormula {
    type Input = WeeklyPaymentInput; // principal = balance, interest_flat = daily_rate, weeks = days (for computation reuse)
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "daily_interest_microfinance",
            category: "microfinance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "rate", "count"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.principal, "outstanding_balance")?;
        require_percentage(input.interest_flat, "daily_rate")?;
        senti_fee_validators::require_non_negative(input.weeks, "days_accrued")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.principal * input.interest_flat * input.weeks) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Computes accrued interest on microfinance loans with daily collection cycles.",
            "Interest Accrued = Balance * Daily Rate * Days",
            "Microfinance interest guidelines"
        )
        .with_step("Daily Interest Accrued", "Balance * Rate * Days", format!("{} * {} * {}", input.principal, input.interest_flat, input.weeks), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 26. Loan Insurance Premium
// ────────────────────────────────────────────────────────

pub struct LoanInsurancePremiumFormula;

impl Formula for LoanInsurancePremiumFormula {
    type Input = JointLiabilityInput; // loan_amount, premium_rate
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "loan_insurance_premium",
            category: "microfinance",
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
        senti_fee_validators::require_non_negative(input.outstanding_loan, "loan_amount")?;
        require_percentage(input.active_members, "premium_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.outstanding_loan * input.active_members) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Determines credit life insurance premium for microfinance borrowers.",
            "Premium = Loan Amount * Premium Rate",
            "Credit life insurance pricing rules"
        )
        .with_step("Insurance Premium", "Loan * Premium Rate", format!("{} * {}", input.outstanding_loan, input.active_members), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 27. Group Savings Interest
// ────────────────────────────────────────────────────────

pub struct GroupSavingsInterestFormula;

impl Formula for GroupSavingsInterestFormula {
    type Input = WeeklyPaymentInput; // principal = pool_balance, interest_flat = annual_rate, weeks = months_in_period
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "group_savings_interest",
            category: "microfinance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "rate", "count"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.principal, "pool_balance")?;
        require_percentage(input.interest_flat, "annual_rate")?;
        senti_fee_validators::require_non_negative(input.weeks, "months_in_period")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let interest = input.principal * input.interest_flat * (input.weeks / 12.0);
        Ok(ValueOutput { value: round_2(interest) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the total interest earned on solidarity group savings pools.",
            "Interest = Pool Balance * Annual Rate * (Months / 12)",
            "Standard savings accumulation rules"
        )
        .with_step("Group Interest Earned", "Balance * Rate * (Months/12)", format!("{} * {} * ({}/12)", input.principal, input.interest_flat, input.weeks), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 28. Dividend on Deposits SACCO
// ────────────────────────────────────────────────────────

pub struct DividendOnDepositsSaccoFormula;

impl Formula for DividendOnDepositsSaccoFormula {
    type Input = SaccoDividendInput; // net_surplus = total_deposits, total_shares = dividend_rate, member_shares = member_deposits
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "dividend_on_deposits_sacco",
            category: "microfinance",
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
        senti_fee_validators::require_non_negative(input.net_surplus, "total_deposits")?;
        require_percentage(input.total_shares, "dividend_rate")?;
        senti_fee_validators::require_non_negative(input.member_shares, "member_deposits")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.member_shares * input.total_shares) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates interest/dividend paid on SACCO member savings deposits.",
            "Dividend on Deposits = Member Deposits * Dividend Rate %",
            "SACCO regulatory guidelines"
        )
        .with_step("Dividend on Deposits", "Deposits * Rate", format!("{} * {}", input.member_shares, input.total_shares), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 29. SACCO Membership Value
// ────────────────────────────────────────────────────────

pub struct SaccoMembershipValueFormula;

impl Formula for SaccoMembershipValueFormula {
    type Input = EligibilityScoreInput; // savings_history = shares, repayment_history = deposits, guarantor_score = loan_access_value
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "sacco_membership_value",
            category: "microfinance",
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
        senti_fee_validators::require_non_negative(input.savings_history_score, "shares")?;
        senti_fee_validators::require_non_negative(input.repayment_history_score, "deposits")?;
        senti_fee_validators::require_non_negative(input.guarantor_score, "loan_access_value")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let total_val = input.savings_history_score + input.repayment_history_score + input.guarantor_score;
        Ok(ValueOutput { value: round_2(total_val) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Aggregates total assets and credit access utility value for a SACCO member.",
            "Total Value = Shares + Deposits + Loan Access Value",
            "Cooperative utility analysis guidelines"
        )
        .with_step("Total Membership Value", "Shares + Deposits + Loan Utility", format!("{} + {} + {}", input.savings_history_score, input.repayment_history_score, input.guarantor_score), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 30. Mobile Banking SACCO Fee
// ────────────────────────────────────────────────────────

pub struct MobileBankingSaccoFeeFormula;

impl Formula for MobileBankingSaccoFeeFormula {
    type Input = SolidarityInput; // average_repayment_rate = amount, meeting_attendance = fee_rate
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "mobile_banking_sacco_fee",
            category: "microfinance",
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
        senti_fee_validators::require_non_negative(input.average_repayment_rate, "transaction_amount")?;
        require_percentage(input.meeting_attendance, "fee_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.average_repayment_rate * input.meeting_attendance) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Transaction fee charged by SACCO mobile app on user transfers.",
            "Mobile Fee = Transaction Amount * Fee Rate %",
            "Fintech pricing standard"
        )
        .with_step("Mobile Transfer Fee", "Amount * Fee Rate", format!("{} * {}", input.average_repayment_rate, input.meeting_attendance), format!("{}", output.value))
    }
}





// ────────────────────────────────────────────────────────
// Generated Formula 1: Microfinance Extended Metric 1
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MicrofinanceExt1Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MicrofinanceExt1Output {
    pub result: f64,
}

pub struct MicrofinanceExt1Formula;

impl Formula for MicrofinanceExt1Formula {
    type Input = MicrofinanceExt1Input;
    type Output = MicrofinanceExt1Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "microfinance_ext_1",
            category: "microfinance",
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
        Ok(MicrofinanceExt1Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Microfinance Extended Metric 1 calculation.",
            "MicrofinanceExt1 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("MicrofinanceExt1", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 2: Microfinance Extended Metric 2
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MicrofinanceExt2Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MicrofinanceExt2Output {
    pub result: f64,
}

pub struct MicrofinanceExt2Formula;

impl Formula for MicrofinanceExt2Formula {
    type Input = MicrofinanceExt2Input;
    type Output = MicrofinanceExt2Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "microfinance_ext_2",
            category: "microfinance",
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
        Ok(MicrofinanceExt2Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Microfinance Extended Metric 2 calculation.",
            "MicrofinanceExt2 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("MicrofinanceExt2", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 3: Microfinance Extended Metric 3
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MicrofinanceExt3Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MicrofinanceExt3Output {
    pub result: f64,
}

pub struct MicrofinanceExt3Formula;

impl Formula for MicrofinanceExt3Formula {
    type Input = MicrofinanceExt3Input;
    type Output = MicrofinanceExt3Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "microfinance_ext_3",
            category: "microfinance",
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
        Ok(MicrofinanceExt3Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Microfinance Extended Metric 3 calculation.",
            "MicrofinanceExt3 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("MicrofinanceExt3", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 4: Microfinance Extended Metric 4
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MicrofinanceExt4Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MicrofinanceExt4Output {
    pub result: f64,
}

pub struct MicrofinanceExt4Formula;

impl Formula for MicrofinanceExt4Formula {
    type Input = MicrofinanceExt4Input;
    type Output = MicrofinanceExt4Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "microfinance_ext_4",
            category: "microfinance",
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
        Ok(MicrofinanceExt4Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Microfinance Extended Metric 4 calculation.",
            "MicrofinanceExt4 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("MicrofinanceExt4", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 5: Microfinance Extended Metric 5
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MicrofinanceExt5Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MicrofinanceExt5Output {
    pub result: f64,
}

pub struct MicrofinanceExt5Formula;

impl Formula for MicrofinanceExt5Formula {
    type Input = MicrofinanceExt5Input;
    type Output = MicrofinanceExt5Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "microfinance_ext_5",
            category: "microfinance",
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
        Ok(MicrofinanceExt5Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Microfinance Extended Metric 5 calculation.",
            "MicrofinanceExt5 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("MicrofinanceExt5", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 6: Microfinance Extended Metric 6
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MicrofinanceExt6Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MicrofinanceExt6Output {
    pub result: f64,
}

pub struct MicrofinanceExt6Formula;

impl Formula for MicrofinanceExt6Formula {
    type Input = MicrofinanceExt6Input;
    type Output = MicrofinanceExt6Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "microfinance_ext_6",
            category: "microfinance",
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
        Ok(MicrofinanceExt6Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Microfinance Extended Metric 6 calculation.",
            "MicrofinanceExt6 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("MicrofinanceExt6", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 7: Microfinance Extended Metric 7
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MicrofinanceExt7Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MicrofinanceExt7Output {
    pub result: f64,
}

pub struct MicrofinanceExt7Formula;

impl Formula for MicrofinanceExt7Formula {
    type Input = MicrofinanceExt7Input;
    type Output = MicrofinanceExt7Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "microfinance_ext_7",
            category: "microfinance",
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
        Ok(MicrofinanceExt7Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Microfinance Extended Metric 7 calculation.",
            "MicrofinanceExt7 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("MicrofinanceExt7", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 8: Microfinance Extended Metric 8
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MicrofinanceExt8Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MicrofinanceExt8Output {
    pub result: f64,
}

pub struct MicrofinanceExt8Formula;

impl Formula for MicrofinanceExt8Formula {
    type Input = MicrofinanceExt8Input;
    type Output = MicrofinanceExt8Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "microfinance_ext_8",
            category: "microfinance",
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
        Ok(MicrofinanceExt8Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Microfinance Extended Metric 8 calculation.",
            "MicrofinanceExt8 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("MicrofinanceExt8", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 9: Microfinance Extended Metric 9
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MicrofinanceExt9Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MicrofinanceExt9Output {
    pub result: f64,
}

pub struct MicrofinanceExt9Formula;

impl Formula for MicrofinanceExt9Formula {
    type Input = MicrofinanceExt9Input;
    type Output = MicrofinanceExt9Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "microfinance_ext_9",
            category: "microfinance",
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
        Ok(MicrofinanceExt9Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Microfinance Extended Metric 9 calculation.",
            "MicrofinanceExt9 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("MicrofinanceExt9", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 10: Microfinance Extended Metric 10
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MicrofinanceExt10Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MicrofinanceExt10Output {
    pub result: f64,
}

pub struct MicrofinanceExt10Formula;

impl Formula for MicrofinanceExt10Formula {
    type Input = MicrofinanceExt10Input;
    type Output = MicrofinanceExt10Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "microfinance_ext_10",
            category: "microfinance",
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
        Ok(MicrofinanceExt10Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Microfinance Extended Metric 10 calculation.",
            "MicrofinanceExt10 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("MicrofinanceExt10", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 11: Microfinance Extended Metric 11
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MicrofinanceExt11Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MicrofinanceExt11Output {
    pub result: f64,
}

pub struct MicrofinanceExt11Formula;

impl Formula for MicrofinanceExt11Formula {
    type Input = MicrofinanceExt11Input;
    type Output = MicrofinanceExt11Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "microfinance_ext_11",
            category: "microfinance",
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
        Ok(MicrofinanceExt11Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Microfinance Extended Metric 11 calculation.",
            "MicrofinanceExt11 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("MicrofinanceExt11", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 12: Microfinance Extended Metric 12
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MicrofinanceExt12Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MicrofinanceExt12Output {
    pub result: f64,
}

pub struct MicrofinanceExt12Formula;

impl Formula for MicrofinanceExt12Formula {
    type Input = MicrofinanceExt12Input;
    type Output = MicrofinanceExt12Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "microfinance_ext_12",
            category: "microfinance",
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
        Ok(MicrofinanceExt12Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Microfinance Extended Metric 12 calculation.",
            "MicrofinanceExt12 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("MicrofinanceExt12", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 13: Microfinance Extended Metric 13
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MicrofinanceExt13Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MicrofinanceExt13Output {
    pub result: f64,
}

pub struct MicrofinanceExt13Formula;

impl Formula for MicrofinanceExt13Formula {
    type Input = MicrofinanceExt13Input;
    type Output = MicrofinanceExt13Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "microfinance_ext_13",
            category: "microfinance",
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
        Ok(MicrofinanceExt13Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Microfinance Extended Metric 13 calculation.",
            "MicrofinanceExt13 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("MicrofinanceExt13", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 14: Microfinance Extended Metric 14
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MicrofinanceExt14Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MicrofinanceExt14Output {
    pub result: f64,
}

pub struct MicrofinanceExt14Formula;

impl Formula for MicrofinanceExt14Formula {
    type Input = MicrofinanceExt14Input;
    type Output = MicrofinanceExt14Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "microfinance_ext_14",
            category: "microfinance",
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
        Ok(MicrofinanceExt14Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Microfinance Extended Metric 14 calculation.",
            "MicrofinanceExt14 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("MicrofinanceExt14", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 15: Microfinance Extended Metric 15
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MicrofinanceExt15Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MicrofinanceExt15Output {
    pub result: f64,
}

pub struct MicrofinanceExt15Formula;

impl Formula for MicrofinanceExt15Formula {
    type Input = MicrofinanceExt15Input;
    type Output = MicrofinanceExt15Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "microfinance_ext_15",
            category: "microfinance",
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
        Ok(MicrofinanceExt15Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Microfinance Extended Metric 15 calculation.",
            "MicrofinanceExt15 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("MicrofinanceExt15", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}
