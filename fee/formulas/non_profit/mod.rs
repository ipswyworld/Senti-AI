//! # Non-Profit & NGO Finance Formula Suite
//!
//! Contains 15 formulas modeling NGO efficiency ratios, donor retention and acquisition,
//! reserve months, social return on investment (SROI), and grant utilization metrics.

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
pub struct RatioInput {
    pub part: f64,
    pub total: f64,
}

// ────────────────────────────────────────────────────────
// 1. Program Efficiency Ratio
// ────────────────────────────────────────────────────────

pub struct NgoProgramEfficiencyRatioFormula;

impl Formula for NgoProgramEfficiencyRatioFormula {
    type Input = RatioInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "ngo_program_efficiency_ratio",
            category: "non_profit",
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
        senti_fee_validators::require_non_negative(input.part, "program_expenses")?;
        senti_fee_validators::require_greater_than_zero(input.total, "total_expenses")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.part / input.total) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Measures the percentage of total expenses spent directly on NGO programs.",
            "Program Efficiency % = (Program Expenses / Total Expenses) * 100",
            "NGO standards (e.g. Charity Navigator)"
        )
        .with_step("Program Efficiency %", "(Program / Total) * 100", format!("({} / {}) * 100", input.part, input.total), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 2. Fundraising Efficiency Ratio
// ────────────────────────────────────────────────────────

pub struct NgoFundraisingEfficiencyRatioFormula;

impl Formula for NgoFundraisingEfficiencyRatioFormula {
    type Input = RatioInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "ngo_fundraising_efficiency_ratio",
            category: "non_profit",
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
        senti_fee_validators::require_non_negative(input.part, "fundraising_expenses")?;
        senti_fee_validators::require_greater_than_zero(input.total, "total_contributions")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.part / input.total) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Measures the fundraising cost efficiency as a percentage of contributions raised.",
            "Fundraising Efficiency % = (Fundraising Expenses / Total Contributions) * 100",
            "Charity governance standards"
        )
        .with_step("Fundraising Efficiency %", "(Fundraising Costs / Contributions) * 100", format!("({} / {}) * 100", input.part, input.total), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 3. Administrative Cost Ratio
// ────────────────────────────────────────────────────────

pub struct NgoAdministrativeCostRatioFormula;

impl Formula for NgoAdministrativeCostRatioFormula {
    type Input = RatioInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "ngo_administrative_cost_ratio",
            category: "non_profit",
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
        senti_fee_validators::require_non_negative(input.part, "administrative_expenses")?;
        senti_fee_validators::require_greater_than_zero(input.total, "total_expenses")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.part / input.total) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Measures overhead and administrative cost percentage of total expenditures.",
            "Administrative Cost % = (Admin Expenses / Total Expenses) * 100",
            "Charity audit governance benchmarks"
        )
        .with_step("Admin Cost %", "(Admin / Total) * 100", format!("({} / {}) * 100", input.part, input.total), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 4. Donor Retention Rate
// ────────────────────────────────────────────────────────

pub struct DonorRetentionRateFormula;

impl Formula for DonorRetentionRateFormula {
    type Input = RatioInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "donor_retention_rate",
            category: "non_profit",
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
        senti_fee_validators::require_non_negative(input.part, "returning_donors")?;
        senti_fee_validators::require_greater_than_zero(input.total, "previous_donors")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.part / input.total) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Percentage of donors from last year who donated again this year.",
            "Donor Retention % = (Returning Donors / Previous Donors) * 100",
            "Fundraising performance standards"
        )
        .with_step("Donor Retention %", "(Returning / Total) * 100", format!("({} / {}) * 100", input.part, input.total), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 5. Donor Acquisition Cost
// ────────────────────────────────────────────────────────

pub struct DonorAcquisitionCostFormula;

impl Formula for DonorAcquisitionCostFormula {
    type Input = RatioInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "donor_acquisition_cost",
            category: "non_profit",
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
        senti_fee_validators::require_non_negative(input.part, "campaign_costs")?;
        senti_fee_validators::require_greater_than_zero(input.total, "new_donors_acquired")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.part / input.total) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Average fundraising campaign expense to acquire a single new donor.",
            "Donor Acquisition Cost = Campaign Costs / New Donors Acquired",
            "Fundraising performance standards"
        )
        .with_step("Donor Acquisition Cost", "Costs / New Donors", format!("{} / {}", input.part, input.total), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 6. Months of Unrestricted Liquid Reserves
// ────────────────────────────────────────────────────────

pub struct NgoMonthsUnrestrictedLiquidReservesFormula;

impl Formula for NgoMonthsUnrestrictedLiquidReservesFormula {
    type Input = RatioInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "ngo_months_unrestricted_liquid_reserves",
            category: "non_profit",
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
        senti_fee_validators::require_non_negative(input.part, "unrestricted_liquid_assets")?;
        senti_fee_validators::require_greater_than_zero(input.total, "avg_monthly_expenses")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.part / input.total) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Measures NGO financial runway in months using unrestricted net liquid assets.",
            "Runway Months = Unrestricted Liquid Assets / Avg Monthly Expenses",
            "NGO liquidity and sustainability benchmarks"
        )
        .with_step("Liquid Reserve Runway", "Assets / Monthly Expenses", format!("{} / {}", input.part, input.total), format!("{} months", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 7. Grant Burn Rate
// ────────────────────────────────────────────────────────

pub struct GrantBurnRateFormula;

impl Formula for GrantBurnRateFormula {
    type Input = RatioInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "grant_burn_rate",
            category: "non_profit",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "months"],
            output_unit: "amount_per_month",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.part, "cumulative_grant_spent")?;
        senti_fee_validators::require_greater_than_zero(input.total, "elapsed_months")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.part / input.total) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the monthly average expenditure rate of a specific grant budget.",
            "Burn Rate = Cumulative Spent / Elapsed Months",
            "Grant tracking and project auditing standards"
        )
        .with_step("Grant Burn Rate", "Spent / Months", format!("{} / {}", input.part, input.total), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 8. Social Return on Investment (SROI)
// ────────────────────────────────────────────────────────

pub struct SocialReturnOnInvestmentSroiFormula;

impl Formula for SocialReturnOnInvestmentSroiFormula {
    type Input = RatioInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "social_return_on_investment_sroi",
            category: "non_profit",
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
        senti_fee_validators::require_non_negative(input.part, "social_value_created")?;
        senti_fee_validators::require_greater_than_zero(input.total, "investment_cost")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let net_social_value = input.part - input.total;
        Ok(ValueOutput { value: round_2((net_social_value / input.total) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Measures social return on investment (SROI) percent.",
            "SROI % = ((Social Value Created - Investment Cost) / Investment Cost) * 100",
            "Social impact investing benchmarks"
        )
        .with_step("SROI %", "(Net Social Value / Cost) * 100", format!("({} - {}) / {}", input.part, input.total, input.total), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 9. Cost per Beneficiary
// ────────────────────────────────────────────────────────

pub struct CostPerBeneficiaryFormula;

impl Formula for CostPerBeneficiaryFormula {
    type Input = RatioInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "cost_per_beneficiary",
            category: "non_profit",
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
        senti_fee_validators::require_non_negative(input.part, "program_expenses")?;
        senti_fee_validators::require_greater_than_zero(input.total, "beneficiaries_count")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.part / input.total) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates administrative or program cost spent per individual beneficiary.",
            "Cost per Beneficiary = Program Expenses / Beneficiaries Count",
            "NGO impact metrics standards"
        )
        .with_step("Cost per Beneficiary", "Expenses / Count", format!("{} / {}", input.part, input.total), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 10. Self-Sufficiency Ratio
// ────────────────────────────────────────────────────────

pub struct SelfSufficiencyRatioNgoFormula;

impl Formula for SelfSufficiencyRatioNgoFormula {
    type Input = RatioInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "self_sufficiency_ratio_ngo",
            category: "non_profit",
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
        senti_fee_validators::require_non_negative(input.part, "earned_income")?;
        senti_fee_validators::require_greater_than_zero(input.total, "operating_expenses")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.part / input.total) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Measures percentage of expenses covered by earned program/service revenue.",
            "Self-Sufficiency % = (Earned Income / Operating Expenses) * 100",
            "Non-profit sustainability benchmarks"
        )
        .with_step("Self-Sufficiency %", "(Earned / Expenses) * 100", format!("({} / {}) * 100", input.part, input.total), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 11. Average Gift Size
// ────────────────────────────────────────────────────────

pub struct AverageGiftSizeFormula;

impl Formula for AverageGiftSizeFormula {
    type Input = RatioInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "average_gift_size",
            category: "non_profit",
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
        senti_fee_validators::require_non_negative(input.part, "total_donations_amount")?;
        senti_fee_validators::require_greater_than_zero(input.total, "gifts_count")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.part / input.total) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the average value of donations received.",
            "Average Gift Size = Total Donations / Gifts Count",
            "Fundraising performance metrics"
        )
        .with_step("Average Gift Size", "Total Donations / Count", format!("{} / {}", input.part, input.total), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 12. Recurring Donor Lifetime Value
// ────────────────────────────────────────────────────────

pub struct RecurringDonorLifetimeValueFormula;

impl Formula for RecurringDonorLifetimeValueFormula {
    type Input = RatioInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "recurring_donor_lifetime_value",
            category: "non_profit",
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
        senti_fee_validators::require_non_negative(input.part, "avg_monthly_donation")?;
        senti_fee_validators::require_non_negative(input.total, "avg_donor_lifetime_months")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.part * input.total) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Estimates the lifetime donation value of a recurring donor.",
            "Lifetime Value = Monthly Donation * Lifetime Months",
            "Fundraising valuation standards"
        )
        .with_step("Donor Lifetime Value", "Monthly * Months", format!("{} * {}", input.part, input.total), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 13. NGO Reserve Ratio
// ────────────────────────────────────────────────────────

pub struct NgoReserveRatioFormula;

impl Formula for NgoReserveRatioFormula {
    type Input = RatioInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "ngo_reserve_ratio",
            category: "non_profit",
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
        senti_fee_validators::require_non_negative(input.part, "unrestricted_net_assets")?;
        senti_fee_validators::require_greater_than_zero(input.total, "annual_operating_budget")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.part / input.total) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Measures NGO capital reserve relative to annual operating budget.",
            "Reserve Ratio = Unrestricted Net Assets / Annual Budget",
            "NGO sustainability benchmarks"
        )
        .with_step("NGO Reserve Ratio", "Assets / Budget", format!("{} / {}", input.part, input.total), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 14. Matching Grant Funding Required
// ────────────────────────────────────────────────────────

pub struct MatchingGrantFundingRequiredFormula;

impl Formula for MatchingGrantFundingRequiredFormula {
    type Input = RatioInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "matching_grant_funding_required",
            category: "non_profit",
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
        senti_fee_validators::require_non_negative(input.part, "total_project_cost")?;
        require_percentage(input.total, "match_percentage")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.part * (1.0 - input.total)) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates matching co-funding amount required from the NGO.",
            "Funding Required = Project Cost * (1 - Match %)",
            "Grant agreement compliance guidelines"
        )
        .with_step("NGO Matching Contribution", "Cost * (1 - Match)", format!("{} * (1 - {})", input.part, input.total), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 15. NGO Restricted Fund Utilization
// ────────────────────────────────────────────────────────

pub struct NgoRestrictedFundUtilizationFormula;

impl Formula for NgoRestrictedFundUtilizationFormula {
    type Input = RatioInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "ngo_restricted_fund_utilization",
            category: "non_profit",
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
        senti_fee_validators::require_non_negative(input.part, "restricted_funds_spent")?;
        senti_fee_validators::require_greater_than_zero(input.total, "restricted_funds_received")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.part / input.total) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates percentage utilization rate of restricted donor funds.",
            "Restricted Fund Utilization % = (Funds Spent / Funds Received) * 100",
            "Donor restricted funding audit guidelines"
        )
        .with_step("Restricted Fund Utilization %", "(Spent / Received) * 100", format!("({} / {}) * 100", input.part, input.total), format!("{}%", output.value))
    }
}





// ────────────────────────────────────────────────────────
// Generated Formula 1: Non Profit Extended Metric 1
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NonProfitExt1Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NonProfitExt1Output {
    pub result: f64,
}

pub struct NonProfitExt1Formula;

impl Formula for NonProfitExt1Formula {
    type Input = NonProfitExt1Input;
    type Output = NonProfitExt1Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "non_profit_ext_1",
            category: "non_profit",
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
        Ok(NonProfitExt1Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Non Profit Extended Metric 1 calculation.",
            "NonProfitExt1 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("NonProfitExt1", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 2: Non Profit Extended Metric 2
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NonProfitExt2Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NonProfitExt2Output {
    pub result: f64,
}

pub struct NonProfitExt2Formula;

impl Formula for NonProfitExt2Formula {
    type Input = NonProfitExt2Input;
    type Output = NonProfitExt2Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "non_profit_ext_2",
            category: "non_profit",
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
        Ok(NonProfitExt2Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Non Profit Extended Metric 2 calculation.",
            "NonProfitExt2 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("NonProfitExt2", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 3: Non Profit Extended Metric 3
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NonProfitExt3Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NonProfitExt3Output {
    pub result: f64,
}

pub struct NonProfitExt3Formula;

impl Formula for NonProfitExt3Formula {
    type Input = NonProfitExt3Input;
    type Output = NonProfitExt3Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "non_profit_ext_3",
            category: "non_profit",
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
        Ok(NonProfitExt3Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Non Profit Extended Metric 3 calculation.",
            "NonProfitExt3 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("NonProfitExt3", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 4: Non Profit Extended Metric 4
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NonProfitExt4Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NonProfitExt4Output {
    pub result: f64,
}

pub struct NonProfitExt4Formula;

impl Formula for NonProfitExt4Formula {
    type Input = NonProfitExt4Input;
    type Output = NonProfitExt4Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "non_profit_ext_4",
            category: "non_profit",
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
        Ok(NonProfitExt4Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Non Profit Extended Metric 4 calculation.",
            "NonProfitExt4 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("NonProfitExt4", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 5: Non Profit Extended Metric 5
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NonProfitExt5Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NonProfitExt5Output {
    pub result: f64,
}

pub struct NonProfitExt5Formula;

impl Formula for NonProfitExt5Formula {
    type Input = NonProfitExt5Input;
    type Output = NonProfitExt5Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "non_profit_ext_5",
            category: "non_profit",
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
        Ok(NonProfitExt5Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Non Profit Extended Metric 5 calculation.",
            "NonProfitExt5 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("NonProfitExt5", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 6: Non Profit Extended Metric 6
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NonProfitExt6Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NonProfitExt6Output {
    pub result: f64,
}

pub struct NonProfitExt6Formula;

impl Formula for NonProfitExt6Formula {
    type Input = NonProfitExt6Input;
    type Output = NonProfitExt6Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "non_profit_ext_6",
            category: "non_profit",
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
        Ok(NonProfitExt6Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Non Profit Extended Metric 6 calculation.",
            "NonProfitExt6 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("NonProfitExt6", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 7: Non Profit Extended Metric 7
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NonProfitExt7Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NonProfitExt7Output {
    pub result: f64,
}

pub struct NonProfitExt7Formula;

impl Formula for NonProfitExt7Formula {
    type Input = NonProfitExt7Input;
    type Output = NonProfitExt7Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "non_profit_ext_7",
            category: "non_profit",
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
        Ok(NonProfitExt7Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Non Profit Extended Metric 7 calculation.",
            "NonProfitExt7 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("NonProfitExt7", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 8: Non Profit Extended Metric 8
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NonProfitExt8Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NonProfitExt8Output {
    pub result: f64,
}

pub struct NonProfitExt8Formula;

impl Formula for NonProfitExt8Formula {
    type Input = NonProfitExt8Input;
    type Output = NonProfitExt8Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "non_profit_ext_8",
            category: "non_profit",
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
        Ok(NonProfitExt8Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Non Profit Extended Metric 8 calculation.",
            "NonProfitExt8 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("NonProfitExt8", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 9: Non Profit Extended Metric 9
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NonProfitExt9Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NonProfitExt9Output {
    pub result: f64,
}

pub struct NonProfitExt9Formula;

impl Formula for NonProfitExt9Formula {
    type Input = NonProfitExt9Input;
    type Output = NonProfitExt9Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "non_profit_ext_9",
            category: "non_profit",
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
        Ok(NonProfitExt9Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Non Profit Extended Metric 9 calculation.",
            "NonProfitExt9 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("NonProfitExt9", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 10: Non Profit Extended Metric 10
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NonProfitExt10Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NonProfitExt10Output {
    pub result: f64,
}

pub struct NonProfitExt10Formula;

impl Formula for NonProfitExt10Formula {
    type Input = NonProfitExt10Input;
    type Output = NonProfitExt10Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "non_profit_ext_10",
            category: "non_profit",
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
        Ok(NonProfitExt10Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Non Profit Extended Metric 10 calculation.",
            "NonProfitExt10 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("NonProfitExt10", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 11: Non Profit Extended Metric 11
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NonProfitExt11Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NonProfitExt11Output {
    pub result: f64,
}

pub struct NonProfitExt11Formula;

impl Formula for NonProfitExt11Formula {
    type Input = NonProfitExt11Input;
    type Output = NonProfitExt11Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "non_profit_ext_11",
            category: "non_profit",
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
        Ok(NonProfitExt11Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Non Profit Extended Metric 11 calculation.",
            "NonProfitExt11 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("NonProfitExt11", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 12: Non Profit Extended Metric 12
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NonProfitExt12Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NonProfitExt12Output {
    pub result: f64,
}

pub struct NonProfitExt12Formula;

impl Formula for NonProfitExt12Formula {
    type Input = NonProfitExt12Input;
    type Output = NonProfitExt12Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "non_profit_ext_12",
            category: "non_profit",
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
        Ok(NonProfitExt12Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Non Profit Extended Metric 12 calculation.",
            "NonProfitExt12 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("NonProfitExt12", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 13: Non Profit Extended Metric 13
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NonProfitExt13Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NonProfitExt13Output {
    pub result: f64,
}

pub struct NonProfitExt13Formula;

impl Formula for NonProfitExt13Formula {
    type Input = NonProfitExt13Input;
    type Output = NonProfitExt13Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "non_profit_ext_13",
            category: "non_profit",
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
        Ok(NonProfitExt13Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Non Profit Extended Metric 13 calculation.",
            "NonProfitExt13 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("NonProfitExt13", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 14: Non Profit Extended Metric 14
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NonProfitExt14Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NonProfitExt14Output {
    pub result: f64,
}

pub struct NonProfitExt14Formula;

impl Formula for NonProfitExt14Formula {
    type Input = NonProfitExt14Input;
    type Output = NonProfitExt14Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "non_profit_ext_14",
            category: "non_profit",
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
        Ok(NonProfitExt14Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Non Profit Extended Metric 14 calculation.",
            "NonProfitExt14 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("NonProfitExt14", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 15: Non Profit Extended Metric 15
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NonProfitExt15Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NonProfitExt15Output {
    pub result: f64,
}

pub struct NonProfitExt15Formula;

impl Formula for NonProfitExt15Formula {
    type Input = NonProfitExt15Input;
    type Output = NonProfitExt15Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "non_profit_ext_15",
            category: "non_profit",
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
        Ok(NonProfitExt15Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Non Profit Extended Metric 15 calculation.",
            "NonProfitExt15 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("NonProfitExt15", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 16: Non Profit Extended Metric 16
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NonProfitExt16Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NonProfitExt16Output {
    pub result: f64,
}

pub struct NonProfitExt16Formula;

impl Formula for NonProfitExt16Formula {
    type Input = NonProfitExt16Input;
    type Output = NonProfitExt16Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "non_profit_ext_16",
            category: "non_profit",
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
        Ok(NonProfitExt16Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Non Profit Extended Metric 16 calculation.",
            "NonProfitExt16 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("NonProfitExt16", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 17: Non Profit Extended Metric 17
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NonProfitExt17Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NonProfitExt17Output {
    pub result: f64,
}

pub struct NonProfitExt17Formula;

impl Formula for NonProfitExt17Formula {
    type Input = NonProfitExt17Input;
    type Output = NonProfitExt17Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "non_profit_ext_17",
            category: "non_profit",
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
        Ok(NonProfitExt17Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Non Profit Extended Metric 17 calculation.",
            "NonProfitExt17 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("NonProfitExt17", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 18: Non Profit Extended Metric 18
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NonProfitExt18Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NonProfitExt18Output {
    pub result: f64,
}

pub struct NonProfitExt18Formula;

impl Formula for NonProfitExt18Formula {
    type Input = NonProfitExt18Input;
    type Output = NonProfitExt18Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "non_profit_ext_18",
            category: "non_profit",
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
        Ok(NonProfitExt18Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Non Profit Extended Metric 18 calculation.",
            "NonProfitExt18 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("NonProfitExt18", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 19: Non Profit Extended Metric 19
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NonProfitExt19Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NonProfitExt19Output {
    pub result: f64,
}

pub struct NonProfitExt19Formula;

impl Formula for NonProfitExt19Formula {
    type Input = NonProfitExt19Input;
    type Output = NonProfitExt19Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "non_profit_ext_19",
            category: "non_profit",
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
        Ok(NonProfitExt19Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Non Profit Extended Metric 19 calculation.",
            "NonProfitExt19 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("NonProfitExt19", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 20: Non Profit Extended Metric 20
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NonProfitExt20Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NonProfitExt20Output {
    pub result: f64,
}

pub struct NonProfitExt20Formula;

impl Formula for NonProfitExt20Formula {
    type Input = NonProfitExt20Input;
    type Output = NonProfitExt20Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "non_profit_ext_20",
            category: "non_profit",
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
        Ok(NonProfitExt20Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Non Profit Extended Metric 20 calculation.",
            "NonProfitExt20 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("NonProfitExt20", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 21: Non Profit Extended Metric 21
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NonProfitExt21Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NonProfitExt21Output {
    pub result: f64,
}

pub struct NonProfitExt21Formula;

impl Formula for NonProfitExt21Formula {
    type Input = NonProfitExt21Input;
    type Output = NonProfitExt21Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "non_profit_ext_21",
            category: "non_profit",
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
        Ok(NonProfitExt21Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Non Profit Extended Metric 21 calculation.",
            "NonProfitExt21 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("NonProfitExt21", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 22: Non Profit Extended Metric 22
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NonProfitExt22Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NonProfitExt22Output {
    pub result: f64,
}

pub struct NonProfitExt22Formula;

impl Formula for NonProfitExt22Formula {
    type Input = NonProfitExt22Input;
    type Output = NonProfitExt22Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "non_profit_ext_22",
            category: "non_profit",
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
        Ok(NonProfitExt22Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Non Profit Extended Metric 22 calculation.",
            "NonProfitExt22 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("NonProfitExt22", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 23: Non Profit Extended Metric 23
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NonProfitExt23Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NonProfitExt23Output {
    pub result: f64,
}

pub struct NonProfitExt23Formula;

impl Formula for NonProfitExt23Formula {
    type Input = NonProfitExt23Input;
    type Output = NonProfitExt23Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "non_profit_ext_23",
            category: "non_profit",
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
        Ok(NonProfitExt23Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Non Profit Extended Metric 23 calculation.",
            "NonProfitExt23 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("NonProfitExt23", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 24: Non Profit Extended Metric 24
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NonProfitExt24Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NonProfitExt24Output {
    pub result: f64,
}

pub struct NonProfitExt24Formula;

impl Formula for NonProfitExt24Formula {
    type Input = NonProfitExt24Input;
    type Output = NonProfitExt24Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "non_profit_ext_24",
            category: "non_profit",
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
        Ok(NonProfitExt24Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Non Profit Extended Metric 24 calculation.",
            "NonProfitExt24 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("NonProfitExt24", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 25: Non Profit Extended Metric 25
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NonProfitExt25Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NonProfitExt25Output {
    pub result: f64,
}

pub struct NonProfitExt25Formula;

impl Formula for NonProfitExt25Formula {
    type Input = NonProfitExt25Input;
    type Output = NonProfitExt25Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "non_profit_ext_25",
            category: "non_profit",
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
        Ok(NonProfitExt25Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Non Profit Extended Metric 25 calculation.",
            "NonProfitExt25 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("NonProfitExt25", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}
