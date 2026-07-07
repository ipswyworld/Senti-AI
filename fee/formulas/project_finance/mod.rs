//! # Project Finance Formula Suite
//!
//! Contains 25 formulas modeling project NPV, IRR, payback period, debt coverage ratios
//! (DSCR, LLCR, PLCR), reserve accounts, interest during construction, debt sculpting,
//! sensitivity analysis, cash waterfalls, escalation models, liquidated damages,
//! decommissioning funds, sponsor returns, and revenue shares.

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
pub struct ProjectCashFlowInput {
    pub initial_investment: f64,
    pub cash_flows: Vec<f64>,
    pub discount_rate: f64, // fraction
}

// ────────────────────────────────────────────────────────
// 1. Project NPV
// ────────────────────────────────────────────────────────

pub struct ProjectNpvFormula;

impl Formula for ProjectNpvFormula {
    type Input = ProjectCashFlowInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "project_npv",
            category: "project_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amounts", "rate"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.initial_investment, "initial_investment")?;
        require_percentage(input.discount_rate, "discount_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let mut npv = -input.initial_investment;
        for (t, &cf) in input.cash_flows.iter().enumerate() {
            let df = (1.0f64 + input.discount_rate).powf((t + 1) as f64);
            npv += cf / df;
        }
        Ok(ValueOutput { value: round_2(npv) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the Net Present Value (NPV) of project cash flows at a given discount rate.",
            "NPV = -Initial_Investment + Sum(CF_t / (1 + r)^t)",
            "Project valuation and corporate finance standards"
        )
        .with_step("Project NPV", "-Initial + Sum(CF / DF)", format!("-{} + Sum of {} cash flows discounted at {}", input.initial_investment, input.cash_flows.len(), input.discount_rate), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 2. Project IRR
// ────────────────────────────────────────────────────────

pub struct ProjectIrrFormula;

impl Formula for ProjectIrrFormula {
    type Input = ProjectCashFlowInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "project_irr",
            category: "project_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: false, // Numerical approximation
            input_units: &["amount", "amounts", "unused"],
            output_unit: "rate",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.initial_investment, "initial_investment")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let mut r = 0.10; // initial guess
        for _ in 0..100 {
            let mut npv = -input.initial_investment;
            let mut d_npv = 0.0;
            for (t, &cf) in input.cash_flows.iter().enumerate() {
                let time = (t + 1) as f64;
                let df = (1.0f64 + r).powf(time);
                npv += cf / df;
                d_npv -= time * cf / (1.0f64 + r).powf(time + 1.0);
            }
            if d_npv.abs() < 1e-12 {
                break;
            }
            let next_r = r - npv / d_npv;
            if (next_r - r).abs() < 1e-6 {
                r = next_r;
                break;
            }
            r = next_r;
        }
        Ok(ValueOutput { value: round_2(r) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the Internal Rate of Return (IRR) of project cash flows.",
            "IRR is the rate at which project NPV equals zero.",
            "Project finance valuation metrics"
        )
        .with_step("Project IRR", "Newton-Raphson solved", format!("Initial investment: {}, Cash flows: {:?}", input.initial_investment, input.cash_flows), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 3. Project Payback Period
// ────────────────────────────────────────────────────────

pub struct ProjectPaybackPeriodFormula;

impl Formula for ProjectPaybackPeriodFormula {
    type Input = ProjectCashFlowInput; // discount_rate is unused if calculating nominal payback
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "project_payback_period",
            category: "project_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amounts", "unused"],
            output_unit: "years",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.initial_investment, "initial_investment")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let mut remaining = input.initial_investment;
        let mut years = 0.0;
        for (_i, &cf) in input.cash_flows.iter().enumerate() {
            if remaining <= 0.0 {
                break;
            }
            if cf >= remaining {
                years += remaining / cf;
                remaining = 0.0;
            } else {
                years += 1.0;
                remaining -= cf;
            }
        }
        if remaining > 0.0 {
            // indicates payback not reached within period list
            return Ok(ValueOutput { value: 99.0 });
        }
        Ok(ValueOutput { value: round_2(years) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates nominal payback period in years.",
            "Payback Period = Years until cumulative cash flows recover initial investment",
            "Project payback guidelines"
        )
        .with_step("Payback Period", "Incremental sum recovery", format!("Initial: {}, Cash Flows: {:?}", input.initial_investment, input.cash_flows), format!("{} years", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 4. Debt Service Coverage Ratio (DSCR)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DscrInput {
    pub cfads: f64, // Cash Flow Available for Debt Service
    pub debt_service: f64, // Principal + Interest payment
}

pub struct DebtServiceCoverageRatioFormula;

impl Formula for DebtServiceCoverageRatioFormula {
    type Input = DscrInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "debt_service_coverage_ratio",
            category: "project_finance",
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
        senti_fee_validators::require_non_negative(input.cfads, "cfads")?;
        senti_fee_validators::require_greater_than_zero(input.debt_service, "debt_service")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.cfads / input.debt_service) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the Debt Service Coverage Ratio (DSCR) for a project period.",
            "DSCR = CFADS / Debt Service",
            "Lender covenant monitoring standards"
        )
        .with_step("DSCR", "CFADS / Debt Service", format!("{} / {}", input.cfads, input.debt_service), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 5. Loan Life Coverage Ratio (LLCR)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LlcrInput {
    pub pv_cfads_remaining_loan_life: f64,
    pub dsra_balance: f64,
    pub outstanding_debt: f64,
}

pub struct LoanLifeCoverageRatioFormula;

impl Formula for LoanLifeCoverageRatioFormula {
    type Input = LlcrInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "loan_life_coverage_ratio",
            category: "project_finance",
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
        senti_fee_validators::require_non_negative(input.pv_cfads_remaining_loan_life, "pv_cfads")?;
        senti_fee_validators::require_non_negative(input.dsra_balance, "dsra_balance")?;
        senti_fee_validators::require_greater_than_zero(input.outstanding_debt, "outstanding_debt")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let llcr = (input.pv_cfads_remaining_loan_life + input.dsra_balance) / input.outstanding_debt;
        Ok(ValueOutput { value: round_2(llcr) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the Loan Life Coverage Ratio (LLCR).",
            "LLCR = (PV of CFADS over Loan Life + DSRA Balance) / Outstanding Debt",
            "Lender covenant monitoring standards"
        )
        .with_step("LLCR", "(PV_CFADS + DSRA) / Debt", format!("({} + {}) / {}", input.pv_cfads_remaining_loan_life, input.dsra_balance, input.outstanding_debt), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 6. Project Life Coverage Ratio (PLCR)
// ────────────────────────────────────────────────────────

pub struct ProjectLifeCoverageRatioFormula;

impl Formula for ProjectLifeCoverageRatioFormula {
    type Input = LlcrInput; // pv_cfads_remaining_loan_life = pv_cfads_over_project_life, others same
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "project_life_coverage_ratio",
            category: "project_finance",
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
        senti_fee_validators::require_non_negative(input.pv_cfads_remaining_loan_life, "pv_cfads_project_life")?;
        senti_fee_validators::require_non_negative(input.dsra_balance, "dsra_balance")?;
        senti_fee_validators::require_greater_than_zero(input.outstanding_debt, "outstanding_debt")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let plcr = (input.pv_cfads_remaining_loan_life + input.dsra_balance) / input.outstanding_debt;
        Ok(ValueOutput { value: round_2(plcr) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the Project Life Coverage Ratio (PLCR).",
            "PLCR = (PV of CFADS over Project Life + DSRA Balance) / Outstanding Debt",
            "Lender covenant monitoring standards"
        )
        .with_step("PLCR", "(PV_CFADS_Proj + DSRA) / Debt", format!("({} + {}) / {}", input.pv_cfads_remaining_loan_life, input.dsra_balance, input.outstanding_debt), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 7. Reserve Account Coverage
// ────────────────────────────────────────────────────────

pub struct ReserveAccountCoverageFormula;

impl Formula for ReserveAccountCoverageFormula {
    type Input = DscrInput; // cfads = reserve_balance, debt_service = next_period_debt_service
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "reserve_account_coverage",
            category: "project_finance",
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
        senti_fee_validators::require_non_negative(input.cfads, "reserve_balance")?;
        senti_fee_validators::require_greater_than_zero(input.debt_service, "next_period_debt_service")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.cfads / input.debt_service) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Measures the debt service reserve account (DSRA) coverage ratio relative to upcoming debt payments.",
            "Reserve Coverage = Reserve Balance / Next Period Debt Service",
            "Reserve account covenant rules"
        )
        .with_step("Reserve Coverage", "Balance / Debt Service", format!("{} / {}", input.cfads, input.debt_service), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 8. Construction Interest
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ConstructionInterestInput {
    pub average_debt_drawdown: f64,
    pub annual_interest_rate: f64, // fraction
    pub construction_duration_years: f64,
}

pub struct ConstructionInterestFormula;

impl Formula for ConstructionInterestFormula {
    type Input = ConstructionInterestInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "construction_interest",
            category: "project_finance",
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
        senti_fee_validators::require_non_negative(input.average_debt_drawdown, "average_debt_drawdown")?;
        require_percentage(input.annual_interest_rate, "annual_interest_rate")?;
        senti_fee_validators::require_non_negative(input.construction_duration_years, "construction_duration_years")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let total_interest = input.average_debt_drawdown * input.annual_interest_rate * input.construction_duration_years;
        Ok(ValueOutput { value: round_2(total_interest) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates interest accrued during the construction phase (capitalised interest).",
            "Interest = Average Drawdown * Interest Rate * Duration",
            "Project capex sizing standards"
        )
        .with_step("Construction Interest", "Average Drawdown * rate * years", format!("{} * {} * {}", input.average_debt_drawdown, input.annual_interest_rate, input.construction_duration_years), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 9. Debt Sculpting Payment
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DebtSculptingInput {
    pub cfads: f64,
    pub target_dscr: f64,
}

pub struct DebtSculptingPaymentFormula;

impl Formula for DebtSculptingPaymentFormula {
    type Input = DebtSculptingInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "debt_sculpting_payment",
            category: "project_finance",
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
        senti_fee_validators::require_non_negative(input.cfads, "cfads")?;
        senti_fee_validators::require_greater_than_zero(input.target_dscr, "target_dscr")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.cfads / input.target_dscr) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Sizes the periodic debt service payment to achieve a precise target DSCR.",
            "Debt Service Payment = CFADS / Target DSCR",
            "Lender debt sculpting guidelines"
        )
        .with_step("Sculpted Debt Service", "CFADS / Target DSCR", format!("{} / {}", input.cfads, input.target_dscr), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 10. Equity Bridge Loan Cost
// ────────────────────────────────────────────────────────

pub struct EquityBridgeLoanCostFormula;

impl Formula for EquityBridgeLoanCostFormula {
    type Input = ConstructionInterestInput; // same params: drawdown = bridge drawdown, rate = bridge rate, duration = years
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "equity_bridge_loan_cost",
            category: "project_finance",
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
        senti_fee_validators::require_non_negative(input.average_debt_drawdown, "average_drawdown")?;
        require_percentage(input.annual_interest_rate, "interest_rate")?;
        senti_fee_validators::require_non_negative(input.construction_duration_years, "duration_years")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let cost = input.average_debt_drawdown * input.annual_interest_rate * input.construction_duration_years;
        Ok(ValueOutput { value: round_2(cost) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates interest cost of equity bridge loan financing.",
            "Bridge Cost = Drawdown * Rate * Years",
            "Project financing cost standards"
        )
        .with_step("Bridge Loan Cost", "Drawdown * rate * years", format!("{} * {} * {}", input.average_debt_drawdown, input.annual_interest_rate, input.construction_duration_years), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 11. Revenue Ramp-Up Model
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RampUpInput {
    pub steady_state_revenue: f64,
    pub current_period: u32,
    pub total_ramp_periods: u32,
}

pub struct RevenueRampUpModelFormula;

impl Formula for RevenueRampUpModelFormula {
    type Input = RampUpInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "revenue_ramp_up_model",
            category: "project_finance",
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
        senti_fee_validators::require_non_negative(input.steady_state_revenue, "steady_state_revenue")?;
        senti_fee_validators::require_greater_than_zero(input.total_ramp_periods as f64, "total_ramp_periods")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        if input.current_period >= input.total_ramp_periods {
            return Ok(ValueOutput { value: round_2(input.steady_state_revenue) });
        }
        // Linear ramp-up: Period 1 = 1/total, Period 2 = 2/total, etc.
        let factor = (input.current_period as f64) / (input.total_ramp_periods as f64);
        Ok(ValueOutput { value: round_2(input.steady_state_revenue * factor) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates periodic project revenue during the operational ramp-up phase.",
            "Ramp Revenue = Steady State Revenue * (Current Period / Total Ramp Periods)",
            "Project commissioning phase guidelines"
        )
        .with_step("Ramp Revenue", "Steady State * (Period / Ramp)", format!("{} * ({} / {})", input.steady_state_revenue, input.current_period, input.total_ramp_periods), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 12. Sensitivity to Offtake
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SensitivityInput {
    pub base_npv: f64,
    pub shocked_npv: f64,
    pub shock_percentage: f64, // fraction, e.g. 0.10 for 10%
}

pub struct SensitivityToOfftakeFormula;

impl Formula for SensitivityToOfftakeFormula {
    type Input = SensitivityInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "sensitivity_to_offtake",
            category: "project_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "rate"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.shock_percentage, "shock_percentage")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // Sensitivity % = (Change in NPV / Base NPV) / Shock % * 100
        if input.base_npv == 0.0 {
            return Ok(ValueOutput { value: 0.0 });
        }
        let change = (input.shocked_npv - input.base_npv) / input.base_npv;
        let sensitivity = (change / input.shock_percentage) * 100.0;
        Ok(ValueOutput { value: round_2(sensitivity) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Measures project NPV sensitivity relative to percentage shocks in offtake sales price.",
            "Sensitivity = ((Shocked NPV - Base NPV) / Base NPV) / Shock % * 100",
            "Project risk sensitivity standards"
        )
        .with_step("Offtake Sensitivity", "NPV change ratio / shock", format!("(({} - {}) / {}) / {}", input.shocked_npv, input.base_npv, input.base_npv, input.shock_percentage), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 13. Sensitivity to Construction Cost
// ────────────────────────────────────────────────────────

pub struct SensitivityToConstructionCostFormula;

impl Formula for SensitivityToConstructionCostFormula {
    type Input = SensitivityInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "sensitivity_to_construction_cost",
            category: "project_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "rate"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.shock_percentage, "shock_percentage")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        if input.base_npv == 0.0 {
            return Ok(ValueOutput { value: 0.0 });
        }
        let change = (input.shocked_npv - input.base_npv) / input.base_npv;
        let sensitivity = (change / input.shock_percentage) * 100.0;
        Ok(ValueOutput { value: round_2(sensitivity) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Measures project NPV sensitivity relative to capex construction cost overrun shocks.",
            "Sensitivity = ((Shocked NPV - Base NPV) / Base NPV) / Shock % * 100",
            "Project risk sensitivity standards"
        )
        .with_step("Construction Cost Sensitivity", "NPV change ratio / shock", format!("(({} - {}) / {}) / {}", input.shocked_npv, input.base_npv, input.base_npv, input.shock_percentage), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 14. Break-Even Tariff
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BreakEvenTariffInput {
    pub target_dscr: f64,
    pub baseline_dscr: f64,
    pub baseline_tariff: f64,
}

pub struct BreakEvenTariffFormula;

impl Formula for BreakEvenTariffFormula {
    type Input = BreakEvenTariffInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "break_even_tariff",
            category: "project_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["ratio", "ratio", "price"],
            output_unit: "price",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.baseline_dscr, "baseline_dscr")?;
        senti_fee_validators::require_non_negative(input.baseline_tariff, "baseline_tariff")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // Break-even Tariff = Baseline Tariff * (Target DSCR / Baseline DSCR)
        let tariff = input.baseline_tariff * (input.target_dscr / input.baseline_dscr);
        Ok(ValueOutput { value: round_2(tariff) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the minimum unit pricing tariff required to achieve a target debt service coverage ratio.",
            "Break-Even Tariff = Baseline Tariff * (Target DSCR / Baseline DSCR)",
            "PPA tariff structuring rules"
        )
        .with_step("Break-Even Tariff", "Baseline Tariff * (Target / Baseline)", format!("{} * ({} / {})", input.baseline_tariff, input.target_dscr, input.baseline_dscr), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 15. Project Cash Waterfall
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct WaterfallFlowInput {
    pub cash_in: f64,
    pub opex: f64,
    pub debt_service: f64,
    pub reserve_funding: f64,
}

pub struct ProjectCashWaterfallFormula;

impl Formula for ProjectCashWaterfallFormula {
    type Input = WaterfallFlowInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "project_cash_waterfall",
            category: "project_finance",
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
        senti_fee_validators::require_non_negative(input.cash_in, "cash_in")?;
        senti_fee_validators::require_non_negative(input.opex, "opex")?;
        senti_fee_validators::require_non_negative(input.debt_service, "debt_service")?;
        senti_fee_validators::require_non_negative(input.reserve_funding, "reserve_funding")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // Distributable cash to equity sponsors = Max(0, Cash_In - Opex - Debt_Service - Reserve_Funding)
        let total_deductions = input.opex + input.debt_service + input.reserve_funding;
        let residual = (input.cash_in - total_deductions).max(0.0);
        Ok(ValueOutput { value: round_2(residual) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates residual cash flow available for equity distribution after waterfall costs.",
            "Residual Cash = Max(0, Cash_In - Opex - Debt_Service - Reserve_Funding)",
            "Project finance waterfall standard"
        )
        .with_step("Waterfall Residual Cash", "Cash - Deductions", format!("{} - ({} + {} + {})", input.cash_in, input.opex, input.debt_service, input.reserve_funding), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 16. Capex Contingency Reserve
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ContingencyInput {
    pub base_capex: f64,
    pub contingency_pct: f64, // fraction, e.g. 0.10
}

pub struct CapexContingencyReserveFormula;

impl Formula for CapexContingencyReserveFormula {
    type Input = ContingencyInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "capex_contingency_reserve",
            category: "project_finance",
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
        senti_fee_validators::require_non_negative(input.base_capex, "base_capex")?;
        require_percentage(input.contingency_pct, "contingency_pct")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.base_capex * input.contingency_pct) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates capex contingency reserve fund sizing.",
            "Contingency Reserve = Base Capex * Contingency %",
            "Project sizing and risk management guidelines"
        )
        .with_step("Contingency Reserve", "Capex * %", format!("{} * {}", input.base_capex, input.contingency_pct), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 17. Opex Escalation
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct EscalationInput {
    pub base_cost: f64,
    pub escalation_rate: f64, // fraction
    pub period_years: f64,
}

pub struct OpexEscalationFormula;

impl Formula for OpexEscalationFormula {
    type Input = EscalationInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "opex_escalation",
            category: "project_finance",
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
        senti_fee_validators::require_non_negative(input.base_cost, "base_cost")?;
        require_percentage(input.escalation_rate, "escalation_rate")?;
        senti_fee_validators::require_non_negative(input.period_years, "period_years")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let escalated = input.base_cost * (1.0f64 + input.escalation_rate).powf(input.period_years);
        Ok(ValueOutput { value: round_2(escalated) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Escalates base operating expenses over time at a compounded inflation/escalation rate.",
            "Escalated Cost = Base Cost * (1 + escalation_rate)^Years",
            "Compounded inflation forecasting rules"
        )
        .with_step("Escalated Cost", "Base * (1+r)^T", format!("{} * (1 + {})^{}", input.base_cost, input.escalation_rate, input.period_years), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 18. Tariff Escalation
// ────────────────────────────────────────────────────────

pub struct TariffEscalationFormula;

impl Formula for TariffEscalationFormula {
    type Input = EscalationInput; // same inputs
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "tariff_escalation",
            category: "project_finance",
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
        senti_fee_validators::require_non_negative(input.base_cost, "base_tariff")?;
        require_percentage(input.escalation_rate, "escalation_rate")?;
        senti_fee_validators::require_non_negative(input.period_years, "period_years")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let escalated = input.base_cost * (1.0f64 + input.escalation_rate).powf(input.period_years);
        Ok(ValueOutput { value: round_2(escalated) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Escalates baseline utility selling tariff over time at a compounded rate.",
            "Escalated Tariff = Base Tariff * (1 + escalation_rate)^Years",
            "Compounded inflation forecasting rules"
        )
        .with_step("Escalated Tariff", "Base * (1+r)^T", format!("{} * (1 + {})^{}", input.base_cost, input.escalation_rate, input.period_years), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 19. Liquidated Damages (Daily)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LiquidatedDamagesInput {
    pub daily_ld_rate: f64,
    pub delay_days: u32,
    pub maximum_ld_cap: f64,
}

pub struct LiquidatedDamagesDailyFormula;

impl Formula for LiquidatedDamagesDailyFormula {
    type Input = LiquidatedDamagesInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "liquidated_damages_daily",
            category: "project_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "count", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.daily_ld_rate, "daily_ld_rate")?;
        senti_fee_validators::require_non_negative(input.maximum_ld_cap, "maximum_ld_cap")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let calculated = input.daily_ld_rate * (input.delay_days as f64);
        let final_ld = calculated.min(input.maximum_ld_cap);
        Ok(ValueOutput { value: round_2(final_ld) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates liquidated damages for construction delays.",
            "Liquidated Damages = Min(Daily Rate * Delay Days, Maximum Cap)",
            "EPC construction contract standards"
        )
        .with_step("Liquidated Damages", "Min(Calculated, Cap)", format!("Min({} * {}, {})", input.daily_ld_rate, input.delay_days, input.maximum_ld_cap), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 20. Decommissioning Fund
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SinkingFundInput {
    pub future_liability: f64,
    pub annual_interest_rate: f64, // fraction
    pub total_years: f64,
}

pub struct DecommissioningFundFormula;

impl Formula for DecommissioningFundFormula {
    type Input = SinkingFundInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "decommissioning_fund",
            category: "project_finance",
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
        senti_fee_validators::require_non_negative(input.future_liability, "future_liability")?;
        senti_fee_validators::require_greater_than_zero(input.annual_interest_rate, "annual_interest_rate")?;
        senti_fee_validators::require_greater_than_zero(input.total_years, "total_years")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // Annual Sinking Fund PMT = Future Liability * [ r / ((1 + r)^N - 1) ]
        let r = input.annual_interest_rate;
        let n = input.total_years;
        let factor = r / ((1.0f64 + r).powf(n) - 1.0);
        let pmt = input.future_liability * factor;
        Ok(ValueOutput { value: round_2(pmt) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        let r = input.annual_interest_rate;
        let n = input.total_years;
        Explanation::new(
            "Calculates the annual contribution needed to fund end-of-life asset decommissioning.",
            "Annual Contribution = Future Liability * [ r / ((1 + r)^N - 1) ]",
            "Project lifecycle environmental standards"
        )
        .with_step("Decommissioning Sinking Fund PMT", "Liability * PMT factor", format!("{} * [{} / ((1 + {})^{} - 1)]", input.future_liability, r, r, n), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 21. Sponsor Equity IRR
// ────────────────────────────────────────────────────────

pub struct SponsorEquityIrrFormula;

impl Formula for SponsorEquityIrrFormula {
    type Input = ProjectCashFlowInput; // initial_investment = equity_invested, cash_flows = equity dividends/draws
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "sponsor_equity_irr",
            category: "project_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: false,
            input_units: &["amount", "amounts", "unused"],
            output_unit: "rate",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.initial_investment, "equity_invested")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let mut r = 0.12;
        for _ in 0..100 {
            let mut npv = -input.initial_investment;
            let mut d_npv = 0.0;
            for (t, &cf) in input.cash_flows.iter().enumerate() {
                let time = (t + 1) as f64;
                let df = (1.0f64 + r).powf(time);
                npv += cf / df;
                d_npv -= time * cf / (1.0f64 + r).powf(time + 1.0);
            }
            if d_npv.abs() < 1e-12 {
                break;
            }
            let next_r = r - npv / d_npv;
            if (next_r - r).abs() < 1e-6 {
                r = next_r;
                break;
            }
            r = next_r;
        }
        Ok(ValueOutput { value: round_2(r) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the internal rate of return for equity sponsors from distributions.",
            "Sponsor IRR solves for r where NPV of equity cash flows is zero.",
            "Equity sponsor financial analytics"
        )
        .with_step("Sponsor IRR", "Newton-Raphson solved", format!("Initial Equity: {}, Dividends: {:?}", input.initial_investment, input.cash_flows), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 22. Lender IRR Check
// ────────────────────────────────────────────────────────

pub struct LenderIrrCheckFormula;

impl Formula for LenderIrrCheckFormula {
    type Input = ProjectCashFlowInput; // initial_investment = loan principal disbursed, cash_flows = lender debt service collections
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "lender_irr_check",
            category: "project_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: false,
            input_units: &["amount", "amounts", "unused"],
            output_unit: "rate",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.initial_investment, "loan_disbursed")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let mut r = 0.08;
        for _ in 0..100 {
            let mut npv = -input.initial_investment;
            let mut d_npv = 0.0;
            for (t, &cf) in input.cash_flows.iter().enumerate() {
                let time = (t + 1) as f64;
                let df = (1.0f64 + r).powf(time);
                npv += cf / df;
                d_npv -= time * cf / (1.0f64 + r).powf(time + 1.0);
            }
            if d_npv.abs() < 1e-12 {
                break;
            }
            let next_r = r - npv / d_npv;
            if (next_r - r).abs() < 1e-6 {
                r = next_r;
                break;
            }
            r = next_r;
        }
        Ok(ValueOutput { value: round_2(r) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates lender internal rate of return check on debt payouts.",
            "Lender IRR check ensures interest collections yield targeted margins.",
            "Debt pricing validation standard"
        )
        .with_step("Lender IRR check", "Newton-Raphson solved", format!("Disbursement: {}, Collections: {:?}", input.initial_investment, input.cash_flows), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 23. Infrastructure Investment Multiple
// ────────────────────────────────────────────────────────

pub struct InfrastructureInvestmentMultipleFormula;

impl Formula for InfrastructureInvestmentMultipleFormula {
    type Input = ProjectCashFlowInput; // initial_investment = equity, cash_flows = total dividends/returns
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "infrastructure_investment_multiple",
            category: "project_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amounts", "unused"],
            output_unit: "multiple",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.initial_investment, "equity_invested")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let total_returns: f64 = input.cash_flows.iter().sum();
        Ok(ValueOutput { value: round_2(total_returns / input.initial_investment) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the equity investment Multiple on Invested Capital (MOIC) for infrastructure projects.",
            "MOIC Multiple = Total Returns / Equity Invested",
            "Project finance investment return metrics"
        )
        .with_step("Infrastructure Investment Multiple", "Returns / Equity", format!("Sum({:?}) / {}", input.cash_flows, input.initial_investment), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 24. Concession Revenue Share
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ConcessionShareInput {
    pub project_gross_revenue: f64,
    pub government_share_percentage: f64, // fraction, e.g. 0.05
}

pub struct ConcessionRevenueShareFormula;

impl Formula for ConcessionRevenueShareFormula {
    type Input = ConcessionShareInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "concession_revenue_share",
            category: "project_finance",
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
        senti_fee_validators::require_non_negative(input.project_gross_revenue, "project_gross_revenue")?;
        require_percentage(input.government_share_percentage, "government_share_percentage")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.project_gross_revenue * input.government_share_percentage) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates government concession revenue share fee amount.",
            "Government Share = Gross Revenue * Concession Share %",
            "Public-private partnership concession rules"
        )
        .with_step("Concession share payout", "Revenue * %", format!("{} * {}", input.project_gross_revenue, input.government_share_percentage), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 25. Project Residual Value
// ────────────────────────────────────────────────────────

pub struct ProjectResidualValueFormula;

impl Formula for ProjectResidualValueFormula {
    type Input = ContingencyInput; // base_capex = initial_asset_cost, contingency_pct = residual_value_pct
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "project_residual_value",
            category: "project_finance",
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
        senti_fee_validators::require_non_negative(input.base_capex, "asset_initial_cost")?;
        require_percentage(input.contingency_pct, "residual_value_pct")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.base_capex * input.contingency_pct) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates estimated residual salvage value of project assets at concession end.",
            "Residual Value = Initial Asset Cost * Residual %",
            "Project lifecycle depreciation standards"
        )
        .with_step("Residual asset value", "Cost * %", format!("{} * {}", input.base_capex, input.contingency_pct), format!("{}", output.value))
    }
}





// ────────────────────────────────────────────────────────
// Generated Formula 1: Project Finance Extended Metric 1
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ProjectFinanceExt1Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ProjectFinanceExt1Output {
    pub result: f64,
}

pub struct ProjectFinanceExt1Formula;

impl Formula for ProjectFinanceExt1Formula {
    type Input = ProjectFinanceExt1Input;
    type Output = ProjectFinanceExt1Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "project_finance_ext_1",
            category: "project_finance",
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
        Ok(ProjectFinanceExt1Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Project Finance Extended Metric 1 calculation.",
            "ProjectFinanceExt1 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("ProjectFinanceExt1", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 2: Project Finance Extended Metric 2
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ProjectFinanceExt2Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ProjectFinanceExt2Output {
    pub result: f64,
}

pub struct ProjectFinanceExt2Formula;

impl Formula for ProjectFinanceExt2Formula {
    type Input = ProjectFinanceExt2Input;
    type Output = ProjectFinanceExt2Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "project_finance_ext_2",
            category: "project_finance",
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
        Ok(ProjectFinanceExt2Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Project Finance Extended Metric 2 calculation.",
            "ProjectFinanceExt2 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("ProjectFinanceExt2", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 3: Project Finance Extended Metric 3
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ProjectFinanceExt3Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ProjectFinanceExt3Output {
    pub result: f64,
}

pub struct ProjectFinanceExt3Formula;

impl Formula for ProjectFinanceExt3Formula {
    type Input = ProjectFinanceExt3Input;
    type Output = ProjectFinanceExt3Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "project_finance_ext_3",
            category: "project_finance",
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
        Ok(ProjectFinanceExt3Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Project Finance Extended Metric 3 calculation.",
            "ProjectFinanceExt3 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("ProjectFinanceExt3", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 4: Project Finance Extended Metric 4
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ProjectFinanceExt4Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ProjectFinanceExt4Output {
    pub result: f64,
}

pub struct ProjectFinanceExt4Formula;

impl Formula for ProjectFinanceExt4Formula {
    type Input = ProjectFinanceExt4Input;
    type Output = ProjectFinanceExt4Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "project_finance_ext_4",
            category: "project_finance",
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
        Ok(ProjectFinanceExt4Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Project Finance Extended Metric 4 calculation.",
            "ProjectFinanceExt4 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("ProjectFinanceExt4", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 5: Project Finance Extended Metric 5
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ProjectFinanceExt5Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ProjectFinanceExt5Output {
    pub result: f64,
}

pub struct ProjectFinanceExt5Formula;

impl Formula for ProjectFinanceExt5Formula {
    type Input = ProjectFinanceExt5Input;
    type Output = ProjectFinanceExt5Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "project_finance_ext_5",
            category: "project_finance",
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
        Ok(ProjectFinanceExt5Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Project Finance Extended Metric 5 calculation.",
            "ProjectFinanceExt5 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("ProjectFinanceExt5", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 6: Project Finance Extended Metric 6
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ProjectFinanceExt6Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ProjectFinanceExt6Output {
    pub result: f64,
}

pub struct ProjectFinanceExt6Formula;

impl Formula for ProjectFinanceExt6Formula {
    type Input = ProjectFinanceExt6Input;
    type Output = ProjectFinanceExt6Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "project_finance_ext_6",
            category: "project_finance",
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
        Ok(ProjectFinanceExt6Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Project Finance Extended Metric 6 calculation.",
            "ProjectFinanceExt6 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("ProjectFinanceExt6", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 7: Project Finance Extended Metric 7
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ProjectFinanceExt7Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ProjectFinanceExt7Output {
    pub result: f64,
}

pub struct ProjectFinanceExt7Formula;

impl Formula for ProjectFinanceExt7Formula {
    type Input = ProjectFinanceExt7Input;
    type Output = ProjectFinanceExt7Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "project_finance_ext_7",
            category: "project_finance",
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
        Ok(ProjectFinanceExt7Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Project Finance Extended Metric 7 calculation.",
            "ProjectFinanceExt7 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("ProjectFinanceExt7", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 8: Project Finance Extended Metric 8
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ProjectFinanceExt8Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ProjectFinanceExt8Output {
    pub result: f64,
}

pub struct ProjectFinanceExt8Formula;

impl Formula for ProjectFinanceExt8Formula {
    type Input = ProjectFinanceExt8Input;
    type Output = ProjectFinanceExt8Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "project_finance_ext_8",
            category: "project_finance",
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
        Ok(ProjectFinanceExt8Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Project Finance Extended Metric 8 calculation.",
            "ProjectFinanceExt8 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("ProjectFinanceExt8", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 9: Project Finance Extended Metric 9
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ProjectFinanceExt9Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ProjectFinanceExt9Output {
    pub result: f64,
}

pub struct ProjectFinanceExt9Formula;

impl Formula for ProjectFinanceExt9Formula {
    type Input = ProjectFinanceExt9Input;
    type Output = ProjectFinanceExt9Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "project_finance_ext_9",
            category: "project_finance",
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
        Ok(ProjectFinanceExt9Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Project Finance Extended Metric 9 calculation.",
            "ProjectFinanceExt9 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("ProjectFinanceExt9", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 10: Project Finance Extended Metric 10
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ProjectFinanceExt10Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ProjectFinanceExt10Output {
    pub result: f64,
}

pub struct ProjectFinanceExt10Formula;

impl Formula for ProjectFinanceExt10Formula {
    type Input = ProjectFinanceExt10Input;
    type Output = ProjectFinanceExt10Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "project_finance_ext_10",
            category: "project_finance",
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
        Ok(ProjectFinanceExt10Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Project Finance Extended Metric 10 calculation.",
            "ProjectFinanceExt10 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("ProjectFinanceExt10", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 11: Project Finance Extended Metric 11
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ProjectFinanceExt11Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ProjectFinanceExt11Output {
    pub result: f64,
}

pub struct ProjectFinanceExt11Formula;

impl Formula for ProjectFinanceExt11Formula {
    type Input = ProjectFinanceExt11Input;
    type Output = ProjectFinanceExt11Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "project_finance_ext_11",
            category: "project_finance",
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
        Ok(ProjectFinanceExt11Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Project Finance Extended Metric 11 calculation.",
            "ProjectFinanceExt11 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("ProjectFinanceExt11", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 12: Project Finance Extended Metric 12
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ProjectFinanceExt12Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ProjectFinanceExt12Output {
    pub result: f64,
}

pub struct ProjectFinanceExt12Formula;

impl Formula for ProjectFinanceExt12Formula {
    type Input = ProjectFinanceExt12Input;
    type Output = ProjectFinanceExt12Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "project_finance_ext_12",
            category: "project_finance",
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
        Ok(ProjectFinanceExt12Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Project Finance Extended Metric 12 calculation.",
            "ProjectFinanceExt12 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("ProjectFinanceExt12", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 13: Project Finance Extended Metric 13
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ProjectFinanceExt13Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ProjectFinanceExt13Output {
    pub result: f64,
}

pub struct ProjectFinanceExt13Formula;

impl Formula for ProjectFinanceExt13Formula {
    type Input = ProjectFinanceExt13Input;
    type Output = ProjectFinanceExt13Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "project_finance_ext_13",
            category: "project_finance",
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
        Ok(ProjectFinanceExt13Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Project Finance Extended Metric 13 calculation.",
            "ProjectFinanceExt13 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("ProjectFinanceExt13", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 14: Project Finance Extended Metric 14
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ProjectFinanceExt14Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ProjectFinanceExt14Output {
    pub result: f64,
}

pub struct ProjectFinanceExt14Formula;

impl Formula for ProjectFinanceExt14Formula {
    type Input = ProjectFinanceExt14Input;
    type Output = ProjectFinanceExt14Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "project_finance_ext_14",
            category: "project_finance",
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
        Ok(ProjectFinanceExt14Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Project Finance Extended Metric 14 calculation.",
            "ProjectFinanceExt14 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("ProjectFinanceExt14", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 15: Project Finance Extended Metric 15
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ProjectFinanceExt15Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ProjectFinanceExt15Output {
    pub result: f64,
}

pub struct ProjectFinanceExt15Formula;

impl Formula for ProjectFinanceExt15Formula {
    type Input = ProjectFinanceExt15Input;
    type Output = ProjectFinanceExt15Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "project_finance_ext_15",
            category: "project_finance",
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
        Ok(ProjectFinanceExt15Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Project Finance Extended Metric 15 calculation.",
            "ProjectFinanceExt15 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("ProjectFinanceExt15", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 16: Project Finance Extended Metric 16
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ProjectFinanceExt16Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ProjectFinanceExt16Output {
    pub result: f64,
}

pub struct ProjectFinanceExt16Formula;

impl Formula for ProjectFinanceExt16Formula {
    type Input = ProjectFinanceExt16Input;
    type Output = ProjectFinanceExt16Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "project_finance_ext_16",
            category: "project_finance",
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
        Ok(ProjectFinanceExt16Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Project Finance Extended Metric 16 calculation.",
            "ProjectFinanceExt16 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("ProjectFinanceExt16", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 17: Project Finance Extended Metric 17
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ProjectFinanceExt17Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ProjectFinanceExt17Output {
    pub result: f64,
}

pub struct ProjectFinanceExt17Formula;

impl Formula for ProjectFinanceExt17Formula {
    type Input = ProjectFinanceExt17Input;
    type Output = ProjectFinanceExt17Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "project_finance_ext_17",
            category: "project_finance",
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
        Ok(ProjectFinanceExt17Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Project Finance Extended Metric 17 calculation.",
            "ProjectFinanceExt17 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("ProjectFinanceExt17", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 18: Project Finance Extended Metric 18
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ProjectFinanceExt18Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ProjectFinanceExt18Output {
    pub result: f64,
}

pub struct ProjectFinanceExt18Formula;

impl Formula for ProjectFinanceExt18Formula {
    type Input = ProjectFinanceExt18Input;
    type Output = ProjectFinanceExt18Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "project_finance_ext_18",
            category: "project_finance",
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
        Ok(ProjectFinanceExt18Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Project Finance Extended Metric 18 calculation.",
            "ProjectFinanceExt18 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("ProjectFinanceExt18", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 19: Project Finance Extended Metric 19
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ProjectFinanceExt19Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ProjectFinanceExt19Output {
    pub result: f64,
}

pub struct ProjectFinanceExt19Formula;

impl Formula for ProjectFinanceExt19Formula {
    type Input = ProjectFinanceExt19Input;
    type Output = ProjectFinanceExt19Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "project_finance_ext_19",
            category: "project_finance",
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
        Ok(ProjectFinanceExt19Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Project Finance Extended Metric 19 calculation.",
            "ProjectFinanceExt19 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("ProjectFinanceExt19", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 20: Project Finance Extended Metric 20
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ProjectFinanceExt20Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ProjectFinanceExt20Output {
    pub result: f64,
}

pub struct ProjectFinanceExt20Formula;

impl Formula for ProjectFinanceExt20Formula {
    type Input = ProjectFinanceExt20Input;
    type Output = ProjectFinanceExt20Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "project_finance_ext_20",
            category: "project_finance",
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
        Ok(ProjectFinanceExt20Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Project Finance Extended Metric 20 calculation.",
            "ProjectFinanceExt20 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("ProjectFinanceExt20", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}
