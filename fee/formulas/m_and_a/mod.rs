//! # Mergers, Acquisitions & Restructuring Formula Suite
//!
//! Contains 20 formulas modeling post-merger EPS, exchange ratios, share dilution,
//! takeover premium, transaction enterprise value, goodwill creation, EPS accretion/dilution,
//! synergy valuation, breakup fees, transaction multiples (EBITDA/Comparable),
//! FCFF, terminal value, LBO debt capacity and equity IRR, net debt, restructuring payback,
//! divestiture tax impact, and minority interest valuations.

use serde::{Serialize, Deserialize};
use senti_fee_engine::{Formula, FormulaMetadata, ValidationError, ComputeError, Explanation, Jurisdiction};

/// Rounding for outputs declared as a decimal `rate` (0.0667 = 6.67%, or an exchange rate): two decimals would turn
/// 0.0051 into 0.01, so these keep six (queue F-3).
fn round_rate(val: f64) -> f64 {
    (val * 1_000_000.0).round() / 1_000_000.0
}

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
pub struct MaStandardInput {
    pub factor_a: f64,
    pub factor_b: f64,
}

// ────────────────────────────────────────────────────────
// 1. Post-Merger EPS
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PostMergerEpsInput {
    pub acquirer_earnings: f64,
    pub target_earnings: f64,
    pub synergies: f64,
    pub total_post_merger_shares: f64,
}

pub struct PostMergerEpsFormula;

impl Formula for PostMergerEpsFormula {
    type Input = PostMergerEpsInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "post_merger_eps",
            category: "m_and_a",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "amount", "count"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.acquirer_earnings, "acquirer_earnings")?;
        senti_fee_validators::require_non_negative(input.target_earnings, "target_earnings")?;
        senti_fee_validators::require_greater_than_zero(input.total_post_merger_shares, "total_post_merger_shares")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let total_earnings = input.acquirer_earnings + input.target_earnings + input.synergies;
        Ok(ValueOutput { value: round_2(total_earnings / input.total_post_merger_shares) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates consolidated Earnings Per Share (EPS) after business combination.",
            "Post-Merger EPS = (Acquirer Earnings + Target Earnings + Synergies) / Post-Merger Shares",
            "M&A accretion-dilution standard modeling"
        )
        .with_step("Post-Merger EPS", "Total Earnings / Total Shares", format!("({} + {} + {}) / {}", input.acquirer_earnings, input.target_earnings, input.synergies, input.total_post_merger_shares), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 2. Exchange Ratio (Shares)
// ────────────────────────────────────────────────────────

pub struct ExchangeRatioSharesFormula;

impl Formula for ExchangeRatioSharesFormula {
    type Input = MaStandardInput; // factor_a = target_offer_price_per_share, factor_b = acquirer_share_price
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "exchange_ratio_shares",
            category: "m_and_a",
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
        senti_fee_validators::require_greater_than_zero(input.factor_b, "acquirer_share_price")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.factor_a / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates exchange ratio representing number of acquirer shares offered per target share.",
            "Exchange Ratio = Target Offer Price / Acquirer Share Price",
            "Share swap transaction modeling"
        )
        .with_step("Exchange Ratio", "Target Offer / Acquirer Price", format!("{} / {}", input.factor_a, input.factor_b), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 3. Acquirer Shares Issued
// ────────────────────────────────────────────────────────

pub struct AcquirerSharesIssuedFormula;

impl Formula for AcquirerSharesIssuedFormula {
    type Input = MaStandardInput; // factor_a = target_outstanding_shares, factor_b = exchange_ratio
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "acquirer_shares_issued",
            category: "m_and_a",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["count", "ratio"],
            output_unit: "count",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "target_outstanding_shares")?;
        senti_fee_validators::require_non_negative(input.factor_b, "exchange_ratio")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.factor_a * input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the total new acquirer shares issued to complete the acquisition swap.",
            "New Shares Issued = Target Outstanding Shares * Exchange Ratio",
            "Share swap transaction modeling"
        )
        .with_step("Shares Issued", "Target Shares * Exchange Ratio", format!("{} * {}", input.factor_a, input.factor_b), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 4. Post-Merger Shares
// ────────────────────────────────────────────────────────

pub struct PostMergerSharesFormula;

impl Formula for PostMergerSharesFormula {
    type Input = MaStandardInput; // factor_a = acquirer_outstanding_shares, factor_b = new_shares_issued
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "post_merger_shares",
            category: "m_and_a",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["count", "count"],
            output_unit: "count",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "acquirer_outstanding_shares")?;
        senti_fee_validators::require_non_negative(input.factor_b, "new_shares_issued")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.factor_a + input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates post-transaction total outstanding shares for the combined entity.",
            "Post-Merger Shares = Acquirer Shares + New Shares Issued",
            "M&A share capitalization standard"
        )
        .with_step("Post-Merger Shares", "Acquirer Shares + Issued", format!("{} + {}", input.factor_a, input.factor_b), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 5. Purchase Price Premium
// ────────────────────────────────────────────────────────

pub struct PurchasePricePremiumFormula;

impl Formula for PurchasePricePremiumFormula {
    type Input = MaStandardInput; // factor_a = offer_price_per_share, factor_b = target_current_stock_price
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "purchase_price_premium",
            category: "m_and_a",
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
        senti_fee_validators::require_greater_than_zero(input.factor_b, "target_current_stock_price")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let premium = ((input.factor_a - input.factor_b) / input.factor_b) * 100.0;
        Ok(ValueOutput { value: round_2(premium) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates acquisition premium percentage offered over current target stock price.",
            "Premium % = (Offer Price - Target Price) / Target Price * 100",
            "M&A transaction premium analysis"
        )
        .with_step("Acquisition Premium %", "(Offer - Target) / Target * 100", format!("({} - {}) / {} * 100", input.factor_a, input.factor_b, input.factor_b), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 6. Enterprise Value (Transaction)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TransactionEvInput {
    pub equity_purchase_price: f64,
    pub target_total_debt: f64,
    pub target_cash_assumed: f64,
}

pub struct EnterpriseValueTransactionFormula;

impl Formula for EnterpriseValueTransactionFormula {
    type Input = TransactionEvInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "enterprise_value_transaction",
            category: "m_and_a",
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
        senti_fee_validators::require_non_negative(input.equity_purchase_price, "equity_purchase_price")?;
        senti_fee_validators::require_non_negative(input.target_total_debt, "target_total_debt")?;
        senti_fee_validators::require_non_negative(input.target_cash_assumed, "target_cash_assumed")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let ev = input.equity_purchase_price + input.target_total_debt - input.target_cash_assumed;
        Ok(ValueOutput { value: round_2(ev) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the total enterprise value of target under transaction terms.",
            "Transaction EV = Equity Purchase Price + Debt Assumed - Cash Assumed",
            "M&A corporate valuation standard"
        )
        .with_step("Transaction EV", "Equity + Debt - Cash", format!("{} + {} - {}", input.equity_purchase_price, input.target_total_debt, input.target_cash_assumed), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 7. Goodwill Created
// ────────────────────────────────────────────────────────

pub struct GoodwillCreatedFormula;

impl Formula for GoodwillCreatedFormula {
    type Input = MaStandardInput; // factor_a = purchase_price, factor_b = fair_value_net_identifiable_assets
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "goodwill_created",
            category: "m_and_a",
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
        senti_fee_validators::require_non_negative(input.factor_a, "purchase_price")?;
        senti_fee_validators::require_non_negative(input.factor_b, "fair_value_net_assets")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let goodwill = (input.factor_a - input.factor_b).max(0.0);
        Ok(ValueOutput { value: round_2(goodwill) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates goodwill intangible asset generated from purchase price premium over asset fair values.",
            "Goodwill Created = Max(0, Purchase Price - Fair Value Net Identifiable Assets)",
            "IFRS 3 / US GAAP business combinations guidelines"
        )
        .with_step("Goodwill", "Max(0, Purchase Price - Net Assets)", format!("Max(0, {} - {})", input.factor_a, input.factor_b), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 8. Accretion / Dilution (EPS)
// ────────────────────────────────────────────────────────

pub struct AccretionDilutionEpsFormula;

impl Formula for AccretionDilutionEpsFormula {
    type Input = MaStandardInput; // factor_a = post_merger_eps, factor_b = pre_merger_acquirer_eps
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "accretion_dilution_eps",
            category: "m_and_a",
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
        senti_fee_validators::require_greater_than_zero(input.factor_b, "pre_merger_acquirer_eps")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let change = ((input.factor_a - input.factor_b) / input.factor_b) * 100.0;
        Ok(ValueOutput { value: round_2(change) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates EPS accretion (positive value) or dilution (negative value) percentage impact of merger.",
            "Accretion/Dilution % = (Post-Merger EPS - Pre-Merger Acquirer EPS) / Pre-Merger Acquirer EPS * 100",
            "M&A transaction impact modeling"
        )
        .with_step("Accretion/Dilution %", "(Post - Pre) / Pre * 100", format!("({} - {}) / {} * 100", input.factor_a, input.factor_b, input.factor_b), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 9. Synergy Capitalised Value
// ────────────────────────────────────────────────────────

pub struct SynergyCapitalisedValueFormula;

impl Formula for SynergyCapitalisedValueFormula {
    type Input = MaStandardInput; // factor_a = annual_synergies, factor_b = post_merger_wacc
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "synergy_capitalised_value",
            category: "m_and_a",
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
        senti_fee_validators::require_non_negative(input.factor_a, "annual_synergies")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "post_merger_wacc")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.factor_a / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates present value of perpetual annual transaction synergies capitalized at combined WACC.",
            "Synergy Present Value = Annual Synergies / Post-Merger WACC",
            "M&A synergy analysis standard"
        )
        .with_step("Capitalised Synergy Value", "Synergy / WACC", format!("{} / {}", input.factor_a, input.factor_b), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 10. Takeover Breakup Fee
// ────────────────────────────────────────────────────────

pub struct TakeoverBreakupFeeFormula;

impl Formula for TakeoverBreakupFeeFormula {
    type Input = MaStandardInput; // factor_a = transaction_value, factor_b = breakup_fee_pct (fraction)
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "takeover_breakup_fee",
            category: "m_and_a",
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
        senti_fee_validators::require_non_negative(input.factor_a, "transaction_value")?;
        require_percentage(input.factor_b, "breakup_fee_pct")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.factor_a * input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates termination breakup fee paid if transaction fails to close due to board changes.",
            "Breakup Fee = Transaction Value * Breakup Fee %",
            "M&A merger agreement termination provisions"
        )
        .with_step("Breakup Fee", "Transaction Value * Fee %", format!("{} * {}", input.factor_a, input.factor_b), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 11. EBITDA Multiple (Transaction)
// ────────────────────────────────────────────────────────

pub struct EbitdaMultipleTransactionFormula;

impl Formula for EbitdaMultipleTransactionFormula {
    type Input = MaStandardInput; // factor_a = transaction_enterprise_value, factor_b = target_ltm_ebitda
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "ebitda_multiple_transaction",
            category: "m_and_a",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "multiple",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.factor_b, "target_ltm_ebitda")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.factor_a / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates implied EV/EBITDA multiple for the target transaction.",
            "EV/EBITDA Multiple = Enterprise Value / Target EBITDA",
            "Transaction valuation analysis standards"
        )
        .with_step("EBITDA Multiple", "EV / EBITDA", format!("{} / {}", input.factor_a, input.factor_b), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 12. Comparable Transaction Multiple
// ────────────────────────────────────────────────────────

pub struct ComparableTransactionMultipleFormula;

impl Formula for ComparableTransactionMultipleFormula {
    type Input = MaStandardInput; // factor_a = transaction_equity_value, factor_b = target_net_income
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "comparable_transaction_multiple",
            category: "m_and_a",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "multiple",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.factor_b, "target_net_income")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.factor_a / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates transaction Price-to-Earnings (P/E) multiple for comparable analysis.",
            "P/E Multiple = Transaction Equity Value / Target Net Income",
            "Transaction comparable analysis standard"
        )
        .with_step("P/E Multiple", "Equity Value / Net Income", format!("{} / {}", input.factor_a, input.factor_b), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 13. Free Cash Flow to Firm (M&A)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FcffMaInput {
    pub ebit: f64,
    pub tax_rate: f64, // fraction
    pub depreciation_amortization: f64,
    pub capex: f64,
    pub change_in_nwc: f64,
}

pub struct FreeCashFlowToFirmMaFormula;

impl Formula for FreeCashFlowToFirmMaFormula {
    type Input = FcffMaInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "free_cash_flow_to_firm_m_a",
            category: "m_and_a",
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
        senti_fee_validators::require_non_negative(input.ebit, "ebit")?;
        require_percentage(input.tax_rate, "tax_rate")?;
        senti_fee_validators::require_non_negative(input.depreciation_amortization, "depreciation_amortization")?;
        senti_fee_validators::require_non_negative(input.capex, "capex")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let nopat = input.ebit * (1.0f64 - input.tax_rate);
        let fcff = nopat + input.depreciation_amortization - input.capex - input.change_in_nwc;
        Ok(ValueOutput { value: round_2(fcff) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates Free Cash Flow to Firm (FCFF) for acquisition valuation.",
            "FCFF = EBIT * (1 - t) + D&A - Capex - Change in NWC",
            "Discounted Cash Flow (DCF) valuation standards"
        )
        .with_step("FCFF", "EBIT * (1-t) + D&A - Capex - NWC_change", format!("{} * (1 - {}) + {} - {} - {}", input.ebit, input.tax_rate, input.depreciation_amortization, input.capex, input.change_in_nwc), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 14. Terminal Value (Gordon Growth)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TerminalGrowthInput {
    pub final_year_fcf: f64,
    pub terminal_growth_rate: f64, // fraction
    pub discount_rate: f64, // fraction
}

pub struct TerminalValueGordonMaFormula;

impl Formula for TerminalValueGordonMaFormula {
    type Input = TerminalGrowthInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "terminal_value_gordon_m_a",
            category: "m_and_a",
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
        senti_fee_validators::require_non_negative(input.final_year_fcf, "final_year_fcf")?;
        require_percentage(input.terminal_growth_rate, "growth_rate")?;
        senti_fee_validators::require_greater_than_zero(input.discount_rate, "discount_rate")?;
        if input.terminal_growth_rate >= input.discount_rate {
            return Err(ValidationError::new("terminal growth rate must be less than discount rate"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let val = (input.final_year_fcf * (1.0f64 + input.terminal_growth_rate)) / (input.discount_rate - input.terminal_growth_rate);
        Ok(ValueOutput { value: round_2(val) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates Terminal Value in DCF modeling using the Gordon Growth Model.",
            "Terminal Value = FCF * (1 + g) / (WACC - g)",
            "Discounted Cash Flow (DCF) valuation standards"
        )
        .with_step("Terminal Value", "FCF * (1+g) / (WACC - g)", format!("{} * (1 + {}) / ({} - {})", input.final_year_fcf, input.terminal_growth_rate, input.discount_rate, input.terminal_growth_rate), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 15. LBO Debt Capacity
// ────────────────────────────────────────────────────────

pub struct LboDebtCapacityFormula;

impl Formula for LboDebtCapacityFormula {
    type Input = MaStandardInput; // factor_a = target_ltm_ebitda, factor_b = max_leverage_multiple (e.g. 5.5x)
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "leveraged_buyout_debt_capacity",
            category: "m_and_a",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "multiple"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "target_ltm_ebitda")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "max_leverage_multiple")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.factor_a * input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Estimates maximum leverage debt funding capacity for a Leveraged Buyout (LBO) transaction.",
            "Debt Capacity = EBITDA * Max Leverage Multiple",
            "LBO financing structure standards"
        )
        .with_step("LBO Debt Capacity", "EBITDA * Multiple", format!("{} * {}", input.factor_a, input.factor_b), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 16. LBO Equity IRR
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LboIrrInput {
    pub exit_equity_value: f64,
    pub entry_equity_value: f64,
    pub holding_period_years: f64,
}

pub struct LeveragedBuyoutEquityIrrFormula;

impl Formula for LeveragedBuyoutEquityIrrFormula {
    type Input = LboIrrInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "leveraged_buyout_equity_irr",
            category: "m_and_a",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "years"],
            output_unit: "rate",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.exit_equity_value, "exit_equity_value")?;
        senti_fee_validators::require_greater_than_zero(input.entry_equity_value, "entry_equity_value")?;
        senti_fee_validators::require_greater_than_zero(input.holding_period_years, "holding_period")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let irr = (input.exit_equity_value / input.entry_equity_value).powf(1.0f64 / input.holding_period_years) - 1.0;
        Ok(ValueOutput { value: round_rate(irr) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates sponsor's annualized Internal Rate of Return (IRR) on equity in LBO transaction.",
            "Equity IRR = (Exit Equity / Entry Equity) ^ (1 / T) - 1",
            "LBO transaction return standard"
        )
        .with_step("Equity IRR", "(Exit / Entry) ^ (1/T) - 1", format!("({} / {}) ^ (1 / {}) - 1", input.exit_equity_value, input.entry_equity_value, input.holding_period_years), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 17. Net Debt Assumed
// ────────────────────────────────────────────────────────

pub struct NetDebtAssumedFormula;

impl Formula for NetDebtAssumedFormula {
    type Input = MaStandardInput; // factor_a = total_target_debt, factor_b = target_cash_and_equivalents
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "net_debt_assumed",
            category: "m_and_a",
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
        senti_fee_validators::require_non_negative(input.factor_a, "total_target_debt")?;
        senti_fee_validators::require_non_negative(input.factor_b, "target_cash")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.factor_a - input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates net debt assumed from target balance sheet.",
            "Net Debt Assumed = Total target debt - target cash & equivalents",
            "Corporate balance sheet analysis"
        )
        .with_step("Net Debt Assumed", "Total Debt - Cash", format!("{} - {}", input.factor_a, input.factor_b), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 18. Restructuring Charge Payback Period
// ────────────────────────────────────────────────────────

pub struct RestructuringChargePaybackFormula;

impl Formula for RestructuringChargePaybackFormula {
    type Input = MaStandardInput; // factor_a = restructuring_charge_amount, factor_b = annual_cost_savings
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "restructuring_charge_payback",
            category: "m_and_a",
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
        senti_fee_validators::require_non_negative(input.factor_a, "restructuring_charge")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "annual_cost_savings")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.factor_a / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates payback period in years to recover restructuring charges through achieved operational synergies.",
            "Payback Period = Restructuring Charge / Annual Cost Savings",
            "Post-merger integration analytics"
        )
        .with_step("Synergy Payback Years", "Charge / Savings", format!("{} / {}", input.factor_a, input.factor_b), format!("{} years", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 19. Divestiture Tax Impact
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DivestitureTaxInput {
    pub sale_price: f64,
    pub division_tax_basis: f64,
    pub capital_gains_tax_rate: f64, // fraction
}

pub struct DivestitureTaxImpactFormula;

impl Formula for DivestitureTaxImpactFormula {
    type Input = DivestitureTaxInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "divestiture_tax_impact",
            category: "m_and_a",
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
        senti_fee_validators::require_non_negative(input.sale_price, "sale_price")?;
        senti_fee_validators::require_non_negative(input.division_tax_basis, "tax_basis")?;
        require_percentage(input.capital_gains_tax_rate, "tax_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let gain = (input.sale_price - input.division_tax_basis).max(0.0);
        Ok(ValueOutput { value: round_2(gain * input.capital_gains_tax_rate) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates tax liability resulting from divestment carve-out sales.",
            "Divestiture Tax = Max(0, Sale Price - Tax Basis) * Tax Rate",
            "Divestiture and carve-out tax guidelines"
        )
        .with_step("Tax Impact", "Taxable Gain * Rate", format!("Max(0, {} - {}) * {}", input.sale_price, input.division_tax_basis, input.capital_gains_tax_rate), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 20. Minority Interest Value
// ────────────────────────────────────────────────────────

pub struct MinorityInterestValFormula;

impl Formula for MinorityInterestValFormula {
    type Input = MaStandardInput; // factor_a = target_book_net_assets, factor_b = minority_percentage (fraction)
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "minority_interest_val",
            category: "m_and_a",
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
        senti_fee_validators::require_non_negative(input.factor_a, "target_net_assets")?;
        require_percentage(input.factor_b, "minority_percentage")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.factor_a * input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates minority/non-controlling interest book value on consolidation.",
            "Minority Interest = Target Net Assets * Minority Share %",
            "IFRS 10 consolidated financial statements"
        )
        .with_step("Minority Interest", "Net Assets * Share", format!("{} * {}", input.factor_a, input.factor_b), format!("{}", output.value))
    }
}
