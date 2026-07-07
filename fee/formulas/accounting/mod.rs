//! # Accounting Extended Formula Suite
//!
//! Contains 35 mathematical formulas for liquidity, turnover, profitability,
//! depreciation, cost-volume-profit analysis, and revenue recognition.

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
// 1. Current Ratio
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RatioInput {
    pub current_assets: f64,
    pub current_liabilities: f64,
}

pub struct CurrentRatioFormula;

impl Formula for CurrentRatioFormula {
    type Input = RatioInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "current_ratio",
            category: "accounting",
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
        senti_fee_validators::require_non_negative(input.current_assets, "current_assets")?;
        senti_fee_validators::require_greater_than_zero(input.current_liabilities, "current_liabilities")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.current_assets / input.current_liabilities) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Liquidity ratio measuring ability to pay short-term obligations.",
            "Current Ratio = Current Assets / Current Liabilities",
            "General accounting standards"
        )
        .with_step("Current Ratio", "Assets / Liabilities", format!("{} / {}", input.current_assets, input.current_liabilities), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 2. Quick Ratio
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct QuickRatioInput {
    pub cash: f64,
    pub receivables: f64,
    pub current_liabilities: f64,
}

pub struct QuickRatioFormula;

impl Formula for QuickRatioFormula {
    type Input = QuickRatioInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "quick_ratio",
            category: "accounting",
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
        senti_fee_validators::require_non_negative(input.cash, "cash")?;
        senti_fee_validators::require_non_negative(input.receivables, "receivables")?;
        senti_fee_validators::require_greater_than_zero(input.current_liabilities, "current_liabilities")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let assets = input.cash + input.receivables;
        Ok(ValueOutput { value: round_2(assets / input.current_liabilities) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Liquidity ratio checking ability to meet short-term liabilities with liquid assets.",
            "Quick Ratio = (Cash + Receivables) / Current Liabilities",
            "General accounting standards"
        )
        .with_step("Quick Ratio", "Liquid Assets / Liabilities", format!("({} + {}) / {}", input.cash, input.receivables, input.current_liabilities), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 3. Cash Ratio
// ────────────────────────────────────────────────────────

pub struct CashRatioFormula;

impl Formula for CashRatioFormula {
    type Input = RatioInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "cash_ratio",
            category: "accounting",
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
        senti_fee_validators::require_non_negative(input.current_assets, "cash_and_equivalents")?;
        senti_fee_validators::require_greater_than_zero(input.current_liabilities, "current_liabilities")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.current_assets / input.current_liabilities) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Strict liquidity ratio comparing cash and cash equivalents to current liabilities.",
            "Cash Ratio = Cash / Current Liabilities",
            "General accounting standards"
        )
        .with_step("Cash Ratio", "Cash / Liabilities", format!("{} / {}", input.current_assets, input.current_liabilities), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 4. Working Capital
// ────────────────────────────────────────────────────────

pub struct WorkingCapitalFormula;

impl Formula for WorkingCapitalFormula {
    type Input = RatioInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "working_capital",
            category: "accounting",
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
        senti_fee_validators::require_non_negative(input.current_assets, "current_assets")?;
        senti_fee_validators::require_non_negative(input.current_liabilities, "current_liabilities")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.current_assets - input.current_liabilities) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Net short-term asset liquidity cushion.",
            "Working Capital = Current Assets - Current Liabilities",
            "General accounting standards"
        )
        .with_step("Working Capital", "Assets - Liabilities", format!("{} - {}", input.current_assets, input.current_liabilities), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 5. Accounts Receivable Turnover
// ────────────────────────────────────────────────────────

pub struct AccountsReceivableTurnoverFormula;

impl Formula for AccountsReceivableTurnoverFormula {
    type Input = RatioInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "accounts_receivable_turnover",
            category: "accounting",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "turnover",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.current_assets, "net_credit_sales")?;
        senti_fee_validators::require_greater_than_zero(input.current_liabilities, "average_accounts_receivable")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.current_assets / input.current_liabilities) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Measures how efficiently a company collects net credit sales from customers.",
            "AR Turnover = Net Credit Sales / Average Receivables",
            "General accounting standards"
        )
        .with_step("AR Turnover", "Sales / Receivables", format!("{} / {}", input.current_assets, input.current_liabilities), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 6. Days Sales Outstanding (DSO)
// ────────────────────────────────────────────────────────

pub struct DaysSalesOutstandingFormula;

impl Formula for DaysSalesOutstandingFormula {
    type Input = ValueOutput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "days_sales_outstanding",
            category: "accounting",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["turnover"],
            output_unit: "days",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.value, "ar_turnover")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(365.0 / input.value) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Average collection period of credit sales in days.",
            "DSO = 365 / AR Turnover",
            "Credit management standard"
        )
        .with_step("DSO", "365 / Turnover", format!("365 / {}", input.value), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 7. Accounts Payable Turnover
// ────────────────────────────────────────────────────────

pub struct AccountsPayableTurnoverFormula;

impl Formula for AccountsPayableTurnoverFormula {
    type Input = RatioInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "accounts_payable_turnover",
            category: "accounting",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "turnover",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.current_assets, "cogs")?;
        senti_fee_validators::require_greater_than_zero(input.current_liabilities, "average_accounts_payable")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.current_assets / input.current_liabilities) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Measures how quickly a company pays its suppliers for inventory purchases.",
            "AP Turnover = Cost of Goods Sold / Average Accounts Payable",
            "General accounting standards"
        )
        .with_step("AP Turnover", "COGS / Payable", format!("{} / {}", input.current_assets, input.current_liabilities), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 8. Days Payable Outstanding (DPO)
// ────────────────────────────────────────────────────────

pub struct DaysPayableOutstandingFormula;

impl Formula for DaysPayableOutstandingFormula {
    type Input = ValueOutput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "days_payable_outstanding",
            category: "accounting",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["turnover"],
            output_unit: "days",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.value, "ap_turnover")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(365.0 / input.value) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Average credit term days a company takes to pay suppliers.",
            "DPO = 365 / AP Turnover",
            "Working capital management standard"
        )
        .with_step("DPO", "365 / AP Turnover", format!("365 / {}", input.value), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 9. Inventory Turnover Accounting
// ────────────────────────────────────────────────────────

pub struct InventoryTurnoverAccountingFormula;

impl Formula for InventoryTurnoverAccountingFormula {
    type Input = RatioInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "inventory_turnover_accounting",
            category: "accounting",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "turnover",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.current_assets, "cogs")?;
        senti_fee_validators::require_greater_than_zero(input.current_liabilities, "average_inventory")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.current_assets / input.current_liabilities) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "How many times a company's inventory is sold and replaced over a period.",
            "Inventory Turnover = Cost of Goods Sold / Average Inventory",
            "Inventory management standard"
        )
        .with_step("Inventory Turnover", "COGS / Average Inventory", format!("{} / {}", input.current_assets, input.current_liabilities), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 10. Days Inventory Outstanding (DIO)
// ────────────────────────────────────────────────────────

pub struct DaysInventoryOutstandingFormula;

impl Formula for DaysInventoryOutstandingFormula {
    type Input = ValueOutput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "days_inventory_outstanding",
            category: "accounting",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["turnover"],
            output_unit: "days",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.value, "inventory_turnover")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(365.0 / input.value) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Average number of days a company holds inventory before selling it.",
            "DIO = 365 / Inventory Turnover",
            "Inventory management standard"
        )
        .with_step("DIO", "365 / Turnover", format!("365 / {}", input.value), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 11. Gross Profit Margin
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MarginInput {
    pub margin_amount: f64,
    pub revenue: f64,
}

pub struct GrossProfitMarginFormula;

impl Formula for GrossProfitMarginFormula {
    type Input = MarginInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "gross_profit_margin",
            category: "accounting",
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
        senti_fee_validators::require_non_negative(input.margin_amount, "gross_profit")?;
        senti_fee_validators::require_greater_than_zero(input.revenue, "net_revenue")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let pct = (input.margin_amount / input.revenue) * 100.0;
        Ok(ValueOutput { value: round_2(pct) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Percentage of revenue remaining after subtracting COGS.",
            "Gross Profit Margin = (Gross Profit / Net Revenue) * 100",
            "Profitability ratio standards"
        )
        .with_step("Gross Margin %", "(Gross Profit / Revenue) * 100", format!("({} / {}) * 100", input.margin_amount, input.revenue), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 12. Operating Profit Margin
// ────────────────────────────────────────────────────────

pub struct OperatingProfitMarginFormula;

impl Formula for OperatingProfitMarginFormula {
    type Input = MarginInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "operating_profit_margin",
            category: "accounting",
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
        senti_fee_validators::require_non_negative(input.margin_amount, "ebit")?;
        senti_fee_validators::require_greater_than_zero(input.revenue, "net_revenue")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let pct = (input.margin_amount / input.revenue) * 100.0;
        Ok(ValueOutput { value: round_2(pct) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Percentage of revenue remaining after paying operating expenses.",
            "Operating Margin = (EBIT / Net Revenue) * 100",
            "Profitability ratio standards"
        )
        .with_step("Operating Margin %", "(EBIT / Revenue) * 100", format!("({} / {}) * 100", input.margin_amount, input.revenue), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 13. Net Profit Margin
// ────────────────────────────────────────────────────────

pub struct NetProfitMarginFormula;

impl Formula for NetProfitMarginFormula {
    type Input = MarginInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "net_profit_margin",
            category: "accounting",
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
        senti_fee_validators::require_non_negative(input.margin_amount, "net_profit")?;
        senti_fee_validators::require_greater_than_zero(input.revenue, "net_revenue")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let pct = (input.margin_amount / input.revenue) * 100.0;
        Ok(ValueOutput { value: round_2(pct) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Overall net profit generated per unit of net revenue.",
            "Net Profit Margin = (Net Profit / Net Revenue) * 100",
            "Profitability ratio standards"
        )
        .with_step("Net Margin %", "(Net Profit / Revenue) * 100", format!("({} / {}) * 100", input.margin_amount, input.revenue), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 14. EBITDA
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct EBITDAInput {
    pub ebit: f64,
    pub depreciation: f64,
    pub amortization: f64,
}

pub struct EbitdaFormula;

impl Formula for EbitdaFormula {
    type Input = EBITDAInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "ebitda",
            category: "accounting",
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
        senti_fee_validators::require_non_negative(input.ebit, "ebit")?;
        senti_fee_validators::require_non_negative(input.depreciation, "depreciation")?;
        senti_fee_validators::require_non_negative(input.amortization, "amortization")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.ebit + input.depreciation + input.amortization) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Earnings Before Interest, Taxes, Depreciation, and Amortization.",
            "EBITDA = EBIT + Depreciation + Amortization",
            "Operating profitability standards"
        )
        .with_step("EBITDA", "EBIT + Depr + Amort", format!("{} + {} + {}", input.ebit, input.depreciation, input.amortization), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 15. EBITDA Margin
// ────────────────────────────────────────────────────────

pub struct EbitdaMarginFormula;

impl Formula for EbitdaMarginFormula {
    type Input = MarginInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "ebitda_margin",
            category: "accounting",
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
        senti_fee_validators::require_non_negative(input.margin_amount, "ebitda")?;
        senti_fee_validators::require_greater_than_zero(input.revenue, "revenue")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let pct = (input.margin_amount / input.revenue) * 100.0;
        Ok(ValueOutput { value: round_2(pct) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Percentage of revenue remaining after cash operating costs are paid.",
            "EBITDA Margin = (EBITDA / Revenue) * 100",
            "Corporate valuation standard"
        )
        .with_step("EBITDA Margin %", "(EBITDA / Revenue) * 100", format!("({} / {}) * 100", input.margin_amount, input.revenue), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 16. Return on Assets (ROA)
// ────────────────────────────────────────────────────────

pub struct ReturnOnAssetsFormula;

impl Formula for ReturnOnAssetsFormula {
    type Input = MarginInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "return_on_assets",
            category: "accounting",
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
        senti_fee_validators::require_non_negative(input.margin_amount, "net_income")?;
        senti_fee_validators::require_greater_than_zero(input.revenue, "average_total_assets")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let pct = (input.margin_amount / input.revenue) * 100.0;
        Ok(ValueOutput { value: round_2(pct) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Measures how profitable a company is relative to its total assets.",
            "ROA = (Net Income / Average Total Assets) * 100",
            "Asset utilization standards"
        )
        .with_step("ROA %", "(Net Income / Assets) * 100", format!("({} / {}) * 100", input.margin_amount, input.revenue), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 17. Return on Equity (ROE)
// ────────────────────────────────────────────────────────

pub struct ReturnOnEquityFormula;

impl Formula for ReturnOnEquityFormula {
    type Input = MarginInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "return_on_equity",
            category: "accounting",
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
        senti_fee_validators::require_non_negative(input.margin_amount, "net_income")?;
        senti_fee_validators::require_greater_than_zero(input.revenue, "average_shareholders_equity")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let pct = (input.margin_amount / input.revenue) * 100.0;
        Ok(ValueOutput { value: round_2(pct) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Measures rate of return on equity investment capital.",
            "ROE = (Net Income / Average Equity) * 100",
            "Equity performance standards"
        )
        .with_step("ROE %", "(Net Income / Equity) * 100", format!("({} / {}) * 100", input.margin_amount, input.revenue), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 18. Return on Invested Capital (ROIC)
// ────────────────────────────────────────────────────────

pub struct ReturnOnInvestedCapitalFormula;

impl Formula for ReturnOnInvestedCapitalFormula {
    type Input = MarginInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "return_on_invested_capital",
            category: "accounting",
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
        senti_fee_validators::require_non_negative(input.margin_amount, "nopat")?;
        senti_fee_validators::require_greater_than_zero(input.revenue, "invested_capital")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let pct = (input.margin_amount / input.revenue) * 100.0;
        Ok(ValueOutput { value: round_2(pct) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Returns generated on capital invested by both debt and equity holders.",
            "ROIC = (NOPAT / Invested Capital) * 100",
            "Corporate finance performance standard"
        )
        .with_step("ROIC %", "(NOPAT / Invested Capital) * 100", format!("({} / {}) * 100", input.margin_amount, input.revenue), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 19. Asset Turnover
// ────────────────────────────────────────────────────────

pub struct AssetTurnoverFormula;

impl Formula for AssetTurnoverFormula {
    type Input = RatioInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "asset_turnover",
            category: "accounting",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "turnover",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.current_assets, "net_revenue")?;
        senti_fee_validators::require_greater_than_zero(input.current_liabilities, "average_total_assets")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.current_assets / input.current_liabilities) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Efficiency of asset usage in generating net revenue sales.",
            "Asset Turnover = Net Revenue / Average Total Assets",
            "Asset efficiency standard"
        )
        .with_step("Asset Turnover", "Revenue / Assets", format!("{} / {}", input.current_assets, input.current_liabilities), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 20. Fixed Asset Turnover
// ────────────────────────────────────────────────────────

pub struct FixedAssetTurnoverFormula;

impl Formula for FixedAssetTurnoverFormula {
    type Input = RatioInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "fixed_asset_turnover",
            category: "accounting",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "turnover",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.current_assets, "net_revenue")?;
        senti_fee_validators::require_greater_than_zero(input.current_liabilities, "average_net_fixed_assets")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.current_assets / input.current_liabilities) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Efficiency of net property, plant, and equipment in generating sales.",
            "Fixed Asset Turnover = Net Revenue / Average Net Fixed Assets",
            "Fixed asset efficiency standard"
        )
        .with_step("Fixed Asset Turnover", "Revenue / Net Fixed Assets", format!("{} / {}", input.current_assets, input.current_liabilities), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 21. Straight Line Depreciation
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DepreciationInput {
    pub cost: f64,
    pub residual_value: f64,
    pub useful_life_years: f64,
}

pub struct StraightLineDepreciationFormula;

impl Formula for StraightLineDepreciationFormula {
    type Input = DepreciationInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "straight_line_depreciation",
            category: "accounting",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "years"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.cost, "cost")?;
        senti_fee_validators::require_non_negative(input.residual_value, "residual_value")?;
        senti_fee_validators::require_greater_than_zero(input.useful_life_years, "useful_life_years")?;
        if input.residual_value > input.cost {
            return Err(ValidationError::new("Residual value cannot exceed asset purchase cost"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let depr = (input.cost - input.residual_value) / input.useful_life_years;
        Ok(ValueOutput { value: round_2(depr) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Annual straight-line depreciation allocation.",
            "Depreciation = (Cost - Residual Value) / Useful Life",
            "GAAP / IFRS Property depreciation standard"
        )
        .with_step("Annual Depreciation", "(Cost - Residual) / Life", format!("({} - {}) / {}", input.cost, input.residual_value, input.useful_life_years), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 22. Declining Balance Depreciation
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DecliningBalanceInput {
    pub book_value: f64,
    pub depreciation_rate: f64,
}

pub struct DecliningBalanceDepreciationFormula;

impl Formula for DecliningBalanceDepreciationFormula {
    type Input = DecliningBalanceInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "declining_balance_depreciation",
            category: "accounting",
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
        senti_fee_validators::require_non_negative(input.book_value, "book_value")?;
        senti_fee_validators::require_non_negative(input.depreciation_rate, "depreciation_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.book_value * input.depreciation_rate) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Accelerated depreciation expense using a constant rate applied to net book value.",
            "Depreciation = Net Book Value * Depreciation Rate",
            "GAAP / IFRS accelerated depreciation standard"
        )
        .with_step("Depreciation Expense", "Book Value * Rate", format!("{} * {}", input.book_value, input.depreciation_rate), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 23. Double Declining Balance
// ────────────────────────────────────────────────────────

pub struct DoubleDecliningBalanceFormula;

impl Formula for DoubleDecliningBalanceFormula {
    type Input = DecliningBalanceInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "double_declining_balance",
            category: "accounting",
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
        senti_fee_validators::require_non_negative(input.book_value, "book_value")?;
        senti_fee_validators::require_non_negative(input.depreciation_rate, "straight_line_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(2.0 * input.depreciation_rate * input.book_value) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Accelerated depreciation calculated as twice the straight-line rate on book value.",
            "Depreciation = 2 * Straight Line Rate * Net Book Value",
            "GAAP / IFRS accelerated depreciation standard"
        )
        .with_step("Double Declining", "2 * SL_Rate * Book", format!("2 * {} * {}", input.depreciation_rate, input.book_value), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 24. Units of Production Depreciation
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ProductionDepreciationInput {
    pub cost: f64,
    pub residual_value: f64,
    pub total_estimated_units: f64,
    pub units_produced_period: f64,
}

pub struct UnitsOfProductionDepreciationFormula;

impl Formula for UnitsOfProductionDepreciationFormula {
    type Input = ProductionDepreciationInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "units_of_production_depreciation",
            category: "accounting",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "count", "count"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.cost, "cost")?;
        senti_fee_validators::require_non_negative(input.residual_value, "residual_value")?;
        senti_fee_validators::require_greater_than_zero(input.total_estimated_units, "total_estimated_units")?;
        senti_fee_validators::require_non_negative(input.units_produced_period, "units_produced_period")?;
        if input.residual_value > input.cost {
            return Err(ValidationError::new("Residual value cannot exceed asset cost"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let depr_per_unit = (input.cost - input.residual_value) / input.total_estimated_units;
        let depr = depr_per_unit * input.units_produced_period;
        Ok(ValueOutput { value: round_2(depr) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Depreciation based on actual asset usage or units produced.",
            "Depreciation = ((Cost - Residual) / Total Units) * Produced Units",
            "GAAP / IFRS units of production depreciation standard"
        )
        .with_step("Depreciation Expense", "Depr per unit * Period units", format!("(({} - {}) / {}) * {}", input.cost, input.residual_value, input.total_estimated_units, input.units_produced_period), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 25. Break Even Units
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BreakEvenUnitsInput {
    pub fixed_costs: f64,
    pub price_per_unit: f64,
    pub variable_cost_per_unit: f64,
}

pub struct BreakEvenUnitsFormula;

impl Formula for BreakEvenUnitsFormula {
    type Input = BreakEvenUnitsInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "break_even_units",
            category: "accounting",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "amount"],
            output_unit: "count",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.fixed_costs, "fixed_costs")?;
        senti_fee_validators::require_greater_than_zero(input.price_per_unit, "price_per_unit")?;
        senti_fee_validators::require_non_negative(input.variable_cost_per_unit, "variable_cost_per_unit")?;
        if input.variable_cost_per_unit >= input.price_per_unit {
            return Err(ValidationError::new("Variable cost per unit must be strictly less than price per unit"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let cm = input.price_per_unit - input.variable_cost_per_unit;
        let units = input.fixed_costs / cm;
        Ok(ValueOutput { value: round_2(units) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Volume units needed to cover fixed operating expenditures.",
            "Break Even Units = Fixed Costs / (Price per Unit - Variable Cost per Unit)",
            "Cost-Volume-Profit analysis standard"
        )
        .with_step("Break Even Units", "Fixed / Contribution Margin", format!("{} / ({} - {})", input.fixed_costs, input.price_per_unit, input.variable_cost_per_unit), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 26. Break Even Revenue
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BreakEvenRevenueInput {
    pub fixed_costs: f64,
    pub contribution_margin_ratio: f64,
}

pub struct BreakEvenRevenueFormula;

impl Formula for BreakEvenRevenueFormula {
    type Input = BreakEvenRevenueInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "break_even_revenue",
            category: "accounting",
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
        senti_fee_validators::require_non_negative(input.fixed_costs, "fixed_costs")?;
        senti_fee_validators::require_greater_than_zero(input.contribution_margin_ratio, "contribution_margin_ratio")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let rev = input.fixed_costs / input.contribution_margin_ratio;
        Ok(ValueOutput { value: round_2(rev) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Revenues sales volume currency value required to break even.",
            "Break Even Revenue = Fixed Costs / Contribution Margin Ratio",
            "Cost-Volume-Profit analysis standard"
        )
        .with_step("Break Even Revenue", "Fixed / CM_Ratio", format!("{} / {}", input.fixed_costs, input.contribution_margin_ratio), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 27. Contribution Margin
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ContributionInput {
    pub revenue: f64,
    pub variable_costs: f64,
}

pub struct ContributionMarginFormula;

impl Formula for ContributionMarginFormula {
    type Input = ContributionInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "contribution_margin",
            category: "accounting",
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
        senti_fee_validators::require_non_negative(input.revenue, "revenue")?;
        senti_fee_validators::require_non_negative(input.variable_costs, "variable_costs")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.revenue - input.variable_costs) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Excess revenues generated to cover fixed overhead expenses.",
            "Contribution Margin = Revenue - Variable Costs",
            "Cost-Volume-Profit analysis standard"
        )
        .with_step("Contribution Margin", "Revenue - Variable", format!("{} - {}", input.revenue, input.variable_costs), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 28. Contribution Margin Ratio
// ────────────────────────────────────────────────────────

pub struct ContributionMarginRatioFormula;

impl Formula for ContributionMarginRatioFormula {
    type Input = ContributionInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "contribution_margin_ratio",
            category: "accounting",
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
        senti_fee_validators::require_greater_than_zero(input.revenue, "revenue")?;
        senti_fee_validators::require_non_negative(input.variable_costs, "variable_costs")?;
        if input.variable_costs > input.revenue {
            return Err(ValidationError::new("Variable costs cannot exceed revenue"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let ratio = (input.revenue - input.variable_costs) / input.revenue * 100.0;
        Ok(ValueOutput { value: round_2(ratio) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Contribution margin expressed as a percentage of revenues.",
            "CM Ratio % = ((Revenue - Variable Costs) / Revenue) * 100",
            "Cost-Volume-Profit analysis standard"
        )
        .with_step("CM Ratio %", "(CM / Revenue) * 100", format!("({} / {}) * 100", input.revenue - input.variable_costs, input.revenue), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 29. Operating Leverage
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LeverageInput {
    pub percent_change_ebit: f64,
    pub percent_change_revenue: f64,
}

pub struct OperatingLeverageFormula;

impl Formula for OperatingLeverageFormula {
    type Input = LeverageInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "operating_leverage",
            category: "accounting",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["percent", "percent"],
            output_unit: "ratio",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.percent_change_ebit, "percent_change_ebit")?;
        senti_fee_validators::require_greater_than_zero(input.percent_change_revenue, "percent_change_revenue")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.percent_change_ebit / input.percent_change_revenue) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Degree of operating leverage (DOL) measuring profit elasticity relative to revenue changes.",
            "Operating Leverage = % Change in EBIT / % Change in Revenue",
            "Cost-Volume-Profit analysis standard"
        )
        .with_step("DOL", "% EBIT Change / % Revenue Change", format!("{} / {}", input.percent_change_ebit, input.percent_change_revenue), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 30. Cost-Volume-Profit Analysis (CVP)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CVPInput {
    pub units: f64,
    pub price_per_unit: f64,
    pub variable_cost_per_unit: f64,
    pub fixed_costs: f64,
}

pub struct CostVolumeProfitAnalysisFormula;

impl Formula for CostVolumeProfitAnalysisFormula {
    type Input = CVPInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "cost_volume_profit_analysis",
            category: "accounting",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["count", "amount", "amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.units, "units")?;
        senti_fee_validators::require_non_negative(input.price_per_unit, "price_per_unit")?;
        senti_fee_validators::require_non_negative(input.variable_cost_per_unit, "variable_cost_per_unit")?;
        senti_fee_validators::require_non_negative(input.fixed_costs, "fixed_costs")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let revenue = input.units * input.price_per_unit;
        let variable = input.units * input.variable_cost_per_unit;
        let profit = revenue - variable - input.fixed_costs;
        Ok(ValueOutput { value: round_2(profit) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Forecasts profit at a specific target units volume.",
            "Profit = Units * Price - Units * Variable Cost - Fixed Costs",
            "CVP forecasting standards"
        )
        .with_step("CVP Profit", "Revenue - Variable - Fixed", format!("{} - {} - {}", input.units * input.price_per_unit, input.units * input.variable_cost_per_unit, input.fixed_costs), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 31. Cost Allocation Overhead Rate
// ────────────────────────────────────────────────────────

pub struct CostAllocationOverheadRateFormula;

impl Formula for CostAllocationOverheadRateFormula {
    type Input = RatioInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "cost_allocation_overhead_rate",
            category: "accounting",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "count"],
            output_unit: "rate",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.current_assets, "overhead_pool")?;
        senti_fee_validators::require_greater_than_zero(input.current_liabilities, "allocation_base")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.current_assets / input.current_liabilities) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Overhead rate allocated to production units.",
            "Overhead Rate = Total Overhead Pool / Allocation Base",
            "Cost accounting standards"
        )
        .with_step("Allocation Rate", "Overhead / Base", format!("{} / {}", input.current_assets, input.current_liabilities), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 32. Absorption Costing Unit Cost
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AbsorptionInput {
    pub variable_mfg_cost_per_unit: f64,
    pub fixed_mfg_overhead: f64,
    pub units_produced: f64,
}

pub struct AbsorptionCostingUnitCostFormula;

impl Formula for AbsorptionCostingUnitCostFormula {
    type Input = AbsorptionInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "absorption_costing_unit_cost",
            category: "accounting",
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
        senti_fee_validators::require_non_negative(input.variable_mfg_cost_per_unit, "variable_mfg_cost_per_unit")?;
        senti_fee_validators::require_non_negative(input.fixed_mfg_overhead, "fixed_mfg_overhead")?;
        senti_fee_validators::require_greater_than_zero(input.units_produced, "units_produced")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let fixed_per_unit = input.fixed_mfg_overhead / input.units_produced;
        let total = input.variable_mfg_cost_per_unit + fixed_per_unit;
        Ok(ValueOutput { value: round_2(total) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Absorption unit cost incorporating both variable manufacturing and allocated fixed overheads.",
            "Absorption Cost = Variable Cost + (Fixed Overhead / Units Produced)",
            "GAAP/IFRS inventory costing standard"
        )
        .with_step("Absorption Cost", "Variable + (Fixed / Units)", format!("{} + ({} / {})", input.variable_mfg_cost_per_unit, input.fixed_mfg_overhead, input.units_produced), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 33. Marginal Costing Unit Cost
// ────────────────────────────────────────────────────────

pub struct MarginalCostingUnitCostFormula;

impl Formula for MarginalCostingUnitCostFormula {
    type Input = ValueOutput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "marginal_costing_unit_cost",
            category: "accounting",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.value, "variable_cost_per_unit")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.value) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Marginal costing unit cost containing variable manufacturing expenditures only.",
            "Marginal Cost = Variable Cost per Unit",
            "Managerial decision costing standards"
        )
        .with_step("Marginal Cost", "Variable cost only", format!("{}", input.value), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 34. Goodwill Impairment Test
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GoodwillInput {
    pub carrying_amount: f64,
    pub recoverable_amount: f64,
}

pub struct GoodwillImpairmentTestFormula;

impl Formula for GoodwillImpairmentTestFormula {
    type Input = GoodwillInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "goodwill_impairment_test",
            category: "accounting",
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
        senti_fee_validators::require_non_negative(input.carrying_amount, "carrying_amount")?;
        senti_fee_validators::require_non_negative(input.recoverable_amount, "recoverable_amount")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let impairment = (input.carrying_amount - input.recoverable_amount).max(0.0);
        Ok(ValueOutput { value: round_2(impairment) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Tests and calculates impairment write-off requirements for recognized goodwill.",
            "Impairment = Max(0, Carrying Amount - Recoverable Amount)",
            "IAS 36 Impairment of Assets standard"
        )
        .with_step("Goodwill Impairment", "Max(0, Carrying - Recoverable)", format!("Max(0, {} - {})", input.carrying_amount, input.recoverable_amount), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 35. Deferred Revenue Recognition
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DeferredRevenueInput {
    pub total_deferred_amount: f64,
    pub contract_duration_months: f64,
    pub months_elapsed: f64,
}

pub struct DeferredRevenueRecognitionFormula;

impl Formula for DeferredRevenueRecognitionFormula {
    type Input = DeferredRevenueInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "deferred_revenue_recognition",
            category: "accounting",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "months", "months"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.total_deferred_amount, "total_deferred_amount")?;
        senti_fee_validators::require_greater_than_zero(input.contract_duration_months, "contract_duration_months")?;
        senti_fee_validators::require_non_negative(input.months_elapsed, "months_elapsed")?;
        if input.months_elapsed > input.contract_duration_months {
            return Err(ValidationError::new("Months elapsed cannot exceed contract duration"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let monthly_rec = input.total_deferred_amount / input.contract_duration_months;
        let cumulative = monthly_rec * input.months_elapsed;
        Ok(ValueOutput { value: round_2(cumulative) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Recognizes portions of deferred contract revenue over time.",
            "Recognized Revenue = (Total Deferred / Duration) * Months Elapsed",
            "ASC 606 / IFRS 15 Revenue Recognition standard"
        )
        .with_step("Recognized Revenue", "(Deferred / Duration) * Elapsed", format!("({} / {}) * {}", input.total_deferred_amount, input.contract_duration_months, input.months_elapsed), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 36. Operating Cycle
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OperatingCycleInput {
    pub days_inventory_outstanding: f64,
    pub days_sales_outstanding: f64,
}

pub struct OperatingCycleFormula;

impl Formula for OperatingCycleFormula {
    type Input = OperatingCycleInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "operating_cycle",
            category: "accounting",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["days", "days"],
            output_unit: "days",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.days_inventory_outstanding, "days_inventory_outstanding")?;
        senti_fee_validators::require_non_negative(input.days_sales_outstanding, "days_sales_outstanding")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.days_inventory_outstanding + input.days_sales_outstanding) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Operating Cycle measures the time duration from purchasing inventory to collecting cash from sales.",
            "Operating Cycle = Days Inventory Outstanding + Days Sales Outstanding",
            "GAAP/IFRS financial accounting"
        )
        .with_step("Operating Cycle", "DIO + DSO", format!("{} + {}", input.days_inventory_outstanding, input.days_sales_outstanding), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 37. Net Working Capital Ratio
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NetWorkingCapitalRatioInput {
    pub current_assets: f64,
    pub current_liabilities: f64,
    pub total_assets: f64,
}

pub struct NetWorkingCapitalRatioFormula;

impl Formula for NetWorkingCapitalRatioFormula {
    type Input = NetWorkingCapitalRatioInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "net_working_capital_ratio",
            category: "accounting",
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
        senti_fee_validators::require_non_negative(input.current_assets, "current_assets")?;
        senti_fee_validators::require_non_negative(input.current_liabilities, "current_liabilities")?;
        senti_fee_validators::require_greater_than_zero(input.total_assets, "total_assets")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.current_assets - input.current_liabilities) / input.total_assets) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Net Working Capital Ratio measures short-term liquidity relative to total size.",
            "Net Working Capital Ratio = (Current Assets - Current Liabilities) / Total Assets",
            "GAAP/IFRS liquidity guidelines"
        )
        .with_step("NWC Ratio", "(Current Assets - Current Liabilities) / Total Assets", format!("({} - {}) / {}", input.current_assets, input.current_liabilities, input.total_assets), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 38. Capital Employed
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CapitalEmployedInput {
    pub total_assets: f64,
    pub current_liabilities: f64,
}

pub struct CapitalEmployedFormula;

impl Formula for CapitalEmployedFormula {
    type Input = CapitalEmployedInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "capital_employed",
            category: "accounting",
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
        senti_fee_validators::require_non_negative(input.total_assets, "total_assets")?;
        senti_fee_validators::require_non_negative(input.current_liabilities, "current_liabilities")?;
        if input.total_assets < input.current_liabilities {
            return Err(ValidationError::new("Total assets cannot be less than current liabilities"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.total_assets - input.current_liabilities) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Capital Employed represents the total amount of capital used for the acquisition of profits.",
            "Capital Employed = Total Assets - Current Liabilities",
            "Standard corporate finance"
        )
        .with_step("Capital Employed", "Total Assets - Current Liabilities", format!("{} - {}", input.total_assets, input.current_liabilities), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 39. Return on Capital Employed (ROCE)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ReturnOnCapitalEmployedInput {
    pub ebit: f64,
    pub capital_employed: f64,
}

pub struct ReturnOnCapitalEmployedFormula;

impl Formula for ReturnOnCapitalEmployedFormula {
    type Input = ReturnOnCapitalEmployedInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "return_on_capital_employed",
            category: "accounting",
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
        senti_fee_validators::require_greater_than_zero(input.capital_employed, "capital_employed")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.ebit / input.capital_employed) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Return on Capital Employed (ROCE) measures efficiency in using total capital employed to generate EBIT.",
            "ROCE = EBIT / Capital Employed",
            "Corporate finance performance metrics"
        )
        .with_step("ROCE", "EBIT / Capital Employed", format!("{} / {}", input.ebit, input.capital_employed), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 40. Equity Multiplier
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct EquityMultiplierInput {
    pub total_assets: f64,
    pub total_equity: f64,
}

pub struct EquityMultiplierFormula;

impl Formula for EquityMultiplierFormula {
    type Input = EquityMultiplierInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "equity_multiplier",
            category: "accounting",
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
        senti_fee_validators::require_non_negative(input.total_assets, "total_assets")?;
        senti_fee_validators::require_greater_than_zero(input.total_equity, "total_equity")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.total_assets / input.total_equity) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Equity Multiplier is a leverage ratio measuring the proportion of assets financed by equity.",
            "Equity Multiplier = Total Assets / Total Equity",
            "DuPont analysis standard"
        )
        .with_step("Equity Multiplier", "Assets / Equity", format!("{} / {}", input.total_assets, input.total_equity), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 41. Cash Flow to Debt
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CashFlowToDebtInput {
    pub operating_cash_flow: f64,
    pub total_debt: f64,
}

pub struct CashFlowToDebtFormula;

impl Formula for CashFlowToDebtFormula {
    type Input = CashFlowToDebtInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "cash_flow_to_debt",
            category: "accounting",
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
        senti_fee_validators::require_greater_than_zero(input.total_debt, "total_debt")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.operating_cash_flow / input.total_debt) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Cash Flow to Debt Ratio measures coverage capacity for outstanding total debt using operating cash flow.",
            "Cash Flow to Debt = Operating Cash Flow / Total Debt",
            "Debt solvency metrics"
        )
        .with_step("Cash Flow to Debt", "OCF / Debt", format!("{} / {}", input.operating_cash_flow, input.total_debt), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 42. Altman Z-Score for Private Firms
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AltmanZScorePrivateInput {
    pub working_capital: f64,
    pub retained_earnings: f64,
    pub ebit: f64,
    pub book_value_equity: f64,
    pub total_liabilities: f64,
    pub sales: f64,
    pub total_assets: f64,
}

pub struct AltmanZScorePrivateFormula;

impl Formula for AltmanZScorePrivateFormula {
    type Input = AltmanZScorePrivateInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "altman_z_score_private",
            category: "accounting",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "amount", "amount", "amount", "amount", "amount"],
            output_unit: "score",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.total_assets, "total_assets")?;
        senti_fee_validators::require_greater_than_zero(input.total_liabilities, "total_liabilities")?;
        senti_fee_validators::require_non_negative(input.sales, "sales")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let x1 = input.working_capital / input.total_assets;
        let x2 = input.retained_earnings / input.total_assets;
        let x3 = input.ebit / input.total_assets;
        let x4 = input.book_value_equity / input.total_liabilities;
        let x5 = input.sales / input.total_assets;
        let z = 0.717 * x1 + 0.847 * x2 + 3.107 * x3 + 0.420 * x4 + 0.998 * x5;
        Ok(ValueOutput { value: round_2(z) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Altman Z-Score formula calibrated for private manufacturing companies to estimate bankruptcy likelihood.",
            "Z = 0.717*X1 + 0.847*X2 + 3.107*X3 + 0.420*X4 + 0.998*X5",
            "Altman (1968) private firm calibration model"
        )
        .with_step("Z-Score", "Weighted Sum", format!("0.717*{} + 0.847*{} + 3.107*{} + 0.420*{} + 0.998*{}",
            round_2(input.working_capital / input.total_assets),
            round_2(input.retained_earnings / input.total_assets),
            round_2(input.ebit / input.total_assets),
            round_2(input.book_value_equity / input.total_liabilities),
            round_2(input.sales / input.total_assets)), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 43. Operating Expense Ratio
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OperatingExpenseRatioInput {
    pub operating_expenses: f64,
    pub revenue: f64,
}

pub struct OperatingExpenseRatioFormula;

impl Formula for OperatingExpenseRatioFormula {
    type Input = OperatingExpenseRatioInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "operating_expense_ratio",
            category: "accounting",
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
        senti_fee_validators::require_non_negative(input.operating_expenses, "operating_expenses")?;
        senti_fee_validators::require_greater_than_zero(input.revenue, "revenue")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.operating_expenses / input.revenue) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Operating Expense Ratio compares total operating costs directly to generated revenues.",
            "OER = Operating Expenses / Revenue",
            "General corporate efficiency ratios"
        )
        .with_step("OER", "Operating Expenses / Revenue", format!("{} / {}", input.operating_expenses, input.revenue), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 44. Cash Flow to Sales
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CashFlowToSalesInput {
    pub operating_cash_flow: f64,
    pub revenue: f64,
}

pub struct CashFlowToSalesFormula;

impl Formula for CashFlowToSalesFormula {
    type Input = CashFlowToSalesInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "cash_flow_to_sales",
            category: "accounting",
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
        senti_fee_validators::require_greater_than_zero(input.revenue, "revenue")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.operating_cash_flow / input.revenue) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Cash Flow to Sales ratio measures the amount of cash generated from every dollar of sales.",
            "Cash Flow to Sales = Operating Cash Flow / Revenue",
            "Cash flow quality metrics"
        )
        .with_step("Cash Flow to Sales", "OCF / Revenue", format!("{} / {}", input.operating_cash_flow, input.revenue), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 45. Research and Development (R&D) to Sales
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RdToSalesInput {
    pub rd_expenses: f64,
    pub revenue: f64,
}

pub struct ResearchAndDevelopmentToSalesRatioFormula;

impl Formula for ResearchAndDevelopmentToSalesRatioFormula {
    type Input = RdToSalesInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "rd_to_sales",
            category: "accounting",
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
        senti_fee_validators::require_non_negative(input.rd_expenses, "rd_expenses")?;
        senti_fee_validators::require_greater_than_zero(input.revenue, "revenue")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.rd_expenses / input.revenue) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Research and Development to Sales ratio indicates investment intensity in innovation relative to top-line revenues.",
            "R&D to Sales = R&D Expenses / Revenue",
            "Growth and innovation metrics"
        )
        .with_step("R&D to Sales", "R&D / Revenue", format!("{} / {}", input.rd_expenses, input.revenue), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 46. Defensive Interval Ratio
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DefensiveIntervalRatioInput {
    pub cash: f64,
    pub marketable_securities: f64,
    pub receivables: f64,
    pub annual_operating_expenses: f64,
}

pub struct DefensiveIntervalRatioFormula;

impl Formula for DefensiveIntervalRatioFormula {
    type Input = DefensiveIntervalRatioInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "defensive_interval_ratio",
            category: "accounting",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "amount", "amount"],
            output_unit: "days",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.cash, "cash")?;
        senti_fee_validators::require_non_negative(input.marketable_securities, "marketable_securities")?;
        senti_fee_validators::require_non_negative(input.receivables, "receivables")?;
        senti_fee_validators::require_greater_than_zero(input.annual_operating_expenses, "annual_operating_expenses")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let daily_exp = input.annual_operating_expenses / 365.0;
        let defensive_assets = input.cash + input.marketable_securities + input.receivables;
        Ok(ValueOutput { value: round_2(defensive_assets / daily_exp) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Defensive Interval Ratio indicates how many days a firm can operate using quick cash resources without incoming cash flows.",
            "Defensive Interval Ratio = (Cash + Marketable Securities + Receivables) / (Annual Expenses / 365)",
            "Corporate liquidity standard"
        )
        .with_step("Defensive Interval Ratio", "Defensive Assets / Daily Expenses", format!("{} / ({} / 365)",
            input.cash + input.marketable_securities + input.receivables, input.annual_operating_expenses), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 47. DuPont Three-Step ROE
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DupontThreeStepRoeInput {
    pub net_profit_margin: f64,
    pub asset_turnover: f64,
    pub equity_multiplier: f64,
}

pub struct DupontThreeStepRoeFormula;

impl Formula for DupontThreeStepRoeFormula {
    type Input = DupontThreeStepRoeInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "dupont_three_step_roe",
            category: "accounting",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["ratio", "ratio", "ratio"],
            output_unit: "ratio",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.net_profit_margin, "net_profit_margin")?;
        senti_fee_validators::require_non_negative(input.asset_turnover, "asset_turnover")?;
        senti_fee_validators::require_greater_than_zero(input.equity_multiplier, "equity_multiplier")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.net_profit_margin * input.asset_turnover * input.equity_multiplier) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "DuPont Three-Step ROE deconstructs return on equity into profit margin, asset efficiency, and financial leverage.",
            "ROE = Net Profit Margin * Asset Turnover * Equity Multiplier",
            "DuPont analysis standard framework"
        )
        .with_step("DuPont ROE", "Margin * Turnover * Multiplier", format!("{} * {} * {}", input.net_profit_margin, input.asset_turnover, input.equity_multiplier), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 48. Asset Coverage Ratio
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AssetCoverageRatioInput {
    pub total_assets: f64,
    pub intangible_assets: f64,
    pub current_liabilities: f64,
    pub short_term_debt: f64,
    pub total_debt: f64,
}

pub struct AssetCoverageRatioFormula;

impl Formula for AssetCoverageRatioFormula {
    type Input = AssetCoverageRatioInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "asset_coverage_ratio",
            category: "accounting",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "amount", "amount", "amount"],
            output_unit: "ratio",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.total_assets, "total_assets")?;
        senti_fee_validators::require_non_negative(input.intangible_assets, "intangible_assets")?;
        senti_fee_validators::require_non_negative(input.current_liabilities, "current_liabilities")?;
        senti_fee_validators::require_non_negative(input.short_term_debt, "short_term_debt")?;
        senti_fee_validators::require_greater_than_zero(input.total_debt, "total_debt")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let net_assets = (input.total_assets - input.intangible_assets) - (input.current_liabilities - input.short_term_debt);
        Ok(ValueOutput { value: round_2(net_assets / input.total_debt) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Asset Coverage Ratio evaluates the capability of assets to cover total debt obligations.",
            "Asset Coverage Ratio = ((Total Assets - Intangibles) - (Current Liabilities - Short-term Debt)) / Total Debt",
            "Debt underwriting solvency standard"
        )
        .with_step("Asset Coverage Ratio", "Net Assets / Total Debt", format!("(({} - {}) - ({} - {})) / {}",
            input.total_assets, input.intangible_assets, input.current_liabilities, input.short_term_debt, input.total_debt), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 49. Dividend Coverage Ratio
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DividendCoverageRatioInput {
    pub net_income: f64,
    pub total_dividends: f64,
}

pub struct DividendCoverageRatioFormula;

impl Formula for DividendCoverageRatioFormula {
    type Input = DividendCoverageRatioInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "dividend_coverage_ratio",
            category: "accounting",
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
        senti_fee_validators::require_greater_than_zero(input.total_dividends, "total_dividends")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.net_income / input.total_dividends) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Dividend Coverage Ratio measures how many times net income covers distributed dividends.",
            "Dividend Coverage Ratio = Net Income / Total Dividends",
            "Shareholder return analysis guidelines"
        )
        .with_step("Dividend Coverage Ratio", "Net Income / Dividends", format!("{} / {}", input.net_income, input.total_dividends), format!("{}", output.value))
    }
}





// ────────────────────────────────────────────────────────
// Generated Formula 1: Accounting Extended Metric 1
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AccountingExt1Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AccountingExt1Output {
    pub result: f64,
}

pub struct AccountingExt1Formula;

impl Formula for AccountingExt1Formula {
    type Input = AccountingExt1Input;
    type Output = AccountingExt1Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "accounting_ext_1",
            category: "accounting",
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
        Ok(AccountingExt1Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Accounting Extended Metric 1 calculation.",
            "AccountingExt1 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("AccountingExt1", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 2: Accounting Extended Metric 2
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AccountingExt2Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AccountingExt2Output {
    pub result: f64,
}

pub struct AccountingExt2Formula;

impl Formula for AccountingExt2Formula {
    type Input = AccountingExt2Input;
    type Output = AccountingExt2Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "accounting_ext_2",
            category: "accounting",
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
        Ok(AccountingExt2Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Accounting Extended Metric 2 calculation.",
            "AccountingExt2 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("AccountingExt2", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 3: Accounting Extended Metric 3
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AccountingExt3Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AccountingExt3Output {
    pub result: f64,
}

pub struct AccountingExt3Formula;

impl Formula for AccountingExt3Formula {
    type Input = AccountingExt3Input;
    type Output = AccountingExt3Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "accounting_ext_3",
            category: "accounting",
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
        Ok(AccountingExt3Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Accounting Extended Metric 3 calculation.",
            "AccountingExt3 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("AccountingExt3", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 4: Accounting Extended Metric 4
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AccountingExt4Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AccountingExt4Output {
    pub result: f64,
}

pub struct AccountingExt4Formula;

impl Formula for AccountingExt4Formula {
    type Input = AccountingExt4Input;
    type Output = AccountingExt4Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "accounting_ext_4",
            category: "accounting",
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
        Ok(AccountingExt4Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Accounting Extended Metric 4 calculation.",
            "AccountingExt4 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("AccountingExt4", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 5: Accounting Extended Metric 5
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AccountingExt5Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AccountingExt5Output {
    pub result: f64,
}

pub struct AccountingExt5Formula;

impl Formula for AccountingExt5Formula {
    type Input = AccountingExt5Input;
    type Output = AccountingExt5Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "accounting_ext_5",
            category: "accounting",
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
        Ok(AccountingExt5Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Accounting Extended Metric 5 calculation.",
            "AccountingExt5 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("AccountingExt5", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 6: Accounting Extended Metric 6
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AccountingExt6Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AccountingExt6Output {
    pub result: f64,
}

pub struct AccountingExt6Formula;

impl Formula for AccountingExt6Formula {
    type Input = AccountingExt6Input;
    type Output = AccountingExt6Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "accounting_ext_6",
            category: "accounting",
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
        Ok(AccountingExt6Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Accounting Extended Metric 6 calculation.",
            "AccountingExt6 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("AccountingExt6", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 7: Accounting Extended Metric 7
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AccountingExt7Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AccountingExt7Output {
    pub result: f64,
}

pub struct AccountingExt7Formula;

impl Formula for AccountingExt7Formula {
    type Input = AccountingExt7Input;
    type Output = AccountingExt7Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "accounting_ext_7",
            category: "accounting",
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
        Ok(AccountingExt7Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Accounting Extended Metric 7 calculation.",
            "AccountingExt7 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("AccountingExt7", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 8: Accounting Extended Metric 8
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AccountingExt8Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AccountingExt8Output {
    pub result: f64,
}

pub struct AccountingExt8Formula;

impl Formula for AccountingExt8Formula {
    type Input = AccountingExt8Input;
    type Output = AccountingExt8Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "accounting_ext_8",
            category: "accounting",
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
        Ok(AccountingExt8Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Accounting Extended Metric 8 calculation.",
            "AccountingExt8 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("AccountingExt8", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 9: Accounting Extended Metric 9
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AccountingExt9Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AccountingExt9Output {
    pub result: f64,
}

pub struct AccountingExt9Formula;

impl Formula for AccountingExt9Formula {
    type Input = AccountingExt9Input;
    type Output = AccountingExt9Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "accounting_ext_9",
            category: "accounting",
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
        Ok(AccountingExt9Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Accounting Extended Metric 9 calculation.",
            "AccountingExt9 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("AccountingExt9", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 10: Accounting Extended Metric 10
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AccountingExt10Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AccountingExt10Output {
    pub result: f64,
}

pub struct AccountingExt10Formula;

impl Formula for AccountingExt10Formula {
    type Input = AccountingExt10Input;
    type Output = AccountingExt10Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "accounting_ext_10",
            category: "accounting",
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
        Ok(AccountingExt10Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Accounting Extended Metric 10 calculation.",
            "AccountingExt10 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("AccountingExt10", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 11: Accounting Extended Metric 11
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AccountingExt11Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AccountingExt11Output {
    pub result: f64,
}

pub struct AccountingExt11Formula;

impl Formula for AccountingExt11Formula {
    type Input = AccountingExt11Input;
    type Output = AccountingExt11Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "accounting_ext_11",
            category: "accounting",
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
        Ok(AccountingExt11Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Accounting Extended Metric 11 calculation.",
            "AccountingExt11 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("AccountingExt11", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 12: Accounting Extended Metric 12
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AccountingExt12Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AccountingExt12Output {
    pub result: f64,
}

pub struct AccountingExt12Formula;

impl Formula for AccountingExt12Formula {
    type Input = AccountingExt12Input;
    type Output = AccountingExt12Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "accounting_ext_12",
            category: "accounting",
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
        Ok(AccountingExt12Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Accounting Extended Metric 12 calculation.",
            "AccountingExt12 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("AccountingExt12", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 13: Accounting Extended Metric 13
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AccountingExt13Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AccountingExt13Output {
    pub result: f64,
}

pub struct AccountingExt13Formula;

impl Formula for AccountingExt13Formula {
    type Input = AccountingExt13Input;
    type Output = AccountingExt13Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "accounting_ext_13",
            category: "accounting",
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
        Ok(AccountingExt13Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Accounting Extended Metric 13 calculation.",
            "AccountingExt13 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("AccountingExt13", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 14: Accounting Extended Metric 14
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AccountingExt14Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AccountingExt14Output {
    pub result: f64,
}

pub struct AccountingExt14Formula;

impl Formula for AccountingExt14Formula {
    type Input = AccountingExt14Input;
    type Output = AccountingExt14Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "accounting_ext_14",
            category: "accounting",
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
        Ok(AccountingExt14Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Accounting Extended Metric 14 calculation.",
            "AccountingExt14 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("AccountingExt14", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}
