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
