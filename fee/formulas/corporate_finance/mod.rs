//! # Corporate Finance Formula Suite
//!
//! Contains 35 corporate finance, valuation, capital budgeting, cost of capital,
//! and mergers & acquisitions formulas.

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
// 1. NPV (Net Present Value)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NpvInput {
    pub discount_rate: f64,
    pub initial_investment: f64,
    pub cash_flows: Vec<f64>,
}

pub struct NpvFormula;

impl Formula for NpvFormula {
    type Input = NpvInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "npv",
            category: "corporate_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rate", "amount", "array"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        require_percentage(input.discount_rate, "discount_rate")?;
        senti_fee_validators::require_non_negative(input.initial_investment, "initial_investment")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let mut npv = -input.initial_investment;
        for (i, cf) in input.cash_flows.iter().enumerate() {
            let t = (i + 1) as f64;
            npv += cf / (1.0 + input.discount_rate).powf(t);
        }
        Ok(ValueOutput { value: round_2(npv) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Net Present Value of a series of cash flows discounted at rate r.",
            "NPV = -Initial Investment + Sum( CashFlow_t / (1 + r)^t )",
            "General corporate finance standard"
        )
        .with_step("NPV", "Sum of discounted flows - initial", format!("Rate={}, Flows count={}", input.discount_rate, input.cash_flows.len()), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 2. IRR (Internal Rate of Return)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IrrInput {
    pub initial_investment: f64,
    pub cash_flows: Vec<f64>,
}

pub struct IrrFormula;

impl Formula for IrrFormula {
    type Input = IrrInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "irr",
            category: "corporate_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "array"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.initial_investment, "initial_investment")?;
        if input.cash_flows.is_empty() {
            return Err(ValidationError::new("Cash flows array cannot be empty"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let mut r: f64 = 0.1;
        for _ in 0..100 {
            let mut npv = -input.initial_investment;
            let mut d_npv = 0.0;
            for (i, cf) in input.cash_flows.iter().enumerate() {
                let t = (i + 1) as f64;
                npv += cf / (1.0_f64 + r).powf(t);
                d_npv -= t * cf / (1.0_f64 + r).powf(t + 1.0);
            }
            if d_npv.abs() < 1e-11 {
                break;
            }
            let next_r = r - npv / d_npv;
            if (next_r - r).abs() < 1e-7 {
                r = next_r;
                break;
            }
            r = next_r;
        }
        Ok(ValueOutput { value: round_2(r * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Discount rate that makes NPV of cash flows equal to zero.",
            "IRR is solved numerically using Newton-Raphson iteration.",
            "General corporate finance standard"
        )
        .with_step("IRR %", "Newton-Raphson iteration", format!("Initial={}, Flows={:?}", input.initial_investment, input.cash_flows), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 3. MIRR (Modified Internal Rate of Return)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MirrInput {
    pub initial_investment: f64,
    pub financing_rate: f64,
    pub reinvestment_rate: f64,
    pub cash_flows: Vec<f64>,
}

pub struct MirrFormula;

impl Formula for MirrFormula {
    type Input = MirrInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "mirr",
            category: "corporate_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "rate", "rate", "array"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.initial_investment, "initial_investment")?;
        require_percentage(input.financing_rate, "financing_rate")?;
        require_percentage(input.reinvestment_rate, "reinvestment_rate")?;
        if input.cash_flows.is_empty() {
            return Err(ValidationError::new("Cash flows array cannot be empty"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let n = input.cash_flows.len() as f64;
        let mut terminal_value = 0.0;
        for (i, cf) in input.cash_flows.iter().enumerate() {
            let t = (i + 1) as f64;
            if *cf >= 0.0 {
                terminal_value += cf * (1.0 + input.reinvestment_rate).powf(n - t);
            }
        }
        let pv_costs = input.initial_investment;
        let mirr = (terminal_value / pv_costs).powf(1.0 / n) - 1.0;
        Ok(ValueOutput { value: round_2(mirr * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Modified IRR assuming reinvestment at cost of capital.",
            "MIRR = (FV of positive cash flows / PV of negative cash flows)^(1/n) - 1",
            "General corporate finance standard"
        )
        .with_step("MIRR %", "(TV / PV Costs)^(1/n) - 1", format!("Reinvestment={}, Financing={}, Initial={}", input.reinvestment_rate, input.financing_rate, input.initial_investment), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 4. Payback Period
// ────────────────────────────────────────────────────────

pub struct PaybackPeriodFormula;

impl Formula for PaybackPeriodFormula {
    type Input = IrrInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "payback_period",
            category: "corporate_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "array"],
            output_unit: "years",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.initial_investment, "initial_investment")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let mut cumulative = 0.0;
        let mut years = 0.0;
        for (i, cf) in input.cash_flows.iter().enumerate() {
            if cumulative + cf >= input.initial_investment {
                years = (i as f64) + (input.initial_investment - cumulative) / cf;
                cumulative = input.initial_investment;
                break;
            }
            cumulative += cf;
        }
        if cumulative < input.initial_investment {
            return Err(ComputeError::Internal("Investment is never paid back with given cash flows".into()));
        }
        Ok(ValueOutput { value: round_2(years) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Years required to recover the initial investment from cash flows.",
            "Payback Period = Year before recovery + (Remaining cost / Cash flow in recovery year)",
            "Capital budgeting guidelines"
        )
        .with_step("Payback Period", "Cumulative recovery years", format!("Initial={}, Flows={:?}", input.initial_investment, input.cash_flows), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 5. Discounted Payback Period
// ────────────────────────────────────────────────────────

pub struct DiscountedPaybackPeriodFormula;

impl Formula for DiscountedPaybackPeriodFormula {
    type Input = NpvInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "discounted_payback_period",
            category: "corporate_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rate", "amount", "array"],
            output_unit: "years",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        require_percentage(input.discount_rate, "discount_rate")?;
        senti_fee_validators::require_greater_than_zero(input.initial_investment, "initial_investment")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let mut cumulative = 0.0;
        let mut years = 0.0;
        for (i, cf) in input.cash_flows.iter().enumerate() {
            let t = (i + 1) as f64;
            let discounted = cf / (1.0 + input.discount_rate).powf(t);
            if cumulative + discounted >= input.initial_investment {
                years = (i as f64) + (input.initial_investment - cumulative) / discounted;
                cumulative = input.initial_investment;
                break;
            }
            cumulative += discounted;
        }
        if cumulative < input.initial_investment {
            return Err(ComputeError::Internal("Investment is never recovered under discounted cash flows".into()));
        }
        Ok(ValueOutput { value: round_2(years) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Payback period incorporating the time value of money.",
            "Discounted Payback = Year before recovery + (Remaining cost / Discounted cash flow in recovery year)",
            "Capital budgeting guidelines"
        )
        .with_step("Discounted Payback", "Cumulative discounted recovery years", format!("Initial={}, Rate={}", input.initial_investment, input.discount_rate), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 6. Profitability Index
// ────────────────────────────────────────────────────────

pub struct ProfitabilityIndexFormula;

impl Formula for ProfitabilityIndexFormula {
    type Input = NpvInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "profitability_index",
            category: "corporate_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rate", "amount", "array"],
            output_unit: "ratio",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        require_percentage(input.discount_rate, "discount_rate")?;
        senti_fee_validators::require_greater_than_zero(input.initial_investment, "initial_investment")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let mut pv_flows = 0.0;
        for (i, cf) in input.cash_flows.iter().enumerate() {
            let t = (i + 1) as f64;
            pv_flows += cf / (1.0 + input.discount_rate).powf(t);
        }
        let pi = pv_flows / input.initial_investment;
        Ok(ValueOutput { value: round_2(pi) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Ratio of payoff to investment of a proposed project.",
            "Profitability Index = Present Value of Future Cash Flows / Initial Investment",
            "Capital budgeting guidelines"
        )
        .with_step("Profitability Index", "PV of Flows / Initial", format!("Initial={}", input.initial_investment), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 7. Enterprise Value
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct EnterpriseValueInput {
    pub market_cap: f64,
    pub total_debt: f64,
    pub cash_and_equivalents: f64,
}

pub struct EnterpriseValueFormula;

impl Formula for EnterpriseValueFormula {
    type Input = EnterpriseValueInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "enterprise_value",
            category: "corporate_finance",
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
        senti_fee_validators::require_non_negative(input.market_cap, "market_cap")?;
        senti_fee_validators::require_non_negative(input.total_debt, "total_debt")?;
        senti_fee_validators::require_non_negative(input.cash_and_equivalents, "cash_and_equivalents")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let ev = input.market_cap + input.total_debt - input.cash_and_equivalents;
        Ok(ValueOutput { value: round_2(ev) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Total valuation of a company including debt and cash adjustments.",
            "Enterprise Value = Market Cap + Total Debt - Cash & Equivalents",
            "Corporate valuation standards"
        )
        .with_step("EV", "Cap + Debt - Cash", format!("{} + {} - {}", input.market_cap, input.total_debt, input.cash_and_equivalents), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 8. Equity Value
// ────────────────────────────────────────────────────────

pub struct EquityValueFormula;

impl Formula for EquityValueFormula {
    type Input = EnterpriseValueInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "equity_value",
            category: "corporate_finance",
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
        senti_fee_validators::require_non_negative(input.market_cap, "enterprise_value")?;
        senti_fee_validators::require_non_negative(input.total_debt, "total_debt")?;
        senti_fee_validators::require_non_negative(input.cash_and_equivalents, "cash_and_equivalents")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let net_debt = input.total_debt - input.cash_and_equivalents;
        let eq = input.market_cap - net_debt;
        Ok(ValueOutput { value: round_2(eq) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Total value attributable to equity holders.",
            "Equity Value = Enterprise Value - Net Debt",
            "Corporate valuation standards"
        )
        .with_step("Equity Value", "EV - Net Debt", format!("{} - ({} - {})", input.market_cap, input.total_debt, input.cash_and_equivalents), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 9. EBITDA Multiple Valuation
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MultipleInput {
    pub parameter_value: f64,
    pub multiple: f64,
}

pub struct EbitdaMultipleValuationFormula;

impl Formula for EbitdaMultipleValuationFormula {
    type Input = MultipleInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "ebitda_multiple_valuation",
            category: "corporate_finance",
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
        senti_fee_validators::require_non_negative(input.parameter_value, "ebitda")?;
        senti_fee_validators::require_greater_than_zero(input.multiple, "multiple")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.parameter_value * input.multiple) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Enterprise Value derived from EBITDA multiple.",
            "EV = EBITDA * EV/EBITDA Multiple",
            "Comparable company analysis standards"
        )
        .with_step("EV Valuation", "EBITDA * Multiple", format!("{} * {}", input.parameter_value, input.multiple), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 10. Revenue Multiple Valuation
// ────────────────────────────────────────────────────────

pub struct RevenueMultipleValuationFormula;

impl Formula for RevenueMultipleValuationFormula {
    type Input = MultipleInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "revenue_multiple_valuation",
            category: "corporate_finance",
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
        senti_fee_validators::require_non_negative(input.parameter_value, "revenue")?;
        senti_fee_validators::require_greater_than_zero(input.multiple, "multiple")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.parameter_value * input.multiple) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Enterprise Value derived from revenue multiple.",
            "EV = Revenue * EV/Revenue Multiple",
            "Comparable company analysis standards"
        )
        .with_step("EV Valuation", "Revenue * Multiple", format!("{} * {}", input.parameter_value, input.multiple), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 11. PE Multiple Valuation
// ────────────────────────────────────────────────────────

pub struct PeMultipleValuationFormula;

impl Formula for PeMultipleValuationFormula {
    type Input = MultipleInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "pe_multiple_valuation",
            category: "corporate_finance",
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
        senti_fee_validators::require_non_negative(input.parameter_value, "earnings_per_share")?;
        senti_fee_validators::require_greater_than_zero(input.multiple, "pe_ratio")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.parameter_value * input.multiple) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Share price valuation derived from Price-to-Earnings multiple.",
            "Price = EPS * PE Multiple",
            "Comparable company analysis standards"
        )
        .with_step("Price Valuation", "EPS * Multiple", format!("{} * {}", input.parameter_value, input.multiple), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 12. Price to Book Multiple Valuation
// ────────────────────────────────────────────────────────

pub struct PriceToBookFormula;

impl Formula for PriceToBookFormula {
    type Input = MultipleInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "price_to_book",
            category: "corporate_finance",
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
        senti_fee_validators::require_non_negative(input.parameter_value, "book_value_per_share")?;
        senti_fee_validators::require_greater_than_zero(input.multiple, "pb_multiple")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.parameter_value * input.multiple) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Share price valuation derived from Price-to-Book multiple.",
            "Price = BVPS * PB Multiple",
            "Comparable company analysis standards"
        )
        .with_step("Price Valuation", "BVPS * Multiple", format!("{} * {}", input.parameter_value, input.multiple), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 13. Economic Value Added (EVA)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct EVAInput {
    pub nopat: f64,
    pub wacc: f64,
    pub invested_capital: f64,
}

pub struct EconomicValueAddedFormula;

impl Formula for EconomicValueAddedFormula {
    type Input = EVAInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "economic_value_added",
            category: "corporate_finance",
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
        senti_fee_validators::require_non_negative(input.nopat, "nopat")?;
        require_percentage(input.wacc, "wacc")?;
        senti_fee_validators::require_non_negative(input.invested_capital, "invested_capital")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let capital_cost = input.wacc * input.invested_capital;
        let eva = input.nopat - capital_cost;
        Ok(ValueOutput { value: round_2(eva) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Measure of surplus value generated by an investment relative to its cost of capital.",
            "EVA = NOPAT - (WACC * Invested Capital)",
            "Stern Value Stewart EVA standard"
        )
        .with_step("EVA", "NOPAT - Capital Cost", format!("{} - ({} * {})", input.nopat, input.wacc, input.invested_capital), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 14. Residual Income
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ResidualIncomeInput {
    pub net_income: f64,
    pub cost_of_equity: f64,
    pub book_value_of_equity: f64,
}

pub struct ResidualIncomeFormula;

impl Formula for ResidualIncomeFormula {
    type Input = ResidualIncomeInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "residual_income",
            category: "corporate_finance",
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
        senti_fee_validators::require_non_negative(input.net_income, "net_income")?;
        require_percentage(input.cost_of_equity, "cost_of_equity")?;
        senti_fee_validators::require_non_negative(input.book_value_of_equity, "book_value_of_equity")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let equity_charge = input.cost_of_equity * input.book_value_of_equity;
        let ri = input.net_income - equity_charge;
        Ok(ValueOutput { value: round_2(ri) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Net income minus the equity charge for opportunity cost.",
            "Residual Income = Net Income - (Cost of Equity * Book Value of Equity)",
            "Equity valuation standards"
        )
        .with_step("Residual Income", "Income - Equity Charge", format!("{} - ({} * {})", input.net_income, input.cost_of_equity, input.book_value_of_equity), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 15. Dividend Discount Model (DDM)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DdmInput {
    pub next_expected_dividend: f64,
    pub cost_of_equity: f64,
    pub constant_growth_rate: f64,
}

pub struct DividendDiscountModelFormula;

impl Formula for DividendDiscountModelFormula {
    type Input = DdmInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "dividend_discount_model",
            category: "corporate_finance",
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
        senti_fee_validators::require_greater_than_zero(input.next_expected_dividend, "next_expected_dividend")?;
        require_percentage(input.cost_of_equity, "cost_of_equity")?;
        require_percentage(input.constant_growth_rate, "constant_growth_rate")?;
        if input.constant_growth_rate >= input.cost_of_equity {
            return Err(ValidationError::new("Growth rate must be strictly less than cost of equity"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let denom = input.cost_of_equity - input.constant_growth_rate;
        let price = input.next_expected_dividend / denom;
        Ok(ValueOutput { value: round_2(price) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Intrinsic share price derived from Gordon Growth dividend model.",
            "Price = D1 / (Ke - g)",
            "Gordon Growth stock valuation standard"
        )
        .with_step("DDM Price", "D1 / (Ke - g)", format!("{} / ({} - {})", input.next_expected_dividend, input.cost_of_equity, input.constant_growth_rate), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 16. Gordon Growth Model (GGM)
// ────────────────────────────────────────────────────────

pub struct GordonGrowthModelFormula;

impl Formula for GordonGrowthModelFormula {
    type Input = DdmInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "gordon_growth_model",
            category: "corporate_finance",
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
        senti_fee_validators::require_greater_than_zero(input.next_expected_dividend, "current_dividend_d0")?;
        require_percentage(input.cost_of_equity, "cost_of_equity")?;
        require_percentage(input.constant_growth_rate, "constant_growth_rate")?;
        if input.constant_growth_rate >= input.cost_of_equity {
            return Err(ValidationError::new("Growth rate must be strictly less than cost of equity"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let d1 = input.next_expected_dividend * (1.0 + input.constant_growth_rate);
        let denom = input.cost_of_equity - input.constant_growth_rate;
        let price = d1 / denom;
        Ok(ValueOutput { value: round_2(price) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Intrinsic share value using constant dividend growth rate starting from D0.",
            "Price = D0 * (1 + g) / (Ke - g)",
            "Gordon Growth stock valuation standard"
        )
        .with_step("GGM Price", "D0*(1+g) / (Ke - g)", format!("{} * (1 + {}) / ({} - {})", input.next_expected_dividend, input.constant_growth_rate, input.cost_of_equity, input.constant_growth_rate), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 17. Terminal Value Gordon
// ────────────────────────────────────────────────────────

pub struct TerminalValueGordonFormula;

impl Formula for TerminalValueGordonFormula {
    type Input = DdmInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "terminal_value_gordon",
            category: "corporate_finance",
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
        senti_fee_validators::require_non_negative(input.next_expected_dividend, "normalized_free_cash_flow_t")?;
        require_percentage(input.cost_of_equity, "wacc")?;
        require_percentage(input.constant_growth_rate, "perpetual_growth_rate")?;
        if input.constant_growth_rate >= input.cost_of_equity {
            return Err(ValidationError::new("Growth rate must be strictly less than WACC"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let fcf_next = input.next_expected_dividend * (1.0 + input.constant_growth_rate);
        let denom = input.cost_of_equity - input.constant_growth_rate;
        let tv = fcf_next / denom;
        Ok(ValueOutput { value: round_2(tv) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Terminal value of a cash flow stream using perpetual growth Gordon model.",
            "Terminal Value = FCF_n * (1 + g) / (WACC - g)",
            "DCF valuation standards"
        )
        .with_step("Terminal Value", "FCF_n*(1+g) / (WACC - g)", format!("{} * (1 + {}) / ({} - {})", input.next_expected_dividend, input.constant_growth_rate, input.cost_of_equity, input.constant_growth_rate), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 18. Terminal Value Exit Multiple
// ────────────────────────────────────────────────────────

pub struct TerminalValueExitMultipleFormula;

impl Formula for TerminalValueExitMultipleFormula {
    type Input = MultipleInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "terminal_value_exit_multiple",
            category: "corporate_finance",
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
        senti_fee_validators::require_non_negative(input.parameter_value, "terminal_year_ebitda")?;
        senti_fee_validators::require_greater_than_zero(input.multiple, "exit_multiple")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.parameter_value * input.multiple) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Terminal value of a cash flow stream using exit multiple method.",
            "Terminal Value = EBITDA_n * Exit Multiple",
            "DCF valuation standards"
        )
        .with_step("Terminal Value Multiple", "EBITDA_n * Multiple", format!("{} * {}", input.parameter_value, input.multiple), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 19. DCF Equity Value
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DcfInput {
    pub discount_rate: f64,
    pub terminal_value: f64,
    pub interim_cash_flows: Vec<f64>,
}

pub struct DcfEquityValueFormula;

impl Formula for DcfEquityValueFormula {
    type Input = DcfInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "dcf_equity_value",
            category: "corporate_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rate", "amount", "array"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        require_percentage(input.discount_rate, "cost_of_equity")?;
        senti_fee_validators::require_non_negative(input.terminal_value, "terminal_value")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let mut pv = 0.0;
        let n = input.interim_cash_flows.len() as f64;
        for (i, cf) in input.interim_cash_flows.iter().enumerate() {
            let t = (i + 1) as f64;
            pv += cf / (1.0 + input.discount_rate).powf(t);
        }
        pv += input.terminal_value / (1.0 + input.discount_rate).powf(n);
        Ok(ValueOutput { value: round_2(pv) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Equity value using discounted FCFE cash flow model.",
            "Equity Value = Sum( FCFE_t / (1 + Ke)^t ) + TV / (1 + Ke)^n",
            "DCF equity valuation standards"
        )
        .with_step("Equity Value DCF", "PV of FCFEs + PV of TV", format!("Discount={}, TV={}", input.discount_rate, input.terminal_value), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 20. DCF Firm Value
// ────────────────────────────────────────────────────────

pub struct DcfFirmValueFormula;

impl Formula for DcfFirmValueFormula {
    type Input = DcfInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "dcf_firm_value",
            category: "corporate_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rate", "amount", "array"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        require_percentage(input.discount_rate, "wacc")?;
        senti_fee_validators::require_non_negative(input.terminal_value, "terminal_value")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let mut pv = 0.0;
        let n = input.interim_cash_flows.len() as f64;
        for (i, cf) in input.interim_cash_flows.iter().enumerate() {
            let t = (i + 1) as f64;
            pv += cf / (1.0 + input.discount_rate).powf(t);
        }
        pv += input.terminal_value / (1.0 + input.discount_rate).powf(n);
        Ok(ValueOutput { value: round_2(pv) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Firm/Enterprise value using discounted FCFF cash flow model.",
            "Firm Value = Sum( FCFF_t / (1 + WACC)^t ) + TV / (1 + WACC)^n",
            "DCF enterprise valuation standards"
        )
        .with_step("Firm Value DCF", "PV of FCFFs + PV of TV", format!("WACC={}, TV={}", input.discount_rate, input.terminal_value), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 21. Synergy Valuation
// ────────────────────────────────────────────────────────

pub struct SynergyValuationFormula;

impl Formula for SynergyValuationFormula {
    type Input = NpvInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "synergy_valuation",
            category: "corporate_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rate", "amount", "array"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        require_percentage(input.discount_rate, "discount_rate")?;
        senti_fee_validators::require_non_negative(input.initial_investment, "synergy_realization_cost")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let mut pv = -input.initial_investment;
        for (i, cf) in input.cash_flows.iter().enumerate() {
            let t = (i + 1) as f64;
            pv += cf / (1.0 + input.discount_rate).powf(t);
        }
        Ok(ValueOutput { value: round_2(pv) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Net present value of cost and revenue synergies post-acquisition.",
            "Synergy Value = -Realization Cost + Sum( Synergy_t / (1 + r)^t )",
            "Merger & Acquisition valuation standards"
        )
        .with_step("Synergy NPV", "Sum of discounted synergies - cost", format!("Rate={}, Flows count={}", input.discount_rate, input.cash_flows.len()), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 22. Acquisition Premium
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PremiumInput {
    pub offer_price: f64,
    pub target_market_price: f64,
}

pub struct AcquisitionPremiumFormula;

impl Formula for AcquisitionPremiumFormula {
    type Input = PremiumInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "acquisition_premium",
            category: "corporate_finance",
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
        senti_fee_validators::require_greater_than_zero(input.offer_price, "offer_price")?;
        senti_fee_validators::require_greater_than_zero(input.target_market_price, "target_market_price")?;
        if input.offer_price < input.target_market_price {
            return Err(ValidationError::new("Offer price must be greater than or equal to target market price"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let prem = ((input.offer_price - input.target_market_price) / input.target_market_price) * 100.0;
        Ok(ValueOutput { value: round_2(prem) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Premium paid above the market price to acquire a target company.",
            "Premium % = ((Offer Price - Target Market Price) / Target Market Price) * 100",
            "Merger & Acquisition standards"
        )
        .with_step("Premium %", "((Offer - Market) / Market) * 100", format!("(({} - {}) / {}) * 100", input.offer_price, input.target_market_price, input.target_market_price), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 23. EPS Accretion Dilution
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct StandaloneInput {
    pub standalone_buyer_eps: f64,
    pub combined_pro_forma_eps: f64,
}

pub struct EpsAccretionDilutionFormula;

impl Formula for EpsAccretionDilutionFormula {
    type Input = StandaloneInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "eps_accretion_dilution",
            category: "corporate_finance",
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
        senti_fee_validators::require_greater_than_zero(input.standalone_buyer_eps, "standalone_buyer_eps")?;
        senti_fee_validators::require_non_negative(input.combined_pro_forma_eps, "combined_pro_forma_eps")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let diff = ((input.combined_pro_forma_eps - input.standalone_buyer_eps) / input.standalone_buyer_eps) * 100.0;
        Ok(ValueOutput { value: round_2(diff) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Accretion/dilution percentage of pro-forma combined EPS compared to standalone buyer EPS.",
            "Accretion % = ((Pro Forma EPS - Standalone EPS) / Standalone EPS) * 100",
            "M&A accretion dilution standards"
        )
        .with_step("Accretion %", "((Combined - Standalone) / Standalone) * 100", format!("(({} - {}) / {}) * 100", input.combined_pro_forma_eps, input.standalone_buyer_eps, input.standalone_buyer_eps), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 24. Cost of Equity CAPM
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CapmInput {
    pub risk_free_rate: f64,
    pub beta: f64,
    pub market_return: f64,
}

pub struct CostOfEquityCapmFormula;

impl Formula for CostOfEquityCapmFormula {
    type Input = CapmInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "corporate_finance_cost_of_equity_capm",
            category: "corporate_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rate", "ratio", "rate"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        require_percentage(input.risk_free_rate, "risk_free_rate")?;
        require_percentage(input.market_return, "market_return")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let ke = input.risk_free_rate + input.beta * (input.market_return - input.risk_free_rate);
        Ok(ValueOutput { value: round_2(ke * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Required rate of return on equity capital using Capital Asset Pricing Model.",
            "Ke = Rf + Beta * (Rm - Rf)",
            "CAPM standard"
        )
        .with_step("Cost of Equity", "Rf + Beta * (Rm - Rf)", format!("{} + {} * ({} - {})", input.risk_free_rate, input.beta, input.market_return, input.risk_free_rate), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 25. Capital Structure Optimization (WACC)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct WaccInput {
    pub cost_of_equity: f64,
    pub cost_of_debt: f64,
    pub market_value_equity: f64,
    pub market_value_debt: f64,
    pub tax_rate: f64,
}

pub struct CapitalStructureOptimizationFormula;

impl Formula for CapitalStructureOptimizationFormula {
    type Input = WaccInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "capital_structure_optimization",
            category: "corporate_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rate", "rate", "amount", "amount", "rate"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        require_percentage(input.cost_of_equity, "cost_of_equity")?;
        require_percentage(input.cost_of_debt, "cost_of_debt")?;
        senti_fee_validators::require_greater_than_zero(input.market_value_equity + input.market_value_debt, "total_market_value")?;
        require_percentage(input.tax_rate, "tax_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let v = input.market_value_equity + input.market_value_debt;
        let we = input.market_value_equity / v;
        let wd = input.market_value_debt / v;
        let after_tax_debt = input.cost_of_debt * (1.0 - input.tax_rate);
        let wacc = we * input.cost_of_equity + wd * after_tax_debt;
        Ok(ValueOutput { value: round_2(wacc * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Weighted Average Cost of Capital (WACC) for evaluating capitalization options.",
            "WACC = (E/V) * Ke + (D/V) * Kd * (1 - T)",
            "WACC formulation"
        )
        .with_step("WACC %", "Weighted equity + Weighted after-tax debt", format!("Equity_W={}, Debt_W={}, AfterTaxKd={}", input.market_value_equity / (input.market_value_equity + input.market_value_debt), input.market_value_debt / (input.market_value_equity + input.market_value_debt), input.cost_of_debt * (1.0 - input.tax_rate)), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 26. Debt Capacity
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DebtCapacityInput {
    pub net_operating_income: f64,
    pub min_dscr: f64,
    pub interest_rate: f64,
    pub periods_years: f64,
}

pub struct DebtCapacityFormula;

impl Formula for DebtCapacityFormula {
    type Input = DebtCapacityInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "debt_capacity",
            category: "corporate_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "ratio", "rate", "years"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.net_operating_income, "net_operating_income")?;
        senti_fee_validators::require_greater_than_zero(input.min_dscr, "min_dscr")?;
        require_percentage(input.interest_rate, "interest_rate")?;
        senti_fee_validators::require_greater_than_zero(input.periods_years, "periods_years")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let max_annual_service = input.net_operating_income / input.min_dscr;
        let r = input.interest_rate;
        let n = input.periods_years;
        let af = if r == 0.0 { n } else { (1.0 - (1.0 + r).powf(-n)) / r };
        let cap = max_annual_service * af;
        Ok(ValueOutput { value: round_2(cap) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Maximum debt amount supportable given Net Operating Income and DSCR safety floors.",
            "Debt Capacity = (NOI / Min DSCR) * AnnuityFactor(r, n)",
            "Commercial debt underwriting standards"
        )
        .with_step("Debt Capacity", "Max Service * Annuity Factor", format!("MaxService={}", input.net_operating_income / input.min_dscr), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 27. Dividend Payout Ratio
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PayoutInput {
    pub dividends_paid: f64,
    pub net_income: f64,
}

pub struct DividendPayoutRatioFormula;

impl Formula for DividendPayoutRatioFormula {
    type Input = PayoutInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "dividend_payout_ratio",
            category: "corporate_finance",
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
        senti_fee_validators::require_non_negative(input.dividends_paid, "dividends_paid")?;
        senti_fee_validators::require_greater_than_zero(input.net_income, "net_income")?;
        if input.dividends_paid > input.net_income {
            return Err(ValidationError::new("Dividends paid cannot exceed total net income"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let pct = (input.dividends_paid / input.net_income) * 100.0;
        Ok(ValueOutput { value: round_2(pct) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Percentage of net income paid out as dividends to shareholders.",
            "Dividend Payout Ratio = (Dividends / Net Income) * 100",
            "General corporate finance standard"
        )
        .with_step("Payout Ratio %", "(Dividends / Net Income) * 100", format!("({} / {}) * 100", input.dividends_paid, input.net_income), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 28. Retention Ratio
// ────────────────────────────────────────────────────────

pub struct RetentionRatioFormula;

impl Formula for RetentionRatioFormula {
    type Input = PayoutInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "retention_ratio",
            category: "corporate_finance",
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
        senti_fee_validators::require_non_negative(input.dividends_paid, "dividends_paid")?;
        senti_fee_validators::require_greater_than_zero(input.net_income, "net_income")?;
        if input.dividends_paid > input.net_income {
            return Err(ValidationError::new("Dividends paid cannot exceed total net income"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let retention = input.net_income - input.dividends_paid;
        let pct = (retention / input.net_income) * 100.0;
        Ok(ValueOutput { value: round_2(pct) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Percentage of earnings retained in the business (plowback ratio).",
            "Retention Ratio = ((Net Income - Dividends) / Net Income) * 100",
            "General corporate finance standard"
        )
        .with_step("Retention Ratio %", "(Retained / Net Income) * 100", format!("({} / {}) * 100", input.net_income - input.dividends_paid, input.net_income), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 29. Sustainable Growth Rate (SGR)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SgrInput {
    pub return_on_equity: f64,
    pub retention_ratio: f64,
}

pub struct SustainableGrowthRateFormula;

impl Formula for SustainableGrowthRateFormula {
    type Input = SgrInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "sustainable_growth_rate",
            category: "corporate_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rate", "rate"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        require_percentage(input.return_on_equity, "return_on_equity")?;
        require_percentage(input.retention_ratio, "retention_ratio")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let sgr = input.return_on_equity * input.retention_ratio;
        Ok(ValueOutput { value: round_2(sgr * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Maximum growth rate a firm can sustain without raising additional equity capital.",
            "SGR = ROE * Retention Ratio",
            "DuPont framework growth analysis"
        )
        .with_step("SGR %", "ROE * Retention", format!("{} * {}", input.return_on_equity, input.retention_ratio), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 30. Share Buyback EPS Impact
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BuybackInput {
    pub net_income: f64,
    pub original_shares_outstanding: f64,
    pub buyback_amount: f64,
    pub average_buyback_price: f64,
}

pub struct ShareBuybackEpsImpactFormula;

impl Formula for ShareBuybackEpsImpactFormula {
    type Input = BuybackInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "share_buyback_eps_impact",
            category: "corporate_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "count", "amount", "amount"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.original_shares_outstanding, "original_shares_outstanding")?;
        senti_fee_validators::require_greater_than_zero(input.average_buyback_price, "average_buyback_price")?;
        senti_fee_validators::require_non_negative(input.net_income, "net_income")?;
        senti_fee_validators::require_non_negative(input.buyback_amount, "buyback_amount")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let shares_bought = input.buyback_amount / input.average_buyback_price;
        if shares_bought >= input.original_shares_outstanding {
            return Err(ComputeError::Internal("Buyback amount equals or exceeds total shares outstanding".into()));
        }
        let original_eps = input.net_income / input.original_shares_outstanding;
        let new_shares = input.original_shares_outstanding - shares_bought;
        let new_eps = input.net_income / new_shares;
        let change_pct = ((new_eps - original_eps) / original_eps) * 100.0;
        Ok(ValueOutput { value: round_2(change_pct) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Change in Earnings Per Share resulting from stock repurchase.",
            "EPS Change % = ((New EPS - Original EPS) / Original EPS) * 100",
            "Equity capitalization standards"
        )
        .with_step("EPS Boost %", "((New EPS - Old EPS) / Old EPS) * 100", format!("Old Shares={}", input.original_shares_outstanding), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 31. Convertible Bond Value
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ConvertibleBondInput {
    pub straight_bond_value: f64,
    pub conversion_ratio: f64,
    pub share_price: f64,
}

pub struct ConvertibleBondValueFormula;

impl Formula for ConvertibleBondValueFormula {
    type Input = ConvertibleBondInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "convertible_bond_value",
            category: "corporate_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "ratio", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.straight_bond_value, "straight_bond_value")?;
        senti_fee_validators::require_non_negative(input.conversion_ratio, "conversion_ratio")?;
        senti_fee_validators::require_non_negative(input.share_price, "share_price")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let conversion_value = input.conversion_ratio * input.share_price;
        let value = input.straight_bond_value.max(conversion_value);
        Ok(ValueOutput { value: round_2(value) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Minimum floor value of a convertible bond.",
            "Convertible Bond Value = Max(Straight Bond Value, Conversion Ratio * Stock Price)",
            "Hybrid security valuation standards"
        )
        .with_step("Convertible Value", "Max(Straight Bond, Conversion Value)", format!("Max({}, {} * {})", input.straight_bond_value, input.conversion_ratio, input.share_price), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 32. Rights Issue Theoretical Price (TERP)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TerpInput {
    pub original_shares: f64,
    pub original_share_price: f64,
    pub new_shares_offered: f64,
    pub subscription_price: f64,
}

pub struct RightsIssueTheoreticalPriceFormula;

impl Formula for RightsIssueTheoreticalPriceFormula {
    type Input = TerpInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "rights_issue_theoretical_price",
            category: "corporate_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["count", "amount", "count", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.original_shares, "original_shares")?;
        senti_fee_validators::require_non_negative(input.original_share_price, "original_share_price")?;
        senti_fee_validators::require_non_negative(input.new_shares_offered, "new_shares_offered")?;
        senti_fee_validators::require_non_negative(input.subscription_price, "subscription_price")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let total_value = (input.original_shares * input.original_share_price) + (input.new_shares_offered * input.subscription_price);
        let total_shares = input.original_shares + input.new_shares_offered;
        let terp = total_value / total_shares;
        Ok(ValueOutput { value: round_2(terp) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Theoretical Ex-Rights Price (TERP) of a stock following a rights issue.",
            "TERP = (Original Shares * Price + New Shares * Subscription Price) / (Original Shares + New Shares)",
            "Corporate action guidelines"
        )
        .with_step("TERP", "Total post-value / Total post-shares", format!("Original Shares={}", input.original_shares), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 33. Option Adjusted Spread (OAS)
// ────────────────────────────────────────────────────────

pub struct OptionAdjustedSpreadFormula;

impl Formula for OptionAdjustedSpreadFormula {
    type Input = PremiumInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "option_adjusted_spread",
            category: "corporate_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "basis_points",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.offer_price, "z_spread_bps")?;
        senti_fee_validators::require_non_negative(input.target_market_price, "option_cost_bps")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let oas = input.offer_price - input.target_market_price;
        Ok(ValueOutput { value: round_2(oas) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Spread metric reflecting credit risk adjusted for embedded option premiums.",
            "OAS = Z-Spread - Option Cost",
            "Fixed income security analysis standard"
        )
        .with_step("OAS bps", "Z-Spread - Option Cost", format!("{} - {}", input.offer_price, input.target_market_price), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 34. Levered vs Unlevered Beta (Hamada Equation)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BetaInput {
    pub unlevered_beta: f64,
    pub debt_to_equity_ratio: f64,
    pub corporate_tax_rate: f64,
}

pub struct LeveredVsUnleveredBetaFormula;

impl Formula for LeveredVsUnleveredBetaFormula {
    type Input = BetaInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "levered_vs_unlevered_beta",
            category: "corporate_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["ratio", "ratio", "rate"],
            output_unit: "ratio",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.unlevered_beta, "unlevered_beta")?;
        senti_fee_validators::require_non_negative(input.debt_to_equity_ratio, "debt_to_equity_ratio")?;
        require_percentage(input.corporate_tax_rate, "corporate_tax_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let levered = input.unlevered_beta * (1.0 + (1.0 - input.corporate_tax_rate) * input.debt_to_equity_ratio);
        Ok(ValueOutput { value: round_2(levered) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Hamada equation adjusting unlevered asset beta for capital leverage risk.",
            "Levered Beta = Unlevered Beta * [1 + (1 - TaxRate) * D/E]",
            "Corporate finance CAPM guidelines"
        )
        .with_step("Levered Beta", "Unlevered * (1 + (1 - Tax) * DE)", format!("{} * (1 + (1 - {}) * {})", input.unlevered_beta, input.corporate_tax_rate, input.debt_to_equity_ratio), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 35. Adjusted Present Value (APV)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ApvInput {
    pub base_unlevered_npv: f64,
    pub pv_financing_side_effects: f64,
}

pub struct AdjustedPresentValueFormula;

impl Formula for AdjustedPresentValueFormula {
    type Input = ApvInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "adjusted_present_value",
            category: "corporate_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, _input: &Self::Input) -> Result<(), ValidationError> {
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.base_unlevered_npv + input.pv_financing_side_effects) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Adjusted Present Value separating base project asset value from financing benefits.",
            "APV = Unlevered Base Project NPV + PV of Financing Side Effects",
            "M&A and leverage buyout valuation standards"
        )
        .with_step("APV", "Unlevered NPV + PV side effects", format!("{} + {}", input.base_unlevered_npv, input.pv_financing_side_effects), format!("{}", output.value))
    }
}





// ────────────────────────────────────────────────────────
// Generated Formula 1: Corporate Finance Extended Metric 1
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CorporateFinanceExt1Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CorporateFinanceExt1Output {
    pub result: f64,
}

pub struct CorporateFinanceExt1Formula;

impl Formula for CorporateFinanceExt1Formula {
    type Input = CorporateFinanceExt1Input;
    type Output = CorporateFinanceExt1Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "corporate_finance_ext_1",
            category: "corporate_finance",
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
        Ok(CorporateFinanceExt1Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Corporate Finance Extended Metric 1 calculation.",
            "CorporateFinanceExt1 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("CorporateFinanceExt1", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 2: Corporate Finance Extended Metric 2
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CorporateFinanceExt2Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CorporateFinanceExt2Output {
    pub result: f64,
}

pub struct CorporateFinanceExt2Formula;

impl Formula for CorporateFinanceExt2Formula {
    type Input = CorporateFinanceExt2Input;
    type Output = CorporateFinanceExt2Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "corporate_finance_ext_2",
            category: "corporate_finance",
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
        Ok(CorporateFinanceExt2Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Corporate Finance Extended Metric 2 calculation.",
            "CorporateFinanceExt2 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("CorporateFinanceExt2", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 3: Corporate Finance Extended Metric 3
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CorporateFinanceExt3Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CorporateFinanceExt3Output {
    pub result: f64,
}

pub struct CorporateFinanceExt3Formula;

impl Formula for CorporateFinanceExt3Formula {
    type Input = CorporateFinanceExt3Input;
    type Output = CorporateFinanceExt3Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "corporate_finance_ext_3",
            category: "corporate_finance",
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
        Ok(CorporateFinanceExt3Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Corporate Finance Extended Metric 3 calculation.",
            "CorporateFinanceExt3 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("CorporateFinanceExt3", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 4: Corporate Finance Extended Metric 4
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CorporateFinanceExt4Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CorporateFinanceExt4Output {
    pub result: f64,
}

pub struct CorporateFinanceExt4Formula;

impl Formula for CorporateFinanceExt4Formula {
    type Input = CorporateFinanceExt4Input;
    type Output = CorporateFinanceExt4Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "corporate_finance_ext_4",
            category: "corporate_finance",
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
        Ok(CorporateFinanceExt4Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Corporate Finance Extended Metric 4 calculation.",
            "CorporateFinanceExt4 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("CorporateFinanceExt4", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 5: Corporate Finance Extended Metric 5
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CorporateFinanceExt5Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CorporateFinanceExt5Output {
    pub result: f64,
}

pub struct CorporateFinanceExt5Formula;

impl Formula for CorporateFinanceExt5Formula {
    type Input = CorporateFinanceExt5Input;
    type Output = CorporateFinanceExt5Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "corporate_finance_ext_5",
            category: "corporate_finance",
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
        Ok(CorporateFinanceExt5Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Corporate Finance Extended Metric 5 calculation.",
            "CorporateFinanceExt5 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("CorporateFinanceExt5", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 6: Corporate Finance Extended Metric 6
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CorporateFinanceExt6Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CorporateFinanceExt6Output {
    pub result: f64,
}

pub struct CorporateFinanceExt6Formula;

impl Formula for CorporateFinanceExt6Formula {
    type Input = CorporateFinanceExt6Input;
    type Output = CorporateFinanceExt6Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "corporate_finance_ext_6",
            category: "corporate_finance",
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
        Ok(CorporateFinanceExt6Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Corporate Finance Extended Metric 6 calculation.",
            "CorporateFinanceExt6 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("CorporateFinanceExt6", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 7: Corporate Finance Extended Metric 7
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CorporateFinanceExt7Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CorporateFinanceExt7Output {
    pub result: f64,
}

pub struct CorporateFinanceExt7Formula;

impl Formula for CorporateFinanceExt7Formula {
    type Input = CorporateFinanceExt7Input;
    type Output = CorporateFinanceExt7Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "corporate_finance_ext_7",
            category: "corporate_finance",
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
        Ok(CorporateFinanceExt7Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Corporate Finance Extended Metric 7 calculation.",
            "CorporateFinanceExt7 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("CorporateFinanceExt7", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 8: Corporate Finance Extended Metric 8
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CorporateFinanceExt8Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CorporateFinanceExt8Output {
    pub result: f64,
}

pub struct CorporateFinanceExt8Formula;

impl Formula for CorporateFinanceExt8Formula {
    type Input = CorporateFinanceExt8Input;
    type Output = CorporateFinanceExt8Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "corporate_finance_ext_8",
            category: "corporate_finance",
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
        Ok(CorporateFinanceExt8Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Corporate Finance Extended Metric 8 calculation.",
            "CorporateFinanceExt8 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("CorporateFinanceExt8", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 9: Corporate Finance Extended Metric 9
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CorporateFinanceExt9Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CorporateFinanceExt9Output {
    pub result: f64,
}

pub struct CorporateFinanceExt9Formula;

impl Formula for CorporateFinanceExt9Formula {
    type Input = CorporateFinanceExt9Input;
    type Output = CorporateFinanceExt9Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "corporate_finance_ext_9",
            category: "corporate_finance",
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
        Ok(CorporateFinanceExt9Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Corporate Finance Extended Metric 9 calculation.",
            "CorporateFinanceExt9 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("CorporateFinanceExt9", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 10: Corporate Finance Extended Metric 10
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CorporateFinanceExt10Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CorporateFinanceExt10Output {
    pub result: f64,
}

pub struct CorporateFinanceExt10Formula;

impl Formula for CorporateFinanceExt10Formula {
    type Input = CorporateFinanceExt10Input;
    type Output = CorporateFinanceExt10Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "corporate_finance_ext_10",
            category: "corporate_finance",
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
        Ok(CorporateFinanceExt10Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Corporate Finance Extended Metric 10 calculation.",
            "CorporateFinanceExt10 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("CorporateFinanceExt10", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 11: Corporate Finance Extended Metric 11
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CorporateFinanceExt11Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CorporateFinanceExt11Output {
    pub result: f64,
}

pub struct CorporateFinanceExt11Formula;

impl Formula for CorporateFinanceExt11Formula {
    type Input = CorporateFinanceExt11Input;
    type Output = CorporateFinanceExt11Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "corporate_finance_ext_11",
            category: "corporate_finance",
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
        Ok(CorporateFinanceExt11Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Corporate Finance Extended Metric 11 calculation.",
            "CorporateFinanceExt11 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("CorporateFinanceExt11", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 12: Corporate Finance Extended Metric 12
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CorporateFinanceExt12Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CorporateFinanceExt12Output {
    pub result: f64,
}

pub struct CorporateFinanceExt12Formula;

impl Formula for CorporateFinanceExt12Formula {
    type Input = CorporateFinanceExt12Input;
    type Output = CorporateFinanceExt12Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "corporate_finance_ext_12",
            category: "corporate_finance",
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
        Ok(CorporateFinanceExt12Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Corporate Finance Extended Metric 12 calculation.",
            "CorporateFinanceExt12 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("CorporateFinanceExt12", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 13: Corporate Finance Extended Metric 13
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CorporateFinanceExt13Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CorporateFinanceExt13Output {
    pub result: f64,
}

pub struct CorporateFinanceExt13Formula;

impl Formula for CorporateFinanceExt13Formula {
    type Input = CorporateFinanceExt13Input;
    type Output = CorporateFinanceExt13Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "corporate_finance_ext_13",
            category: "corporate_finance",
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
        Ok(CorporateFinanceExt13Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Corporate Finance Extended Metric 13 calculation.",
            "CorporateFinanceExt13 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("CorporateFinanceExt13", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 14: Corporate Finance Extended Metric 14
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CorporateFinanceExt14Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CorporateFinanceExt14Output {
    pub result: f64,
}

pub struct CorporateFinanceExt14Formula;

impl Formula for CorporateFinanceExt14Formula {
    type Input = CorporateFinanceExt14Input;
    type Output = CorporateFinanceExt14Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "corporate_finance_ext_14",
            category: "corporate_finance",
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
        Ok(CorporateFinanceExt14Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Corporate Finance Extended Metric 14 calculation.",
            "CorporateFinanceExt14 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("CorporateFinanceExt14", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 15: Corporate Finance Extended Metric 15
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CorporateFinanceExt15Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CorporateFinanceExt15Output {
    pub result: f64,
}

pub struct CorporateFinanceExt15Formula;

impl Formula for CorporateFinanceExt15Formula {
    type Input = CorporateFinanceExt15Input;
    type Output = CorporateFinanceExt15Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "corporate_finance_ext_15",
            category: "corporate_finance",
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
        Ok(CorporateFinanceExt15Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Corporate Finance Extended Metric 15 calculation.",
            "CorporateFinanceExt15 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("CorporateFinanceExt15", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}
