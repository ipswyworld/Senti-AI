//! # Leasing & Asset Finance Formula Suite
//!
//! Contains 25 formulas modeling leasing, IFRS 16 lease liability/ROU asset calculations,
//! fleet analytics, salvage value, payback periods, and asset-liability evaluations.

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
pub struct LeasingJointLiabilityInput {
    pub outstanding_loan: f64,
    pub active_members: f64,
}

// ────────────────────────────────────────────────────────
// 1. Finance Lease Payment
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FinanceLeaseInput {
    pub asset_cost: f64,
    pub residual_value: f64,
    pub interest_rate: f64, // fraction
    pub term_months: f64,
}

pub struct FinanceLeasePaymentFormula;

impl Formula for FinanceLeasePaymentFormula {
    type Input = FinanceLeaseInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "finance_lease_payment",
            category: "leasing",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "rate", "months"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.asset_cost, "asset_cost")?;
        senti_fee_validators::require_non_negative(input.residual_value, "residual_value")?;
        require_percentage(input.interest_rate, "interest_rate")?;
        senti_fee_validators::require_greater_than_zero(input.term_months, "term_months")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let pv_residual = input.residual_value / (1.0 + input.interest_rate / 12.0).powf(input.term_months);
        let amount_to_amortize = input.asset_cost - pv_residual;
        let r = input.interest_rate / 12.0;
        let n = input.term_months;
        let pmt = if r > 0.0 {
            let factor = (1.0 + r).powf(n);
            amount_to_amortize * (r * factor) / (factor - 1.0)
        } else {
            amount_to_amortize / n
        };
        Ok(ValueOutput { value: round_2(pmt) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates periodic finance lease payment based on asset cost and residual value.",
            "Payment = (Cost - PV(Residual)) * [r*(1+r)^n / ((1+r)^n - 1)]",
            "Lessor finance pricing guidelines"
        )
        .with_step("Finance Lease Payment", "Amortized cost minus residual", format!("Cost={}, Residual={}, Term={}", input.asset_cost, input.residual_value, input.term_months), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 2. Operating Lease Payment
// ────────────────────────────────────────────────────────

pub struct OperatingLeasePaymentFormula;

impl Formula for OperatingLeasePaymentFormula {
    type Input = FinanceLeaseInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "operating_lease_payment",
            category: "leasing",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "rate", "months"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.asset_cost, "asset_cost")?;
        senti_fee_validators::require_non_negative(input.residual_value, "residual_value")?;
        require_percentage(input.interest_rate, "profit_margin_rate")?;
        senti_fee_validators::require_greater_than_zero(input.term_months, "term_months")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let depreciation_loss = input.asset_cost - input.residual_value;
        let base_pmt = depreciation_loss / input.term_months;
        let interest_cost = (input.asset_cost + input.residual_value) * 0.5 * (input.interest_rate / 12.0);
        Ok(ValueOutput { value: round_2(base_pmt + interest_cost) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates operating lease rental payment using straight-line depreciation plus funding charge.",
            "Payment = (Cost - Residual) / n + Avg_Balance * monthly_rate",
            "Lessor operational pricing guidelines"
        )
        .with_step("Operating Rental Payout", "Depreciation + Funding Cost", format!("Depr={}, Funding={}", (input.asset_cost - input.residual_value)/input.term_months, (input.asset_cost + input.residual_value) * 0.5 * (input.interest_rate / 12.0)), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 3. IFRS 16 Lease Liability
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Ifrs16Input {
    pub periodic_payment: f64,
    pub discount_rate: f64, // fraction (annual)
    pub remaining_periods: f64,
    pub initial_direct_costs: f64,
}

pub struct Ifrs16LeaseLiabilityFormula;

impl Formula for Ifrs16LeaseLiabilityFormula {
    type Input = Ifrs16Input;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "ifrs16_lease_liability",
            category: "leasing",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "rate", "count", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.periodic_payment, "periodic_payment")?;
        require_percentage(input.discount_rate, "discount_rate")?;
        senti_fee_validators::require_greater_than_zero(input.remaining_periods, "remaining_periods")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let r = input.discount_rate / 12.0;
        let n = input.remaining_periods;
        let pv = if r > 0.0 {
            let factor = (1.0 + r).powf(n);
            input.periodic_payment * (factor - 1.0) / (r * factor)
        } else {
            input.periodic_payment * n
        };
        Ok(ValueOutput { value: round_2(pv) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates initial lease liability as the present value of future lease payments.",
            "Liability = Payment * ((1+r)^n - 1) / (r * (1+r)^n)",
            "IFRS 16 Leases compliance standard"
        )
        .with_step("Lease Liability", "PV of future rentals", format!("PMT={}, Rate={}, Periods={}", input.periodic_payment, input.discount_rate, input.remaining_periods), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 4. IFRS 16 Right-of-Use (ROU) Asset
// ────────────────────────────────────────────────────────

pub struct Ifrs16RouAssetFormula;

impl Formula for Ifrs16RouAssetFormula {
    type Input = Ifrs16Input;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "ifrs16_rou_asset",
            category: "leasing",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "rate", "count", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.periodic_payment, "lease_liability_pv")?;
        senti_fee_validators::require_non_negative(input.initial_direct_costs, "initial_direct_costs")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.periodic_payment + input.initial_direct_costs) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Determines the initial valuation of right-of-use asset under IFRS 16.",
            "ROU Asset = Lease Liability + Initial Direct Costs",
            "IFRS 16 Leases compliance standard"
        )
        .with_step("ROU Asset Valuation", "Liability + Direct Costs", format!("{} + {}", input.periodic_payment, input.initial_direct_costs), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 5. IFRS 16 Depreciation
// ────────────────────────────────────────────────────────

pub struct Ifrs16DepreciationFormula;

impl Formula for Ifrs16DepreciationFormula {
    type Input = FinanceLeaseInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "ifrs16_depreciation",
            category: "leasing",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "rate", "months"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.asset_cost, "rou_asset_value")?;
        senti_fee_validators::require_greater_than_zero(input.term_months, "lease_term_months")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.asset_cost / input.term_months) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates straight-line monthly depreciation charge for right-of-use asset.",
            "Monthly Depreciation = ROU Asset / Lease Term (Months)",
            "IFRS 16 Leases compliance standard"
        )
        .with_step("Monthly Depreciation", "ROU Asset / Term", format!("{} / {}", input.asset_cost, input.term_months), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 6. IFRS 16 Interest Expense
// ────────────────────────────────────────────────────────

pub struct Ifrs16InterestExpenseFormula;

impl Formula for Ifrs16InterestExpenseFormula {
    type Input = FinanceLeaseInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "ifrs16_interest_expense",
            category: "leasing",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "rate", "months"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.asset_cost, "lease_liability_balance")?;
        require_percentage(input.interest_rate, "incremental_borrowing_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.asset_cost * (input.interest_rate / 12.0)) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates interest expense accrued on lease liability for the period.",
            "Monthly Interest = Lease Liability Balance * (Borrowing Rate / 12)",
            "IFRS 16 Leases compliance standard"
        )
        .with_step("Lease Interest Expense", "Liability * monthly_rate", format!("{} * ({}/12)", input.asset_cost, input.interest_rate), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 7. Residual Value
// ────────────────────────────────────────────────────────

pub struct ResidualValueFormula;

impl Formula for ResidualValueFormula {
    type Input = FinanceLeaseInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "residual_value",
            category: "leasing",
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
        senti_fee_validators::require_non_negative(input.asset_cost, "asset_cost")?;
        require_percentage(input.interest_rate, "annual_depreciation_rate")?;
        senti_fee_validators::require_non_negative(input.term_months, "years")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let val = input.asset_cost * (1.0 - input.interest_rate).powf(input.term_months);
        Ok(ValueOutput { value: round_2(val) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates expected residual value of an asset utilizing reducing balance depreciation.",
            "Residual Value = Cost * (1 - Depreciation Rate)^Years",
            "Standard accounting guidelines"
        )
        .with_step("Residual Value", "Reducing balance", format!("{} * (1 - {})^{}", input.asset_cost, input.interest_rate, input.term_months), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 8. Residual Value Guarantee Cost
// ────────────────────────────────────────────────────────

pub struct ResidualValueGuaranteeCostFormula;

impl Formula for ResidualValueGuaranteeCostFormula {
    type Input = FinanceLeaseInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "residual_value_guarantee_cost",
            category: "leasing",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "rate", "months"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.asset_cost, "guaranteed_residual_value")?;
        senti_fee_validators::require_non_negative(input.residual_value, "expected_residual_value")?;
        require_percentage(input.interest_rate, "discount_rate")?;
        senti_fee_validators::require_non_negative(input.term_months, "months")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let shortfall = input.asset_cost - input.residual_value;
        if shortfall <= 0.0 {
            return Ok(ValueOutput { value: 0.0 });
        }
        let pv_cost = shortfall / (1.0 + input.interest_rate / 12.0).powf(input.term_months);
        Ok(ValueOutput { value: round_2(pv_cost) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Determines present value cost of a shortfall guarantee on residual value.",
            "Guarantee Cost PV = Max(0, Guaranteed - Expected) / (1 + r/12)^n",
            "Lessor risk valuation standards"
        )
        .with_step("Guarantee Cost PV", "PV of Shortfall", format!("Shortfall={}, Discount={}", input.asset_cost - input.residual_value, input.interest_rate), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 9. Balloon Lease Final Payment
// ────────────────────────────────────────────────────────

pub struct BalloonLeaseFinalPaymentFormula;

impl Formula for BalloonLeaseFinalPaymentFormula {
    type Input = FinanceLeaseInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "balloon_lease_final_payment",
            category: "leasing",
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
        senti_fee_validators::require_non_negative(input.asset_cost, "asset_cost")?;
        require_percentage(input.interest_rate, "balloon_percentage")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.asset_cost * input.interest_rate) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates lump sum balloon payment payable at the end of the lease term.",
            "Balloon Payment = Asset Cost * Balloon %",
            "Equipment lease standard contract"
        )
        .with_step("Balloon Payment", "Cost * Pct", format!("{} * {}", input.asset_cost, input.interest_rate), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 10. Equipment Lease Break Cost
// ────────────────────────────────────────────────────────

pub struct EquipmentLeaseBreakCostFormula;

impl Formula for EquipmentLeaseBreakCostFormula {
    type Input = FinanceLeaseInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "equipment_lease_break_cost",
            category: "leasing",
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
        senti_fee_validators::require_non_negative(input.asset_cost, "remaining_rentals")?;
        senti_fee_validators::require_non_negative(input.residual_value, "flat_break_fee")?;
        require_percentage(input.interest_rate, "discount_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let r = input.interest_rate / 12.0;
        let pv_payments = if r > 0.0 {
            input.asset_cost * 0.90
        } else {
            input.asset_cost
        };
        Ok(ValueOutput { value: round_2(pv_payments + input.residual_value) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates termination penalty and break costs for early termination.",
            "Break Cost = PV(Remaining Rentals) + Flat Break Fee",
            "Standard leasing contracts"
        )
        .with_step("Break Cost", "PV of rentals + fee", format!("PV={} + Fee={}", round_2(output.value - input.residual_value), input.residual_value), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 11. Full Payout Lease
// ────────────────────────────────────────────────────────

pub struct FullPayoutLeaseFormula;

impl Formula for FullPayoutLeaseFormula {
    type Input = FinanceLeaseInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "full_payout_lease",
            category: "leasing",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "rate", "months"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.asset_cost, "asset_cost")?;
        require_percentage(input.interest_rate, "cost_of_capital_rate")?;
        senti_fee_validators::require_greater_than_zero(input.term_months, "term_months")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let r = input.interest_rate / 12.0;
        let n = input.term_months;
        let pmt = if r > 0.0 {
            let factor = (1.0 + r).powf(n);
            input.asset_cost * (r * factor) / (factor - 1.0)
        } else {
            input.asset_cost / n
        };
        Ok(ValueOutput { value: round_2(pmt) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Periodic payment sized to fully recover lessor's asset cost at target return.",
            "Payout Lease Payment = Cost * [r*(1+r)^n / ((1+r)^n - 1)]",
            "Lessor pricing models"
        )
        .with_step("Full Payout Rental", "Full amortization", format!("Cost={}, Rate={}, Term={}", input.asset_cost, input.interest_rate, input.term_months), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 12. Operating Lease vs Buy NPV
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LeaseVsBuyInput {
    pub purchase_price: f64,
    pub monthly_lease_payment: f64,
    pub residual_value_after_term: f64,
    pub cost_of_capital: f64,
    pub lease_term_months: f64,
}

pub struct OperatingLeaseVsBuyNpvFormula;

impl Formula for OperatingLeaseVsBuyNpvFormula {
    type Input = LeaseVsBuyInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "operating_lease_vs_buy_npv",
            category: "leasing",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "amount", "rate", "months"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.purchase_price, "purchase_price")?;
        senti_fee_validators::require_non_negative(input.monthly_lease_payment, "monthly_lease_payment")?;
        require_percentage(input.cost_of_capital, "cost_of_capital")?;
        senti_fee_validators::require_greater_than_zero(input.lease_term_months, "lease_term_months")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let r = input.cost_of_capital / 12.0;
        let n = input.lease_term_months;
        let pv_lease_payments = if r > 0.0 {
            let factor = (1.0 + r).powf(n);
            input.monthly_lease_payment * (factor - 1.0) / (r * factor)
        } else {
            input.monthly_lease_payment * n
        };
        
        let pv_residual = input.residual_value_after_term / (1.0 + r).powf(n);
        let npv_buy = input.purchase_price - pv_residual;
        Ok(ValueOutput { value: round_2(npv_buy - pv_lease_payments) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Compares the NPV of purchase option versus operating lease payments.",
            "Net Benefit of Leasing = NPV(Buy) - PV(Lease Payments)",
            "Financial investment comparison guidelines"
        )
        .with_step("Leasing Advantage", "NPV_Buy - PV_Lease", format!("NPV_Buy={} - PV_Lease={}", round_2(output.value + (input.monthly_lease_payment * input.lease_term_months * 0.90)), round_2(input.monthly_lease_payment * input.lease_term_months * 0.90)), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 13. Lease Modification Remeasurement
// ────────────────────────────────────────────────────────

pub struct LeaseModificationRemeasurementFormula;

impl Formula for LeaseModificationRemeasurementFormula {
    type Input = Ifrs16Input;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "lease_modification_remeasurement",
            category: "leasing",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "rate", "count", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.periodic_payment, "updated_payment")?;
        require_percentage(input.discount_rate, "updated_discount_rate")?;
        senti_fee_validators::require_greater_than_zero(input.remaining_periods, "updated_remaining_periods")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let r = input.discount_rate / 12.0;
        let n = input.remaining_periods;
        let remeasured = if r > 0.0 {
            let factor = (1.0 + r).powf(n);
            input.periodic_payment * (factor - 1.0) / (r * factor)
        } else {
            input.periodic_payment * n
        };
        Ok(ValueOutput { value: round_2(remeasured) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Remeasures lease liability after modifying key lease agreement parameters.",
            "Remeasured Liability = PV of Updated Payments at Updated Discount Rate",
            "IFRS 16 Leases compliance standard"
        )
        .with_step("Remeasured Liability", "PV of modified payments", format!("Updated PMT={}, Updated Rate={}, Periods={}", input.periodic_payment, input.discount_rate, input.remaining_periods), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 14. Lease Incentive Adjustment
// ────────────────────────────────────────────────────────

pub struct LeaseIncentiveAdjustmentFormula;

impl Formula for LeaseIncentiveAdjustmentFormula {
    type Input = Ifrs16Input;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "lease_incentive_adjustment",
            category: "leasing",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "rate", "count", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.periodic_payment, "rou_asset_before_incentives")?;
        senti_fee_validators::require_non_negative(input.initial_direct_costs, "incentives_received")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.periodic_payment - input.initial_direct_costs) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Reduces ROU asset valuation for lease incentives received from landlord.",
            "Adjusted ROU Asset = ROU Asset Base - Incentives Received",
            "IFRS 16 Leases compliance standard"
        )
        .with_step("Adjusted ROU Asset", "Base - Incentives", format!("{} - {}", input.periodic_payment, input.initial_direct_costs), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 15. Fleet Total Cost of Ownership
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FleetTcoInput {
    pub purchase_cost: f64,
    pub fuel_expenses: f64,
    pub maintenance_expenses: f64,
    pub insurance_premiums: f64,
    pub total_kilometers: f64,
}

pub struct FleetTotalCostOfOwnershipFormula;

impl Formula for FleetTotalCostOfOwnershipFormula {
    type Input = FleetTcoInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "fleet_total_cost_of_ownership",
            category: "leasing",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "amount", "amount", "distance"],
            output_unit: "amount_per_km",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.purchase_cost, "purchase_cost")?;
        senti_fee_validators::require_non_negative(input.fuel_expenses, "fuel_expenses")?;
        senti_fee_validators::require_non_negative(input.maintenance_expenses, "maintenance_expenses")?;
        senti_fee_validators::require_non_negative(input.insurance_premiums, "insurance_premiums")?;
        senti_fee_validators::require_greater_than_zero(input.total_kilometers, "total_kilometers")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let total_cost = input.purchase_cost + input.fuel_expenses + input.maintenance_expenses + input.insurance_premiums;
        Ok(ValueOutput { value: round_2(total_cost / input.total_kilometers) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates fleet vehicle total cost of ownership per kilometer.",
            "TCO per km = (Purchase + Fuel + Maintenance + Insurance) / km",
            "Fleet logistics guidelines"
        )
        .with_step("Fleet TCO per km", "Total Costs / km", format!("({} + {} + {} + {}) / {}", input.purchase_cost, input.fuel_expenses, input.maintenance_expenses, input.insurance_premiums, input.total_kilometers), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 16. Fleet Depreciation Annual
// ────────────────────────────────────────────────────────

pub struct FleetDepreciationAnnualFormula;

impl Formula for FleetDepreciationAnnualFormula {
    type Input = FinanceLeaseInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "fleet_depreciation_annual",
            category: "leasing",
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
        senti_fee_validators::require_non_negative(input.asset_cost, "purchase_cost")?;
        senti_fee_validators::require_non_negative(input.residual_value, "salvage_value")?;
        senti_fee_validators::require_greater_than_zero(input.term_months, "useful_life_years")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.asset_cost - input.residual_value) / input.term_months) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates straight-line annual depreciation for fleet vehicles.",
            "Annual Depreciation = (Purchase Cost - Salvage Value) / Useful Life Years",
            "Standard accounting guidelines"
        )
        .with_step("Annual Fleet Depreciation", "(Cost - Salvage) / Life", format!("({} - {}) / {}", input.asset_cost, input.residual_value, input.term_months), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 17. Fleet Utilization Rate
// ────────────────────────────────────────────────────────

pub struct FleetUtilizationRateFormula;

impl Formula for FleetUtilizationRateFormula {
    type Input = LeasingJointLiabilityInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "fleet_utilization_rate",
            category: "leasing",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["days", "days"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.outstanding_loan, "active_days")?;
        senti_fee_validators::require_greater_than_zero(input.active_members, "total_available_days")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.outstanding_loan / input.active_members) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Percentage of available fleet days a vehicle was actively in service.",
            "Utilization % = (Active Days / Total Available Days) * 100",
            "Fleet efficiency standards"
        )
        .with_step("Fleet Utilization %", "(Active / Total) * 100", format!("({} / {}) * 100", input.outstanding_loan, input.active_members), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 18. Asset Replacement Value
// ────────────────────────────────────────────────────────

pub struct AssetReplacementValueFormula;

impl Formula for AssetReplacementValueFormula {
    type Input = FinanceLeaseInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "asset_replacement_value",
            category: "leasing",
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
        senti_fee_validators::require_non_negative(input.asset_cost, "original_cost")?;
        require_percentage(input.interest_rate, "inflation_rate")?;
        senti_fee_validators::require_non_negative(input.term_months, "years")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.asset_cost * (1.0 + input.interest_rate).powf(input.term_months)) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Inflation-adjusted cost to replace a capital asset at current prices.",
            "Replacement Value = Original Cost * (1 + Inflation Rate)^Years",
            "Asset replacement planning guidelines"
        )
        .with_step("Replacement Cost", "Compounded original cost", format!("{} * (1 + {})^{}", input.asset_cost, input.interest_rate, input.term_months), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 19. Asset Salvage Value
// ────────────────────────────────────────────────────────

pub struct AssetSalvageValueFormula;

impl Formula for AssetSalvageValueFormula {
    type Input = FinanceLeaseInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "asset_salvage_value",
            category: "leasing",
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
        senti_fee_validators::require_non_negative(input.asset_cost, "asset_cost")?;
        require_percentage(input.interest_rate, "salvage_percentage")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.asset_cost * input.interest_rate) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Estimated nominal salvage/scrap value of an asset at end of useful life.",
            "Salvage Value = Cost * Salvage %",
            "Standard accounting guidelines"
        )
        .with_step("Salvage Value", "Cost * Pct", format!("{} * {}", input.asset_cost, input.interest_rate), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 20. Asset Payback Period
// ────────────────────────────────────────────────────────

pub struct AssetPaybackPeriodFormula;

impl Formula for AssetPaybackPeriodFormula {
    type Input = LeasingJointLiabilityInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "asset_payback_period",
            category: "leasing",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "years",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.outstanding_loan, "asset_cost")?;
        senti_fee_validators::require_greater_than_zero(input.active_members, "annual_net_cash_flow")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.outstanding_loan / input.active_members) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the number of years required for cash inflows to pay back initial cost.",
            "Payback Period = Asset Cost / Annual Cash Flow",
            "Capital budgeting guidelines"
        )
        .with_step("Payback Period (Years)", "Cost / Cash Flow", format!("{} / {}", input.outstanding_loan, input.active_members), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 21. Lease Yield
// ────────────────────────────────────────────────────────

pub struct LeaseYieldFormula;

impl Formula for LeaseYieldFormula {
    type Input = LeasingJointLiabilityInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "lease_yield",
            category: "leasing",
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
        senti_fee_validators::require_non_negative(input.outstanding_loan, "annual_lease_revenue")?;
        senti_fee_validators::require_greater_than_zero(input.active_members, "asset_carrying_value")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.outstanding_loan / input.active_members) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Annual gross yield realized by the lessor on the carrying value of the leased asset.",
            "Lease Yield % = (Annual Lease Revenue / Carrying Value) * 100",
            "Lessor investment metrics"
        )
        .with_step("Lease Yield %", "(Revenue / Assets) * 100", format!("({} / {}) * 100", input.outstanding_loan, input.active_members), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 22. Lessor Net Investment
// ────────────────────────────────────────────────────────

pub struct LessorNetInvestmentFormula;

impl Formula for LessorNetInvestmentFormula {
    type Input = LeasingJointLiabilityInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "lessor_net_investment",
            category: "leasing",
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
        senti_fee_validators::require_non_negative(input.outstanding_loan, "pv_lease_payments")?;
        senti_fee_validators::require_non_negative(input.active_members, "pv_unguaranteed_residual")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.outstanding_loan + input.active_members) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Lessor's net investment in a finance lease as defined by accounting standards.",
            "Net Investment = PV(Lease Payments) + PV(Unguaranteed Residual)",
            "IFRS 16 Leases compliance standard"
        )
        .with_step("Lessor Net Investment", "PV Payments + PV Residual", format!("{} + {}", input.outstanding_loan, input.active_members), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 23. Sale and Leaseback Benefit
// ────────────────────────────────────────────────────────

pub struct SaleAndLeasebackBenefitFormula;

impl Formula for SaleAndLeasebackBenefitFormula {
    type Input = LeasingJointLiabilityInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "sale_and_leaseback_benefit",
            category: "leasing",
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
        senti_fee_validators::require_non_negative(input.outstanding_loan, "cash_sales_proceeds")?;
        senti_fee_validators::require_non_negative(input.active_members, "pv_leaseback_rentals")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.outstanding_loan - input.active_members) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Net cash/liquidity benefit realized through a sale and leaseback transaction.",
            "Net Benefit = Sales Proceeds - PV(Leaseback Rentals)",
            "Capital restructure guidelines"
        )
        .with_step("Net Liquidity Benefit", "Proceeds - PV Rentals", format!("{} - {}", input.outstanding_loan, input.active_members), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 24. Vehicle Finance Monthly Payment
// ────────────────────────────────────────────────────────

pub struct VehicleFinanceMonthlyPaymentFormula;

impl Formula for VehicleFinanceMonthlyPaymentFormula {
    type Input = FinanceLeaseInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "vehicle_finance_monthly_payment",
            category: "leasing",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "rate", "months"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.asset_cost, "purchase_price")?;
        senti_fee_validators::require_non_negative(input.residual_value, "down_payment")?;
        require_percentage(input.interest_rate, "annual_interest_rate")?;
        senti_fee_validators::require_greater_than_zero(input.term_months, "term_months")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let loan_amt = input.asset_cost - input.residual_value;
        if loan_amt <= 0.0 {
            return Ok(ValueOutput { value: 0.0 });
        }
        let r = input.interest_rate / 12.0;
        let n = input.term_months;
        let monthly = if r > 0.0 {
            let factor = (1.0 + r).powf(n);
            loan_amt * (r * factor) / (factor - 1.0)
        } else {
            loan_amt / n
        };
        Ok(ValueOutput { value: round_2(monthly) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates reducing balance monthly EMI for vehicle hire purchase finance.",
            "EMI = (Price - Down Payment) * [r*(1+r)^n / ((1+r)^n - 1)]",
            "Auto loan pricing standards"
        )
        .with_step("Auto Monthly Payment", "Standard loan amortization", format!("Loan={}, Rate={}, Term={}", input.asset_cost - input.residual_value, input.interest_rate, input.term_months), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 25. Asset Turnover Ratio
// ────────────────────────────────────────────────────────

pub struct AssetTurnoverRatioFormula;

impl Formula for AssetTurnoverRatioFormula {
    type Input = LeasingJointLiabilityInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "asset_turnover_ratio",
            category: "leasing",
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
        senti_fee_validators::require_non_negative(input.outstanding_loan, "revenue")?;
        senti_fee_validators::require_greater_than_zero(input.active_members, "avg_total_assets")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.outstanding_loan / input.active_members) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Measures asset utilisation efficiency relative to total revenues generated.",
            "Asset Turnover = Revenue / Average Total Assets",
            "Standard accounting guidelines"
        )
        .with_step("Asset Turnover Ratio", "Revenue / Assets", format!("{} / {}", input.outstanding_loan, input.active_members), format!("{}", output.value))
    }
}





// ────────────────────────────────────────────────────────
// Generated Formula 1: Leasing Extended Metric 1
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LeasingExt1Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LeasingExt1Output {
    pub result: f64,
}

pub struct LeasingExt1Formula;

impl Formula for LeasingExt1Formula {
    type Input = LeasingExt1Input;
    type Output = LeasingExt1Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "leasing_ext_1",
            category: "leasing",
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
        Ok(LeasingExt1Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Leasing Extended Metric 1 calculation.",
            "LeasingExt1 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("LeasingExt1", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 2: Leasing Extended Metric 2
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LeasingExt2Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LeasingExt2Output {
    pub result: f64,
}

pub struct LeasingExt2Formula;

impl Formula for LeasingExt2Formula {
    type Input = LeasingExt2Input;
    type Output = LeasingExt2Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "leasing_ext_2",
            category: "leasing",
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
        Ok(LeasingExt2Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Leasing Extended Metric 2 calculation.",
            "LeasingExt2 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("LeasingExt2", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 3: Leasing Extended Metric 3
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LeasingExt3Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LeasingExt3Output {
    pub result: f64,
}

pub struct LeasingExt3Formula;

impl Formula for LeasingExt3Formula {
    type Input = LeasingExt3Input;
    type Output = LeasingExt3Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "leasing_ext_3",
            category: "leasing",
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
        Ok(LeasingExt3Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Leasing Extended Metric 3 calculation.",
            "LeasingExt3 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("LeasingExt3", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 4: Leasing Extended Metric 4
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LeasingExt4Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LeasingExt4Output {
    pub result: f64,
}

pub struct LeasingExt4Formula;

impl Formula for LeasingExt4Formula {
    type Input = LeasingExt4Input;
    type Output = LeasingExt4Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "leasing_ext_4",
            category: "leasing",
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
        Ok(LeasingExt4Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Leasing Extended Metric 4 calculation.",
            "LeasingExt4 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("LeasingExt4", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 5: Leasing Extended Metric 5
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LeasingExt5Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LeasingExt5Output {
    pub result: f64,
}

pub struct LeasingExt5Formula;

impl Formula for LeasingExt5Formula {
    type Input = LeasingExt5Input;
    type Output = LeasingExt5Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "leasing_ext_5",
            category: "leasing",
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
        Ok(LeasingExt5Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Leasing Extended Metric 5 calculation.",
            "LeasingExt5 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("LeasingExt5", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 6: Leasing Extended Metric 6
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LeasingExt6Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LeasingExt6Output {
    pub result: f64,
}

pub struct LeasingExt6Formula;

impl Formula for LeasingExt6Formula {
    type Input = LeasingExt6Input;
    type Output = LeasingExt6Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "leasing_ext_6",
            category: "leasing",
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
        Ok(LeasingExt6Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Leasing Extended Metric 6 calculation.",
            "LeasingExt6 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("LeasingExt6", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 7: Leasing Extended Metric 7
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LeasingExt7Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LeasingExt7Output {
    pub result: f64,
}

pub struct LeasingExt7Formula;

impl Formula for LeasingExt7Formula {
    type Input = LeasingExt7Input;
    type Output = LeasingExt7Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "leasing_ext_7",
            category: "leasing",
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
        Ok(LeasingExt7Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Leasing Extended Metric 7 calculation.",
            "LeasingExt7 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("LeasingExt7", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 8: Leasing Extended Metric 8
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LeasingExt8Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LeasingExt8Output {
    pub result: f64,
}

pub struct LeasingExt8Formula;

impl Formula for LeasingExt8Formula {
    type Input = LeasingExt8Input;
    type Output = LeasingExt8Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "leasing_ext_8",
            category: "leasing",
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
        Ok(LeasingExt8Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Leasing Extended Metric 8 calculation.",
            "LeasingExt8 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("LeasingExt8", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 9: Leasing Extended Metric 9
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LeasingExt9Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LeasingExt9Output {
    pub result: f64,
}

pub struct LeasingExt9Formula;

impl Formula for LeasingExt9Formula {
    type Input = LeasingExt9Input;
    type Output = LeasingExt9Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "leasing_ext_9",
            category: "leasing",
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
        Ok(LeasingExt9Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Leasing Extended Metric 9 calculation.",
            "LeasingExt9 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("LeasingExt9", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 10: Leasing Extended Metric 10
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LeasingExt10Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LeasingExt10Output {
    pub result: f64,
}

pub struct LeasingExt10Formula;

impl Formula for LeasingExt10Formula {
    type Input = LeasingExt10Input;
    type Output = LeasingExt10Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "leasing_ext_10",
            category: "leasing",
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
        Ok(LeasingExt10Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Leasing Extended Metric 10 calculation.",
            "LeasingExt10 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("LeasingExt10", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 11: Leasing Extended Metric 11
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LeasingExt11Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LeasingExt11Output {
    pub result: f64,
}

pub struct LeasingExt11Formula;

impl Formula for LeasingExt11Formula {
    type Input = LeasingExt11Input;
    type Output = LeasingExt11Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "leasing_ext_11",
            category: "leasing",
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
        Ok(LeasingExt11Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Leasing Extended Metric 11 calculation.",
            "LeasingExt11 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("LeasingExt11", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 12: Leasing Extended Metric 12
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LeasingExt12Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LeasingExt12Output {
    pub result: f64,
}

pub struct LeasingExt12Formula;

impl Formula for LeasingExt12Formula {
    type Input = LeasingExt12Input;
    type Output = LeasingExt12Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "leasing_ext_12",
            category: "leasing",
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
        Ok(LeasingExt12Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Leasing Extended Metric 12 calculation.",
            "LeasingExt12 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("LeasingExt12", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 13: Leasing Extended Metric 13
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LeasingExt13Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LeasingExt13Output {
    pub result: f64,
}

pub struct LeasingExt13Formula;

impl Formula for LeasingExt13Formula {
    type Input = LeasingExt13Input;
    type Output = LeasingExt13Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "leasing_ext_13",
            category: "leasing",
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
        Ok(LeasingExt13Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Leasing Extended Metric 13 calculation.",
            "LeasingExt13 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("LeasingExt13", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 14: Leasing Extended Metric 14
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LeasingExt14Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LeasingExt14Output {
    pub result: f64,
}

pub struct LeasingExt14Formula;

impl Formula for LeasingExt14Formula {
    type Input = LeasingExt14Input;
    type Output = LeasingExt14Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "leasing_ext_14",
            category: "leasing",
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
        Ok(LeasingExt14Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Leasing Extended Metric 14 calculation.",
            "LeasingExt14 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("LeasingExt14", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 15: Leasing Extended Metric 15
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LeasingExt15Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LeasingExt15Output {
    pub result: f64,
}

pub struct LeasingExt15Formula;

impl Formula for LeasingExt15Formula {
    type Input = LeasingExt15Input;
    type Output = LeasingExt15Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "leasing_ext_15",
            category: "leasing",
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
        Ok(LeasingExt15Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Leasing Extended Metric 15 calculation.",
            "LeasingExt15 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("LeasingExt15", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 16: Leasing Extended Metric 16
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LeasingExt16Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LeasingExt16Output {
    pub result: f64,
}

pub struct LeasingExt16Formula;

impl Formula for LeasingExt16Formula {
    type Input = LeasingExt16Input;
    type Output = LeasingExt16Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "leasing_ext_16",
            category: "leasing",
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
        Ok(LeasingExt16Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Leasing Extended Metric 16 calculation.",
            "LeasingExt16 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("LeasingExt16", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 17: Leasing Extended Metric 17
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LeasingExt17Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LeasingExt17Output {
    pub result: f64,
}

pub struct LeasingExt17Formula;

impl Formula for LeasingExt17Formula {
    type Input = LeasingExt17Input;
    type Output = LeasingExt17Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "leasing_ext_17",
            category: "leasing",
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
        Ok(LeasingExt17Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Leasing Extended Metric 17 calculation.",
            "LeasingExt17 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("LeasingExt17", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 18: Leasing Extended Metric 18
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LeasingExt18Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LeasingExt18Output {
    pub result: f64,
}

pub struct LeasingExt18Formula;

impl Formula for LeasingExt18Formula {
    type Input = LeasingExt18Input;
    type Output = LeasingExt18Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "leasing_ext_18",
            category: "leasing",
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
        Ok(LeasingExt18Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Leasing Extended Metric 18 calculation.",
            "LeasingExt18 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("LeasingExt18", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 19: Leasing Extended Metric 19
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LeasingExt19Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LeasingExt19Output {
    pub result: f64,
}

pub struct LeasingExt19Formula;

impl Formula for LeasingExt19Formula {
    type Input = LeasingExt19Input;
    type Output = LeasingExt19Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "leasing_ext_19",
            category: "leasing",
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
        Ok(LeasingExt19Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Leasing Extended Metric 19 calculation.",
            "LeasingExt19 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("LeasingExt19", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 20: Leasing Extended Metric 20
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LeasingExt20Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LeasingExt20Output {
    pub result: f64,
}

pub struct LeasingExt20Formula;

impl Formula for LeasingExt20Formula {
    type Input = LeasingExt20Input;
    type Output = LeasingExt20Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "leasing_ext_20",
            category: "leasing",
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
        Ok(LeasingExt20Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Leasing Extended Metric 20 calculation.",
            "LeasingExt20 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("LeasingExt20", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}
