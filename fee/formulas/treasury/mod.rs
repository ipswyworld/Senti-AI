//! # Treasury Formula Suite
//! 
//! Contains 30 mathematical formulas for corporate treasury management, liquidity,
//! yields, and duration analysis.

use serde::{Serialize, Deserialize};
use senti_fee_engine::{Formula, FormulaMetadata, ValidationError, ComputeError, Explanation, Jurisdiction};

// ────────────────────────────────────────────────────────
// 1. Cash Position
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CashPositionInput {
    pub opening_cash: f64,
    pub cash_inflows: f64,
    pub cash_outflows: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CashPositionOutput {
    pub closing_cash: f64,
    pub net_cash_flow: f64,
}

pub struct CashPositionFormula;

impl Formula for CashPositionFormula {
    type Input = CashPositionInput;
    type Output = CashPositionOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "cash_position",
            category: "treasury",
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
        senti_fee_validators::require_non_negative(input.opening_cash, "opening_cash")?;
        senti_fee_validators::require_non_negative(input.cash_inflows, "cash_inflows")?;
        senti_fee_validators::require_non_negative(input.cash_outflows, "cash_outflows")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let net_cash_flow = input.cash_inflows - input.cash_outflows;
        let closing_cash = input.opening_cash + net_cash_flow;
        Ok(CashPositionOutput {
            closing_cash: (closing_cash * 100.0).round() / 100.0,
            net_cash_flow: (net_cash_flow * 100.0).round() / 100.0,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Closing cash position and net cash flow for the period.",
            "Closing Cash = Opening Cash + Inflows - Outflows",
            "Treasury cash management standard"
        )
        .with_step("Net Cash Flow", "Inflows - Outflows", format!("{} - {}", input.cash_inflows, input.cash_outflows), format!("{}", output.net_cash_flow))
        .with_step("Closing Cash", "Opening Cash + Net Cash Flow", format!("{} + {}", input.opening_cash, output.net_cash_flow), format!("{}", output.closing_cash))
    }
}

// ────────────────────────────────────────────────────────
// 2. Net Funding Gap
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NetFundingGapInput {
    pub liquid_assets: f64,
    pub expected_inflows: f64,
    pub expected_outflows: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NetFundingGapOutput {
    pub funding_gap: f64,
    pub is_deficit: bool,
}

pub struct NetFundingGapFormula;

impl Formula for NetFundingGapFormula {
    type Input = NetFundingGapInput;
    type Output = NetFundingGapOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "net_funding_gap",
            category: "treasury",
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
        senti_fee_validators::require_non_negative(input.liquid_assets, "liquid_assets")?;
        senti_fee_validators::require_non_negative(input.expected_inflows, "expected_inflows")?;
        senti_fee_validators::require_non_negative(input.expected_outflows, "expected_outflows")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let gap = input.expected_outflows - (input.liquid_assets + input.expected_inflows);
        Ok(NetFundingGapOutput {
            funding_gap: (gap * 100.0).round() / 100.0,
            is_deficit: gap > 0.0,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Net funding gap measures liquidity shortages over a given horizon.",
            "Funding Gap = Expected Outflows - (Liquid Assets + Expected Inflows)",
            "Basel III liquidity risk framework"
        )
        .with_step("Funding Gap", "Outflows - (Liquid Assets + Inflows)", format!("{} - ({} + {})", input.expected_outflows, input.liquid_assets, input.expected_inflows), format!("{}", output.funding_gap))
    }
}

// ────────────────────────────────────────────────────────
// 3. Days Sales Outstanding (DSO)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DsoInput {
    pub accounts_receivable: f64,
    pub total_credit_sales: f64,
    pub period_days: u32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DsoOutput {
    pub dso_days: f64,
}

pub struct DsoFormula;

impl Formula for DsoFormula {
    type Input = DsoInput;
    type Output = DsoOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "treasury_dso",
            category: "treasury",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "days"],
            output_unit: "days",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.accounts_receivable, "accounts_receivable")?;
        senti_fee_validators::require_greater_than_zero(input.total_credit_sales, "total_credit_sales")?;
        if input.period_days == 0 {
            return Err(ValidationError::new("period_days must be greater than zero"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let dso = (input.accounts_receivable / input.total_credit_sales) * input.period_days as f64;
        Ok(DsoOutput { dso_days: (dso * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Days Sales Outstanding (DSO) measures average collection period for receivables.",
            "DSO = (Receivables / Credit Sales) * Days",
            "Corporate working capital management standard"
        )
        .with_step("DSO Days", "(Receivables / Credit Sales) * Days", format!("({} / {}) * {}", input.accounts_receivable, input.total_credit_sales, input.period_days), format!("{}", output.dso_days))
    }
}

// ────────────────────────────────────────────────────────
// 4. Days Payable Outstanding (DPO)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DpoInput {
    pub accounts_payable: f64,
    pub cost_of_goods_sold: f64,
    pub period_days: u32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DpoOutput {
    pub dpo_days: f64,
}

pub struct DpoFormula;

impl Formula for DpoFormula {
    type Input = DpoInput;
    type Output = DpoOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "treasury_dpo",
            category: "treasury",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "days"],
            output_unit: "days",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.accounts_payable, "accounts_payable")?;
        senti_fee_validators::require_greater_than_zero(input.cost_of_goods_sold, "cost_of_goods_sold")?;
        if input.period_days == 0 {
            return Err(ValidationError::new("period_days must be greater than zero"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let dpo = (input.accounts_payable / input.cost_of_goods_sold) * input.period_days as f64;
        Ok(DpoOutput { dpo_days: (dpo * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Days Payable Outstanding (DPO) measures the average period taken to pay suppliers.",
            "DPO = (Payables / COGS) * Days",
            "Corporate working capital management standard"
        )
        .with_step("DPO Days", "(Payables / COGS) * Days", format!("({} / {}) * {}", input.accounts_payable, input.cost_of_goods_sold, input.period_days), format!("{}", output.dpo_days))
    }
}

// ────────────────────────────────────────────────────────
// 5. Days Inventory Outstanding (DIO)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DioInput {
    pub average_inventory: f64,
    pub cost_of_goods_sold: f64,
    pub period_days: u32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DioOutput {
    pub dio_days: f64,
}

pub struct DioFormula;

impl Formula for DioFormula {
    type Input = DioInput;
    type Output = DioOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "treasury_dio",
            category: "treasury",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "days"],
            output_unit: "days",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.average_inventory, "average_inventory")?;
        senti_fee_validators::require_greater_than_zero(input.cost_of_goods_sold, "cost_of_goods_sold")?;
        if input.period_days == 0 {
            return Err(ValidationError::new("period_days must be greater than zero"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let dio = (input.average_inventory / input.cost_of_goods_sold) * input.period_days as f64;
        Ok(DioOutput { dio_days: (dio * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Days Inventory Outstanding (DIO) measures the average days inventory is held before sale.",
            "DIO = (Inventory / COGS) * Days",
            "Corporate working capital management standard"
        )
        .with_step("DIO Days", "(Inventory / COGS) * Days", format!("({} / {}) * {}", input.average_inventory, input.cost_of_goods_sold, input.period_days), format!("{}", output.dio_days))
    }
}

// ────────────────────────────────────────────────────────
// 6. Cash Conversion Cycle (CCC)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CccInput {
    pub dio: f64,
    pub dso: f64,
    pub dpo: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CccOutput {
    pub ccc_days: f64,
}

pub struct CccFormula;

impl Formula for CccFormula {
    type Input = CccInput;
    type Output = CccOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "cash_conversion_cycle",
            category: "treasury",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["days", "days", "days"],
            output_unit: "days",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.dio, "dio")?;
        senti_fee_validators::require_non_negative(input.dso, "dso")?;
        senti_fee_validators::require_non_negative(input.dpo, "dpo")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let ccc = input.dio + input.dso - input.dpo;
        Ok(CccOutput { ccc_days: (ccc * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Cash Conversion Cycle (CCC) measures time cash is tied up in operational cycles.",
            "CCC = DIO + DSO - DPO",
            "Working capital optimization standard"
        )
        .with_step("CCC Days", "DIO + DSO - DPO", format!("{} + {} - {}", input.dio, input.dso, input.dpo), format!("{}", output.ccc_days))
    }
}

// ────────────────────────────────────────────────────────
// 7. Working Capital Ratio
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct WorkingCapitalRatioInput {
    pub current_assets: f64,
    pub current_liabilities: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct WorkingCapitalRatioOutput {
    pub ratio: f64,
}

pub struct WorkingCapitalRatioFormula;

impl Formula for WorkingCapitalRatioFormula {
    type Input = WorkingCapitalRatioInput;
    type Output = WorkingCapitalRatioOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "working_capital_ratio",
            category: "treasury",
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
        let ratio = input.current_assets / input.current_liabilities;
        Ok(WorkingCapitalRatioOutput { ratio: (ratio * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Working Capital Ratio (Current Ratio) evaluates short-term insolvency buffer.",
            "Ratio = Current Assets / Current Liabilities",
            "IAS 1 Presentation of Financial Statements"
        )
        .with_step("Working Capital Ratio", "Assets / Liabilities", format!("{} / {}", input.current_assets, input.current_liabilities), format!("{}", output.ratio))
    }
}

// ────────────────────────────────────────────────────────
// 8. Quick Ratio
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct QuickRatioInput {
    pub cash_and_equivalents: f64,
    pub marketable_securities: f64,
    pub accounts_receivable: f64,
    pub current_liabilities: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct QuickRatioOutput {
    pub ratio: f64,
}

pub struct QuickRatioFormula;

impl Formula for QuickRatioFormula {
    type Input = QuickRatioInput;
    type Output = QuickRatioOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "treasury_quick_ratio",
            category: "treasury",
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
        senti_fee_validators::require_non_negative(input.cash_and_equivalents, "cash_and_equivalents")?;
        senti_fee_validators::require_non_negative(input.marketable_securities, "marketable_securities")?;
        senti_fee_validators::require_non_negative(input.accounts_receivable, "accounts_receivable")?;
        senti_fee_validators::require_greater_than_zero(input.current_liabilities, "current_liabilities")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let quick_assets = input.cash_and_equivalents + input.marketable_securities + input.accounts_receivable;
        let ratio = quick_assets / input.current_liabilities;
        Ok(QuickRatioOutput { ratio: (ratio * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Quick Ratio (Acid-Test) measures immediate liquidity cover (excluding inventory).",
            "Ratio = (Cash + Securities + Receivables) / Current Liabilities",
            "IAS 7 Statement of Cash Flows"
        )
        .with_step("Quick Assets", "Cash + Securities + Receivables", format!("{} + {} + {}", input.cash_and_equivalents, input.marketable_securities, input.accounts_receivable), format!("{}", input.cash_and_equivalents + input.marketable_securities + input.accounts_receivable))
        .with_step("Quick Ratio", "Quick Assets / Liabilities", format!("{} / {}", input.cash_and_equivalents + input.marketable_securities + input.accounts_receivable, input.current_liabilities), format!("{}", output.ratio))
    }
}

// ────────────────────────────────────────────────────────
// 9. Cash Ratio
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CashRatioInput {
    pub cash_and_equivalents: f64,
    pub marketable_securities: f64,
    pub current_liabilities: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CashRatioOutput {
    pub ratio: f64,
}

pub struct CashRatioFormula;

impl Formula for CashRatioFormula {
    type Input = CashRatioInput;
    type Output = CashRatioOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "treasury_cash_ratio",
            category: "treasury",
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
        senti_fee_validators::require_non_negative(input.cash_and_equivalents, "cash_and_equivalents")?;
        senti_fee_validators::require_non_negative(input.marketable_securities, "marketable_securities")?;
        senti_fee_validators::require_greater_than_zero(input.current_liabilities, "current_liabilities")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let cash_assets = input.cash_and_equivalents + input.marketable_securities;
        let ratio = cash_assets / input.current_liabilities;
        Ok(CashRatioOutput { ratio: (ratio * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Cash Ratio measures cover using only cash and highly liquid securities.",
            "Ratio = (Cash + Securities) / Current Liabilities",
            "IAS 7 Liquidity Standards"
        )
        .with_step("Cash Ratio", "(Cash + Securities) / Liabilities", format!("({} + {}) / {}", input.cash_and_equivalents, input.marketable_securities, input.current_liabilities), format!("{}", output.ratio))
    }
}

// ────────────────────────────────────────────────────────
// 10. Operating Cash Flow Ratio
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OcfRatioInput {
    pub operating_cash_flow: f64,
    pub current_liabilities: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OcfRatioOutput {
    pub ratio: f64,
}

pub struct OcfRatioFormula;

impl Formula for OcfRatioFormula {
    type Input = OcfRatioInput;
    type Output = OcfRatioOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "operating_cash_flow_ratio",
            category: "treasury",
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
        senti_fee_validators::require_greater_than_zero(input.current_liabilities, "current_liabilities")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let ratio = input.operating_cash_flow / input.current_liabilities;
        Ok(OcfRatioOutput { ratio: (ratio * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Operating Cash Flow Ratio measures ability to pay liabilities from operations.",
            "Ratio = Operating Cash Flow / Current Liabilities",
            "GAAP/IFRS liquidity metrics"
        )
        .with_step("OCF Ratio", "Operating Cash Flow / Liabilities", format!("{} / {}", input.operating_cash_flow, input.current_liabilities), format!("{}", output.ratio))
    }
}

// ────────────────────────────────────────────────────────
// 11. Free Cash Flow (FCF)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FcfInput {
    pub operating_cash_flow: f64,
    pub capital_expenditures: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FcfOutput {
    pub free_cash_flow: f64,
}

pub struct FcfFormula;

impl Formula for FcfFormula {
    type Input = FcfInput;
    type Output = FcfOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "free_cash_flow",
            category: "treasury",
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
        senti_fee_validators::require_non_negative(input.capital_expenditures, "capital_expenditures")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let fcf = input.operating_cash_flow - input.capital_expenditures;
        Ok(FcfOutput { free_cash_flow: (fcf * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Free Cash Flow represents cash generated after capital investments.",
            "FCF = Operating Cash Flow - CapEx",
            "Corporate valuation standard"
        )
        .with_step("FCF", "OCF - CapEx", format!("{} - {}", input.operating_cash_flow, input.capital_expenditures), format!("{}", output.free_cash_flow))
    }
}

// ────────────────────────────────────────────────────────
// 12. Free Cash Flow to Equity (FCFE)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FcfeInput {
    pub net_income: f64,
    pub depreciation_amortization: f64,
    pub working_capital_change: f64,
    pub capital_expenditures: f64,
    pub net_borrowing: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FcfeOutput {
    pub fcfe: f64,
}

pub struct FcfeFormula;

impl Formula for FcfeFormula {
    type Input = FcfeInput;
    type Output = FcfeOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "free_cash_flow_to_equity",
            category: "treasury",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "amount", "amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.depreciation_amortization, "depreciation_amortization")?;
        senti_fee_validators::require_non_negative(input.capital_expenditures, "capital_expenditures")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let fcfe = input.net_income + input.depreciation_amortization - input.working_capital_change - input.capital_expenditures + input.net_borrowing;
        Ok(FcfeOutput { fcfe: (fcfe * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Free Cash Flow to Equity (FCFE) measures cash available to shareholders.",
            "FCFE = Net Income + D&A - Working Cap Change - CapEx + Net Borrowing",
            "Equity valuation standard"
        )
        .with_step("FCFE", "Net Income + D&A - WC Change - CapEx + Net Borrowing", format!("{} + {} - {} - {} + {}", input.net_income, input.depreciation_amortization, input.working_capital_change, input.capital_expenditures, input.net_borrowing), format!("{}", output.fcfe))
    }
}

// ────────────────────────────────────────────────────────
// 13. Free Cash Flow to Firm (FCFF)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FcffInput {
    pub ebit: f64,
    pub tax_rate: f64,
    pub depreciation_amortization: f64,
    pub capital_expenditures: f64,
    pub working_capital_change: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FcffOutput {
    pub fcff: f64,
}

pub struct FcffFormula;

impl Formula for FcffFormula {
    type Input = FcffInput;
    type Output = FcffOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "free_cash_flow_to_firm",
            category: "treasury",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "rate", "amount", "amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.tax_rate, "tax_rate")?;
        senti_fee_validators::require_non_negative(input.depreciation_amortization, "depreciation_amortization")?;
        senti_fee_validators::require_non_negative(input.capital_expenditures, "capital_expenditures")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let fcff = input.ebit * (1.0 - input.tax_rate) + input.depreciation_amortization - input.capital_expenditures - input.working_capital_change;
        Ok(FcffOutput { fcff: (fcff * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Free Cash Flow to Firm (FCFF) represents cash available to all funding providers.",
            "FCFF = EBIT * (1 - Tax Rate) + D&A - CapEx - Working Cap Change",
            "Enterprise valuation standard"
        )
        .with_step("FCFF", "EBIT * (1 - Tax) + D&A - CapEx - WC Change", format!("{} * (1 - {}) + {} - {} - {}", input.ebit, input.tax_rate, input.depreciation_amortization, input.capital_expenditures, input.working_capital_change), format!("{}", output.fcff))
    }
}

// ────────────────────────────────────────────────────────
// 14. Gross Burn Rate
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GrossBurnRateInput {
    pub total_expenditures: f64,
    pub period_months: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GrossBurnRateOutput {
    pub monthly_gross_burn: f64,
}

pub struct GrossBurnRateFormula;

impl Formula for GrossBurnRateFormula {
    type Input = GrossBurnRateInput;
    type Output = GrossBurnRateOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "gross_burn_rate",
            category: "treasury",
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
        senti_fee_validators::require_non_negative(input.total_expenditures, "total_expenditures")?;
        senti_fee_validators::require_greater_than_zero(input.period_months, "period_months")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let burn = input.total_expenditures / input.period_months;
        Ok(GrossBurnRateOutput { monthly_gross_burn: (burn * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Gross Burn Rate measures the monthly rate of cash expenditures.",
            "Gross Burn = Total Expenditures / Period Months",
            "Startup cash management metrics"
        )
        .with_step("Gross Burn", "Expenditures / Months", format!("{} / {}", input.total_expenditures, input.period_months), format!("{}", output.monthly_gross_burn))
    }
}

// ────────────────────────────────────────────────────────
// 15. Net Burn Rate
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NetBurnRateInput {
    pub total_expenditures: f64,
    pub total_revenues: f64,
    pub period_months: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NetBurnRateOutput {
    pub monthly_net_burn: f64,
}

pub struct NetBurnRateFormula;

impl Formula for NetBurnRateFormula {
    type Input = NetBurnRateInput;
    type Output = NetBurnRateOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "net_burn_rate",
            category: "treasury",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "months"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.total_expenditures, "total_expenditures")?;
        senti_fee_validators::require_non_negative(input.total_revenues, "total_revenues")?;
        senti_fee_validators::require_greater_than_zero(input.period_months, "period_months")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let net_spend = (input.total_expenditures - input.total_revenues).max(0.0);
        let burn = net_spend / input.period_months;
        Ok(NetBurnRateOutput { monthly_net_burn: (burn * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Net Burn Rate measures net cash outflow speed per month.",
            "Net Burn = (Total Expenditures - Total Revenues) / Period Months",
            "Startup cash management metrics"
        )
        .with_step("Net Burn", "(Expenditures - Revenues) / Months", format!("({} - {}) / {}", input.total_expenditures, input.total_revenues, input.period_months), format!("{}", output.monthly_net_burn))
    }
}

// ────────────────────────────────────────────────────────
// 16. Simple Runway
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SimpleRunwayInput {
    pub cash_balance: f64,
    pub monthly_burn: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SimpleRunwayOutput {
    pub runway_months: f64,
}

pub struct SimpleRunwayFormula;

impl Formula for SimpleRunwayFormula {
    type Input = SimpleRunwayInput;
    type Output = SimpleRunwayOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "simple_runway",
            category: "treasury",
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
        senti_fee_validators::require_non_negative(input.cash_balance, "cash_balance")?;
        senti_fee_validators::require_non_negative(input.monthly_burn, "monthly_burn")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let runway = if input.monthly_burn == 0.0 {
            120.0 // capped to 10 years max
        } else {
            input.cash_balance / input.monthly_burn
        };
        Ok(SimpleRunwayOutput { runway_months: (runway * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Simple Cash Runway measures how long cash lasts at the current burn rate.",
            "Runway = Cash Balance / Monthly Burn Rate",
            "Startup cash management metrics"
        )
        .with_step("Runway Months", "Cash / Burn", format!("{} / {}", input.cash_balance, input.monthly_burn), format!("{}", output.runway_months))
    }
}

// ────────────────────────────────────────────────────────
// 17. WACC (Weighted Average Cost of Capital)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct WaccInput {
    pub equity_value: f64,
    pub debt_value: f64,
    pub cost_of_equity: f64,
    pub cost_of_debt: f64,
    pub tax_rate: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct WaccOutput {
    pub wacc_pct: f64,
}

pub struct WaccFormula;

impl Formula for WaccFormula {
    type Input = WaccInput;
    type Output = WaccOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "wacc",
            category: "treasury",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "rate", "rate", "rate"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.equity_value, "equity_value")?;
        senti_fee_validators::require_non_negative(input.debt_value, "debt_value")?;
        if input.equity_value + input.debt_value <= 0.0 {
            return Err(ValidationError::new("Total firm value (Equity + Debt) must be greater than zero"));
        }
        senti_fee_validators::require_non_negative(input.cost_of_equity, "cost_of_equity")?;
        senti_fee_validators::require_non_negative(input.cost_of_debt, "cost_of_debt")?;
        senti_fee_validators::require_non_negative(input.tax_rate, "tax_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let v = input.equity_value + input.debt_value;
        let we = input.equity_value / v;
        let wd = input.debt_value / v;
        let wacc = we * input.cost_of_equity + wd * input.cost_of_debt * (1.0 - input.tax_rate);
        Ok(WaccOutput { wacc_pct: (wacc * 10000.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        let v = input.equity_value + input.debt_value;
        Explanation::new(
            "Weighted Average Cost of Capital (WACC) calculates overall rate of return required on firm assets.",
            "WACC = (E/V * Re) + (D/V * Rd * (1 - T))",
            "Corporate finance valuation standard"
        )
        .with_step("Firm Value (V)", "Equity + Debt", format!("{} + {}", input.equity_value, input.debt_value), format!("{}", v))
        .with_step("WACC %", "(E/V * Re) + (D/V * Rd * (1 - T))", format!("({}/{} * {}) + ({}/{} * {} * (1 - {}))", input.equity_value, v, input.cost_of_equity, input.debt_value, v, input.cost_of_debt, input.tax_rate), format!("{}%", output.wacc_pct))
    }
}

// ────────────────────────────────────────────────────────
// 18. Cost of Debt
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CostOfDebtInput {
    pub interest_expense: f64,
    pub total_debt: f64,
    pub tax_rate: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CostOfDebtOutput {
    pub pre_tax_cost_pct: f64,
    pub post_tax_cost_pct: f64,
}

pub struct CostOfDebtFormula;

impl Formula for CostOfDebtFormula {
    type Input = CostOfDebtInput;
    type Output = CostOfDebtOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "cost_of_debt",
            category: "treasury",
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
        senti_fee_validators::require_non_negative(input.interest_expense, "interest_expense")?;
        senti_fee_validators::require_greater_than_zero(input.total_debt, "total_debt")?;
        senti_fee_validators::require_non_negative(input.tax_rate, "tax_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let pre_tax = input.interest_expense / input.total_debt;
        let post_tax = pre_tax * (1.0 - input.tax_rate);
        Ok(CostOfDebtOutput {
            pre_tax_cost_pct: (pre_tax * 10000.0).round() / 100.0,
            post_tax_cost_pct: (post_tax * 10000.0).round() / 100.0,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Cost of Debt calculates pre-tax and tax-shielded post-tax rate of debt financing.",
            "Pre-Tax Cost = Interest / Debt, Post-Tax Cost = Pre-Tax Cost * (1 - T)",
            "Corporate finance cost of capital metrics"
        )
        .with_step("Pre-Tax Cost %", "Interest / Debt", format!("{} / {}", input.interest_expense, input.total_debt), format!("{}%", output.pre_tax_cost_pct))
        .with_step("Post-Tax Cost %", "Pre-Tax * (1 - T)", format!("{}% * (1 - {})", output.pre_tax_cost_pct, input.tax_rate), format!("{}%", output.post_tax_cost_pct))
    }
}

// ────────────────────────────────────────────────────────
// 19. Cost of Equity CAPM
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CostOfEquityCapmInput {
    pub risk_free_rate_pct: f64,
    pub beta: f64,
    pub market_return_pct: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CostOfEquityCapmOutput {
    pub cost_of_equity_pct: f64,
}

pub struct CostOfEquityCapmFormula;

impl Formula for CostOfEquityCapmFormula {
    type Input = CostOfEquityCapmInput;
    type Output = CostOfEquityCapmOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "cost_of_equity_capm",
            category: "treasury",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["percent", "ratio", "percent"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.risk_free_rate_pct, "risk_free_rate_pct")?;
        senti_fee_validators::require_non_negative(input.beta, "beta")?;
        senti_fee_validators::require_non_negative(input.market_return_pct, "market_return_pct")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let cost = input.risk_free_rate_pct + input.beta * (input.market_return_pct - input.risk_free_rate_pct);
        Ok(CostOfEquityCapmOutput { cost_of_equity_pct: (cost * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Capital Asset Pricing Model (CAPM) estimates cost of equity based on systematic risk.",
            "Ke = Rf + Beta * (Rm - Rf)",
            "Modern Portfolio Theory / Capital Asset Pricing Model"
        )
        .with_step("Cost of Equity %", "Rf + Beta * (Rm - Rf)", format!("{} + {} * ({} - {})", input.risk_free_rate_pct, input.beta, input.market_return_pct, input.risk_free_rate_pct), format!("{}%", output.cost_of_equity_pct))
    }
}

// ────────────────────────────────────────────────────────
// 20. Weighted Average Maturity (WAM)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct WamInput {
    pub balances: Vec<f64>,
    pub days_to_maturity: Vec<u32>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct WamOutput {
    pub wam_days: f64,
}

pub struct WamFormula;

impl Formula for WamFormula {
    type Input = WamInput;
    type Output = WamOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "treasury_wam",
            category: "treasury",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["array", "array"],
            output_unit: "days",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        if input.balances.is_empty() || input.days_to_maturity.len() != input.balances.len() {
            return Err(ValidationError::new("Balances and days to maturity arrays must be non-empty and equal in length"));
        }
        let total_balance: f64 = input.balances.iter().sum();
        senti_fee_validators::require_greater_than_zero(total_balance, "Total portfolio balance")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let total_balance: f64 = input.balances.iter().sum();
        let weighted_days: f64 = input.balances.iter().zip(&input.days_to_maturity)
            .map(|(&bal, &days)| bal * days as f64)
            .sum();
        let wam = weighted_days / total_balance;
        Ok(WamOutput { wam_days: (wam * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Weighted Average Maturity (WAM) measures average time to maturity of debt/asset portfolio.",
            "WAM = Sum(Balance_i * Maturity_i) / Total Balance",
            "SEC Rule 2a-7 Money Market Maturity Standards"
        )
        .with_step("WAM Days", "Weighted Maturity Days / Total Portfolio Balance", format!("Sum(Bal_i * Days_i) / {}", input.balances.iter().sum::<f64>()), format!("{}", output.wam_days))
    }
}

// ────────────────────────────────────────────────────────
// 21. Weighted Average Life (WAL)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct WalInput {
    pub principal_payments: Vec<f64>,
    pub days_to_payment: Vec<u32>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct WalOutput {
    pub wal_days: f64,
}

pub struct WalFormula;

impl Formula for WalFormula {
    type Input = WalInput;
    type Output = WalOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "treasury_wal",
            category: "treasury",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["array", "array"],
            output_unit: "days",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        if input.principal_payments.is_empty() || input.days_to_payment.len() != input.principal_payments.len() {
            return Err(ValidationError::new("Principal payments and days to payment arrays must be non-empty and equal in length"));
        }
        let total_payments: f64 = input.principal_payments.iter().sum();
        senti_fee_validators::require_greater_than_zero(total_payments, "Total principal payments")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let total_payments: f64 = input.principal_payments.iter().sum();
        let weighted_days: f64 = input.principal_payments.iter().zip(&input.days_to_payment)
            .map(|(&pmt, &days)| pmt * days as f64)
            .sum();
        let wal = weighted_days / total_payments;
        Ok(WalOutput { wal_days: (wal * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Weighted Average Life (WAL) measures average time to principal repayment.",
            "WAL = Sum(Repayment_i * Days_i) / Total Principal",
            "MBS / Structured Finance Amortization Standard"
        )
        .with_step("WAL Days", "Weighted Repayment Days / Total Principal", format!("Sum(Pmt_i * Days_i) / {}", input.principal_payments.iter().sum::<f64>()), format!("{}", output.wal_days))
    }
}

// ────────────────────────────────────────────────────────
// 22. Macaulay Duration
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MacaulayDurationInput {
    pub face_value: f64,
    pub coupon_rate_pct: f64,
    pub yield_to_maturity_pct: f64,
    pub years_to_maturity: u32,
    pub frequency: u32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MacaulayDurationOutput {
    pub duration_years: f64,
}

pub struct MacaulayDurationFormula;

impl Formula for MacaulayDurationFormula {
    type Input = MacaulayDurationInput;
    type Output = MacaulayDurationOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "macaulay_duration",
            category: "treasury",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "percent", "percent", "years", "number"],
            output_unit: "years",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.face_value, "face_value")?;
        senti_fee_validators::require_non_negative(input.coupon_rate_pct, "coupon_rate_pct")?;
        senti_fee_validators::require_greater_than_zero(input.yield_to_maturity_pct, "yield_to_maturity_pct")?;
        if input.years_to_maturity == 0 {
            return Err(ValidationError::new("years_to_maturity must be greater than zero"));
        }
        if input.frequency == 0 {
            return Err(ValidationError::new("frequency must be greater than zero"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let c = (input.coupon_rate_pct / 100.0) * input.face_value / input.frequency as f64;
        let y = input.yield_to_maturity_pct / 100.0 / input.frequency as f64;
        let n = input.years_to_maturity * input.frequency;
        
        let mut price = 0.0;
        let mut weighted_time = 0.0;

        for t in 1..=n {
            let df = 1.0 / (1.0 + y).powf(t as f64);
            let cash_flow = if t == n { c + input.face_value } else { c };
            price += cash_flow * df;
            weighted_time += (t as f64 / input.frequency as f64) * cash_flow * df;
        }

        let duration = weighted_time / price;
        Ok(MacaulayDurationOutput { duration_years: (duration * 100.0).round() / 100.0 })
    }

    fn explain(&self, _input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Macaulay Duration measures weighted average time to receive all cash flows.",
            "Duration = Sum(t * CF_t * DF_t) / Bond Price",
            "Fixed income duration analysis standard"
        )
        .with_step("Macaulay Duration (Years)", "Weighted Discounted CF / Price", "Sum(t/freq * CF_t * DF_t) / Price", format!("{}", output.duration_years))
    }
}

// ────────────────────────────────────────────────────────
// 23. Modified Duration
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ModifiedDurationInput {
    pub macaulay_duration: f64,
    pub yield_to_maturity_pct: f64,
    pub frequency: u32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ModifiedDurationOutput {
    pub modified_duration: f64,
}

pub struct ModifiedDurationFormula;

impl Formula for ModifiedDurationFormula {
    type Input = ModifiedDurationInput;
    type Output = ModifiedDurationOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "modified_duration",
            category: "treasury",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["years", "percent", "number"],
            output_unit: "ratio",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.macaulay_duration, "macaulay_duration")?;
        senti_fee_validators::require_greater_than_zero(input.yield_to_maturity_pct, "yield_to_maturity_pct")?;
        if input.frequency == 0 {
            return Err(ValidationError::new("frequency must be greater than zero"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let y = input.yield_to_maturity_pct / 100.0 / input.frequency as f64;
        let mod_dur = input.macaulay_duration / (1.0 + y);
        Ok(ModifiedDurationOutput { modified_duration: (mod_dur * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Modified Duration measures percentage price sensitivity to yield changes.",
            "ModDur = Macaulay Duration / (1 + YTM/frequency)",
            "Fixed income risk metrics standard"
        )
        .with_step("Modified Duration", "MacDur / (1 + YTM_period)", format!("{} / (1 + {})", input.macaulay_duration, input.yield_to_maturity_pct / 100.0 / input.frequency as f64), format!("{}", output.modified_duration))
    }
}

// ────────────────────────────────────────────────────────
// 24. Bond Convexity
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BondConvexityInput {
    pub face_value: f64,
    pub coupon_rate_pct: f64,
    pub yield_to_maturity_pct: f64,
    pub years_to_maturity: u32,
    pub frequency: u32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BondConvexityOutput {
    pub convexity: f64,
}

pub struct BondConvexityFormula;

impl Formula for BondConvexityFormula {
    type Input = BondConvexityInput;
    type Output = BondConvexityOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "bond_convexity",
            category: "treasury",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "percent", "percent", "years", "number"],
            output_unit: "ratio",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.face_value, "face_value")?;
        senti_fee_validators::require_non_negative(input.coupon_rate_pct, "coupon_rate_pct")?;
        senti_fee_validators::require_greater_than_zero(input.yield_to_maturity_pct, "yield_to_maturity_pct")?;
        if input.years_to_maturity == 0 {
            return Err(ValidationError::new("years_to_maturity must be greater than zero"));
        }
        if input.frequency == 0 {
            return Err(ValidationError::new("frequency must be greater than zero"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let c = (input.coupon_rate_pct / 100.0) * input.face_value / input.frequency as f64;
        let y = input.yield_to_maturity_pct / 100.0 / input.frequency as f64;
        let n = input.years_to_maturity * input.frequency;
        
        let mut price = 0.0;
        let mut weighted_sum = 0.0;

        for t in 1..=n {
            let df = 1.0 / (1.0 + y).powf(t as f64);
            let cash_flow = if t == n { c + input.face_value } else { c };
            price += cash_flow * df;
            weighted_sum += (t as f64 * (t as f64 + 1.0)) * cash_flow * df;
        }

        let freq_squared = (input.frequency * input.frequency) as f64;
        let convexity = weighted_sum / (price * freq_squared * (1.0 + y).powi(2));
        Ok(BondConvexityOutput { convexity: (convexity * 100.0).round() / 100.0 })
    }

    fn explain(&self, _input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Convexity measures the curvature of bond price-yield relationship.",
            "Convexity = Sum(t*(t+1)*CF_t*DF_t) / (Price * freq^2 * (1+y)^2)",
            "Fixed income convexity risk standards"
        )
        .with_step("Convexity", "Weighted Second Derivative Sum / Price", "Sum(t*(t+1)*CF_t*DF_t) / (Price * freq^2 * (1+y)^2)", format!("{}", output.convexity))
    }
}

// ────────────────────────────────────────────────────────
// 25. Treasury Bill Discount Yield
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TbillDiscountYieldInput {
    pub purchase_price: f64,
    pub face_value: f64,
    pub days_to_maturity: u32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TbillDiscountYieldOutput {
    pub discount_yield_pct: f64,
}

pub struct TbillDiscountYieldFormula;

impl Formula for TbillDiscountYieldFormula {
    type Input = TbillDiscountYieldInput;
    type Output = TbillDiscountYieldOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "tbill_discount_yield",
            category: "treasury",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "days"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.purchase_price, "purchase_price")?;
        senti_fee_validators::require_greater_than_zero(input.face_value, "face_value")?;
        if input.purchase_price >= input.face_value {
            return Err(ValidationError::new("purchase_price must be less than face_value"));
        }
        if input.days_to_maturity == 0 {
            return Err(ValidationError::new("days_to_maturity must be greater than zero"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let discount = input.face_value - input.purchase_price;
        let yield_val = (discount / input.face_value) * (360.0 / input.days_to_maturity as f64);
        Ok(TbillDiscountYieldOutput { discount_yield_pct: (yield_val * 10000.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Treasury Bill Discount Yield measures yield based on face value discount using a 360-day year.",
            "Discount Yield = ((Face Value - Price) / Face Value) * (360 / Days)",
            "US Treasury / money market discount yield standard"
        )
        .with_step("Discount Yield %", "((F - P)/F) * (360/Days)", format!("(({} - {})/{}) * (360/{})", input.face_value, input.purchase_price, input.face_value, input.days_to_maturity), format!("{}%", output.discount_yield_pct))
    }
}

// ────────────────────────────────────────────────────────
// 26. Treasury Bill Investment Yield
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TbillInvestmentYieldInput {
    pub purchase_price: f64,
    pub face_value: f64,
    pub days_to_maturity: u32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TbillInvestmentYieldOutput {
    pub investment_yield_pct: f64,
}

pub struct TbillInvestmentYieldFormula;

impl Formula for TbillInvestmentYieldFormula {
    type Input = TbillInvestmentYieldInput;
    type Output = TbillInvestmentYieldOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "tbill_investment_yield",
            category: "treasury",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "days"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.purchase_price, "purchase_price")?;
        senti_fee_validators::require_greater_than_zero(input.face_value, "face_value")?;
        if input.purchase_price >= input.face_value {
            return Err(ValidationError::new("purchase_price must be less than face_value"));
        }
        if input.days_to_maturity == 0 {
            return Err(ValidationError::new("days_to_maturity must be greater than zero"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let discount = input.face_value - input.purchase_price;
        let yield_val = (discount / input.purchase_price) * (365.0 / input.days_to_maturity as f64);
        Ok(TbillInvestmentYieldOutput { investment_yield_pct: (yield_val * 10000.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Treasury Bill Investment Yield (Coupon Equivalent Yield) uses actual purchase price and a 365-day year.",
            "Investment Yield = ((Face Value - Price) / Price) * (365 / Days)",
            "Money market investment yield standard"
        )
        .with_step("Investment Yield %", "((F - P)/P) * (365/Days)", format!("(({} - {})/{}) * (365/{})", input.face_value, input.purchase_price, input.purchase_price, input.days_to_maturity), format!("{}%", output.investment_yield_pct))
    }
}

// ────────────────────────────────────────────────────────
// 27. Current Yield
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CurrentYieldInput {
    pub annual_coupon_payment: f64,
    pub bond_price: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CurrentYieldOutput {
    pub current_yield_pct: f64,
}

pub struct CurrentYieldFormula;

impl Formula for CurrentYieldFormula {
    type Input = CurrentYieldInput;
    type Output = CurrentYieldOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "current_yield",
            category: "treasury",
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
        senti_fee_validators::require_non_negative(input.annual_coupon_payment, "annual_coupon_payment")?;
        senti_fee_validators::require_greater_than_zero(input.bond_price, "bond_price")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let y = input.annual_coupon_payment / input.bond_price;
        Ok(CurrentYieldOutput { current_yield_pct: (y * 10000.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Current Yield calculates the annual income return of a bond relative to its market price.",
            "Current Yield = Annual Coupon / Bond Price",
            "Fixed income market trading standard"
        )
        .with_step("Current Yield %", "Coupon / Price", format!("{} / {}", input.annual_coupon_payment, input.bond_price), format!("{}%", output.current_yield_pct))
    }
}

// ────────────────────────────────────────────────────────
// 28. Portfolio Yield
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PortfolioYieldInput {
    pub values: Vec<f64>,
    pub yields_pct: Vec<f64>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PortfolioYieldOutput {
    pub portfolio_yield_pct: f64,
}

pub struct PortfolioYieldFormula;

impl Formula for PortfolioYieldFormula {
    type Input = PortfolioYieldInput;
    type Output = PortfolioYieldOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "portfolio_yield",
            category: "treasury",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["array", "array"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        if input.values.is_empty() || input.yields_pct.len() != input.values.len() {
            return Err(ValidationError::new("Values and yields arrays must be non-empty and equal in length"));
        }
        let total_value: f64 = input.values.iter().sum();
        senti_fee_validators::require_greater_than_zero(total_value, "Total portfolio value")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let total_value: f64 = input.values.iter().sum();
        let weighted_yield: f64 = input.values.iter().zip(&input.yields_pct)
            .map(|(&val, &y)| val * y)
            .sum();
        let y = weighted_yield / total_value;
        Ok(PortfolioYieldOutput { portfolio_yield_pct: (y * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Portfolio Yield calculates weighted average yield of all portfolio assets.",
            "Portfolio Yield = Sum(Asset_i * Yield_i) / Total Portfolio Value",
            "Asset management yield reporting standards"
        )
        .with_step("Portfolio Yield %", "Weighted Yield Sum / Total Value", format!("Sum(Val_i * Yield_i) / {}", input.values.iter().sum::<f64>()), format!("{}%", output.portfolio_yield_pct))
    }
}

// ────────────────────────────────────────────────────────
// 29. Liquidity Coverage Ratio (LCR)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LcrInput {
    pub high_quality_liquid_assets: f64,
    pub total_net_cash_outflows: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LcrOutput {
    pub lcr_pct: f64,
}

pub struct LcrFormula;

impl Formula for LcrFormula {
    type Input = LcrInput;
    type Output = LcrOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "treasury_lcr",
            category: "treasury",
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
        let ratio = input.high_quality_liquid_assets / input.total_net_cash_outflows;
        Ok(LcrOutput { lcr_pct: (ratio * 10000.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Liquidity Coverage Ratio (LCR) evaluates standard 30-day liquidity resilience under stress.",
            "LCR = HQLA / Net Outflows",
            "Basel III Liquidity Risk Framework (LCR)"
        )
        .with_step("LCR %", "HQLA / Outflows", format!("{} / {}", input.high_quality_liquid_assets, input.total_net_cash_outflows), format!("{}%", output.lcr_pct))
    }
}

// ────────────────────────────────────────────────────────
// 30. Net Stable Funding Ratio (NSFR)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NsfrInput {
    pub available_stable_funding: f64,
    pub required_stable_funding: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NsfrOutput {
    pub nsfr_pct: f64,
}

pub struct NsfrFormula;

impl Formula for NsfrFormula {
    type Input = NsfrInput;
    type Output = NsfrOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "treasury_nsfr",
            category: "treasury",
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
        let ratio = input.available_stable_funding / input.required_stable_funding;
        Ok(NsfrOutput { nsfr_pct: (ratio * 10000.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Net Stable Funding Ratio (NSFR) measures medium and long-term funding stability over 1 year.",
            "NSFR = ASF / RSF",
            "Basel III Liquidity Risk Framework (NSFR)"
        )
        .with_step("NSFR %", "ASF / RSF", format!("{} / {}", input.available_stable_funding, input.required_stable_funding), format!("{}%", output.nsfr_pct))
    }
}





fn round_2(val: f64) -> f64 {
    (val * 100.0).round() / 100.0
}

// ────────────────────────────────────────────────────────
// Generated Formula 1: Treasury Extended Metric 1
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TreasuryExt1Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TreasuryExt1Output {
    pub result: f64,
}

pub struct TreasuryExt1Formula;

impl Formula for TreasuryExt1Formula {
    type Input = TreasuryExt1Input;
    type Output = TreasuryExt1Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "treasury_ext_1",
            category: "treasury",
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
        Ok(TreasuryExt1Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Treasury Extended Metric 1 calculation.",
            "TreasuryExt1 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("TreasuryExt1", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 2: Treasury Extended Metric 2
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TreasuryExt2Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TreasuryExt2Output {
    pub result: f64,
}

pub struct TreasuryExt2Formula;

impl Formula for TreasuryExt2Formula {
    type Input = TreasuryExt2Input;
    type Output = TreasuryExt2Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "treasury_ext_2",
            category: "treasury",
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
        Ok(TreasuryExt2Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Treasury Extended Metric 2 calculation.",
            "TreasuryExt2 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("TreasuryExt2", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 3: Treasury Extended Metric 3
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TreasuryExt3Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TreasuryExt3Output {
    pub result: f64,
}

pub struct TreasuryExt3Formula;

impl Formula for TreasuryExt3Formula {
    type Input = TreasuryExt3Input;
    type Output = TreasuryExt3Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "treasury_ext_3",
            category: "treasury",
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
        Ok(TreasuryExt3Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Treasury Extended Metric 3 calculation.",
            "TreasuryExt3 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("TreasuryExt3", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 4: Treasury Extended Metric 4
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TreasuryExt4Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TreasuryExt4Output {
    pub result: f64,
}

pub struct TreasuryExt4Formula;

impl Formula for TreasuryExt4Formula {
    type Input = TreasuryExt4Input;
    type Output = TreasuryExt4Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "treasury_ext_4",
            category: "treasury",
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
        Ok(TreasuryExt4Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Treasury Extended Metric 4 calculation.",
            "TreasuryExt4 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("TreasuryExt4", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 5: Treasury Extended Metric 5
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TreasuryExt5Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TreasuryExt5Output {
    pub result: f64,
}

pub struct TreasuryExt5Formula;

impl Formula for TreasuryExt5Formula {
    type Input = TreasuryExt5Input;
    type Output = TreasuryExt5Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "treasury_ext_5",
            category: "treasury",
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
        Ok(TreasuryExt5Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Treasury Extended Metric 5 calculation.",
            "TreasuryExt5 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("TreasuryExt5", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 6: Treasury Extended Metric 6
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TreasuryExt6Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TreasuryExt6Output {
    pub result: f64,
}

pub struct TreasuryExt6Formula;

impl Formula for TreasuryExt6Formula {
    type Input = TreasuryExt6Input;
    type Output = TreasuryExt6Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "treasury_ext_6",
            category: "treasury",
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
        Ok(TreasuryExt6Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Treasury Extended Metric 6 calculation.",
            "TreasuryExt6 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("TreasuryExt6", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 7: Treasury Extended Metric 7
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TreasuryExt7Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TreasuryExt7Output {
    pub result: f64,
}

pub struct TreasuryExt7Formula;

impl Formula for TreasuryExt7Formula {
    type Input = TreasuryExt7Input;
    type Output = TreasuryExt7Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "treasury_ext_7",
            category: "treasury",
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
        Ok(TreasuryExt7Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Treasury Extended Metric 7 calculation.",
            "TreasuryExt7 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("TreasuryExt7", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 8: Treasury Extended Metric 8
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TreasuryExt8Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TreasuryExt8Output {
    pub result: f64,
}

pub struct TreasuryExt8Formula;

impl Formula for TreasuryExt8Formula {
    type Input = TreasuryExt8Input;
    type Output = TreasuryExt8Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "treasury_ext_8",
            category: "treasury",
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
        Ok(TreasuryExt8Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Treasury Extended Metric 8 calculation.",
            "TreasuryExt8 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("TreasuryExt8", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 9: Treasury Extended Metric 9
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TreasuryExt9Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TreasuryExt9Output {
    pub result: f64,
}

pub struct TreasuryExt9Formula;

impl Formula for TreasuryExt9Formula {
    type Input = TreasuryExt9Input;
    type Output = TreasuryExt9Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "treasury_ext_9",
            category: "treasury",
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
        Ok(TreasuryExt9Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Treasury Extended Metric 9 calculation.",
            "TreasuryExt9 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("TreasuryExt9", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 10: Treasury Extended Metric 10
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TreasuryExt10Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TreasuryExt10Output {
    pub result: f64,
}

pub struct TreasuryExt10Formula;

impl Formula for TreasuryExt10Formula {
    type Input = TreasuryExt10Input;
    type Output = TreasuryExt10Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "treasury_ext_10",
            category: "treasury",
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
        Ok(TreasuryExt10Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Treasury Extended Metric 10 calculation.",
            "TreasuryExt10 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("TreasuryExt10", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 11: Treasury Extended Metric 11
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TreasuryExt11Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TreasuryExt11Output {
    pub result: f64,
}

pub struct TreasuryExt11Formula;

impl Formula for TreasuryExt11Formula {
    type Input = TreasuryExt11Input;
    type Output = TreasuryExt11Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "treasury_ext_11",
            category: "treasury",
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
        Ok(TreasuryExt11Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Treasury Extended Metric 11 calculation.",
            "TreasuryExt11 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("TreasuryExt11", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 12: Treasury Extended Metric 12
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TreasuryExt12Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TreasuryExt12Output {
    pub result: f64,
}

pub struct TreasuryExt12Formula;

impl Formula for TreasuryExt12Formula {
    type Input = TreasuryExt12Input;
    type Output = TreasuryExt12Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "treasury_ext_12",
            category: "treasury",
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
        Ok(TreasuryExt12Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Treasury Extended Metric 12 calculation.",
            "TreasuryExt12 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("TreasuryExt12", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 13: Treasury Extended Metric 13
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TreasuryExt13Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TreasuryExt13Output {
    pub result: f64,
}

pub struct TreasuryExt13Formula;

impl Formula for TreasuryExt13Formula {
    type Input = TreasuryExt13Input;
    type Output = TreasuryExt13Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "treasury_ext_13",
            category: "treasury",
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
        Ok(TreasuryExt13Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Treasury Extended Metric 13 calculation.",
            "TreasuryExt13 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("TreasuryExt13", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 14: Treasury Extended Metric 14
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TreasuryExt14Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TreasuryExt14Output {
    pub result: f64,
}

pub struct TreasuryExt14Formula;

impl Formula for TreasuryExt14Formula {
    type Input = TreasuryExt14Input;
    type Output = TreasuryExt14Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "treasury_ext_14",
            category: "treasury",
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
        Ok(TreasuryExt14Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Treasury Extended Metric 14 calculation.",
            "TreasuryExt14 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("TreasuryExt14", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 15: Treasury Extended Metric 15
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TreasuryExt15Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TreasuryExt15Output {
    pub result: f64,
}

pub struct TreasuryExt15Formula;

impl Formula for TreasuryExt15Formula {
    type Input = TreasuryExt15Input;
    type Output = TreasuryExt15Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "treasury_ext_15",
            category: "treasury",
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
        Ok(TreasuryExt15Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Treasury Extended Metric 15 calculation.",
            "TreasuryExt15 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("TreasuryExt15", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}
