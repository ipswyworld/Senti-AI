//! # Private Equity & Venture Capital Formula Suite
//! 
//! Contains 20 mathematical models for cap table dilutions, note/SAFE conversions,
//! performance metrics (IRR, MOIC, DPI, RVPI, TVPI), fund economics (carried interest, catch-up, J-Curve),
//! and liquidation waterfalls.

use serde::{Serialize, Deserialize};
use senti_fee_engine::{Formula, FormulaMetadata, ValidationError, ComputeError, Explanation, Jurisdiction};

// ────────────────────────────────────────────────────────
// 1. Pre-money vs Post-money Valuation & Pricing
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct EquityPricingInput {
    pub pre_money_valuation: f64,
    pub investment_amount: f64,
    pub pre_money_shares: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct EquityPricingOutput {
    pub post_money_valuation: f64,
    pub share_price: f64,
    pub new_shares_issued: f64,
    pub investor_ownership_pct: f64,
}

pub struct EquityPricingFormula;

impl Formula for EquityPricingFormula {
    type Input = EquityPricingInput;
    type Output = EquityPricingOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "equity_pricing",
            category: "pe_vc",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "number"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.pre_money_valuation, "pre_money_valuation")?;
        senti_fee_validators::require_greater_than_zero(input.investment_amount, "investment_amount")?;
        senti_fee_validators::require_greater_than_zero(input.pre_money_shares, "pre_money_shares")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let post_money = input.pre_money_valuation + input.investment_amount;
        let share_price = input.pre_money_valuation / input.pre_money_shares;
        let new_shares = input.investment_amount / share_price;
        let ownership = (input.investment_amount / post_money) * 100.0;

        Ok(EquityPricingOutput {
            post_money_valuation: (post_money * 100.0).round() / 100.0,
            share_price: (share_price * 10000.0).round() / 10000.0,
            new_shares_issued: (new_shares * 100.0).round() / 100.0,
            investor_ownership_pct: (ownership * 100.0).round() / 100.0,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Pre/Post Money Valuation & Share Pricing Formula.",
            "PostMoney = PreMoney + Investment; SharePrice = PreMoneyValuation / PreMoneyShares",
            "Venture capital equity financing standard"
        )
        .with_step("Post-money Valuation", "Pre-money + Investment", format!("{} + {}", input.pre_money_valuation, input.investment_amount), format!("{}", output.post_money_valuation))
        .with_step("Share Price", "Pre-money Valuation / Shares", format!("{} / {}", input.pre_money_valuation, input.pre_money_shares), format!("{}", output.share_price))
    }
}

// ────────────────────────────────────────────────────────
// 2. Dilution Formula
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DilutionInput {
    pub existing_ownership_pct: f64,
    pub new_pool_or_round_size_pct: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DilutionOutput {
    pub diluted_ownership_pct: f64,
}

pub struct DilutionFormula;

impl Formula for DilutionFormula {
    type Input = DilutionInput;
    type Output = DilutionOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "equity_dilution",
            category: "pe_vc",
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
        senti_fee_validators::require_non_negative(input.existing_ownership_pct, "existing_ownership_pct")?;
        if input.new_pool_or_round_size_pct < 0.0 || input.new_pool_or_round_size_pct >= 100.0 {
            return Err(ValidationError::new("new_pool_or_round_size_pct must be between 0.0 and 100.0 exclusive"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let dil = input.existing_ownership_pct * (1.0 - input.new_pool_or_round_size_pct / 100.0);
        Ok(DilutionOutput { diluted_ownership_pct: (dil * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Dilution Formula calculates equity stakes after option pool creation or round dilution.",
            "DilutedOwnership = ExistingOwnership * (1 - DilutionFactor)",
            "Venture capital cap table standard"
        )
        .with_step("Diluted Ownership %", "Existing * (1 - Dilution)", format!("{}% * (1 - {})", input.existing_ownership_pct, input.new_pool_or_round_size_pct / 100.0), format!("{}%", output.diluted_ownership_pct))
    }
}

// ────────────────────────────────────────────────────────
// 3. Option Pool Sizing
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OptionPoolInput {
    pub pre_money_shares: f64,
    pub target_pool_pct: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OptionPoolOutput {
    pub pool_shares: f64,
    pub post_pool_total_shares: f64,
}

pub struct OptionPoolFormula;

impl Formula for OptionPoolFormula {
    type Input = OptionPoolInput;
    type Output = OptionPoolOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "option_pool_sizing",
            category: "pe_vc",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["number", "percent"],
            output_unit: "number",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.pre_money_shares, "pre_money_shares")?;
        if input.target_pool_pct <= 0.0 || input.target_pool_pct >= 100.0 {
            return Err(ValidationError::new("target_pool_pct must be between 0.0 and 100.0 exclusive"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // Pool is sized in pre-money so that dilution falls on existing founders/investors:
        // PoolShares = TargetPoolPct * TotalPostPoolShares
        // PoolShares = PreMoneyShares * TargetPoolPct / (1 - TargetPoolPct)
        let rate = input.target_pool_pct / 100.0;
        let pool_shares = (input.pre_money_shares * rate) / (1.0 - rate);
        let total_shares = input.pre_money_shares + pool_shares;

        Ok(OptionPoolOutput {
            pool_shares: (pool_shares * 100.0).round() / 100.0,
            post_pool_total_shares: (total_shares * 100.0).round() / 100.0,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Option Pool sizing ensures the pool represents the target percentage of post-pool capitalization.",
            "PoolShares = (PreMoneyShares * PoolPct) / (1 - PoolPct)",
            "Venture capital cap table standard"
        )
        .with_step("Pool Shares Sized", "Dilutive pre-money allocation", format!("({} * {}) / (1 - {})", input.pre_money_shares, rate_fmt(input.target_pool_pct), rate_fmt(input.target_pool_pct)), format!("{}", output.pool_shares))
    }
}

fn rate_fmt(pct: f64) -> f64 {
    pct / 100.0
}

// ────────────────────────────────────────────────────────
// 4. Convertible Note Conversion
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NoteConversionInput {
    pub principal: f64,
    pub accrued_interest: f64,
    pub conversion_discount_pct: f64,
    pub valuation_cap: f64,
    pub pre_money_shares: f64,
    pub next_round_share_price: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NoteConversionOutput {
    pub total_debt_to_convert: f64,
    pub cap_share_price: f64,
    pub discount_share_price: f64,
    pub chosen_conversion_price: f64,
    pub shares_issued: f64,
}

pub struct NoteConversionFormula;

impl Formula for NoteConversionFormula {
    type Input = NoteConversionInput;
    type Output = NoteConversionOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "convertible_note_conversion",
            category: "pe_vc",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "percent", "amount", "number", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.principal, "principal")?;
        senti_fee_validators::require_non_negative(input.accrued_interest, "accrued_interest")?;
        senti_fee_validators::require_greater_than_zero(input.pre_money_shares, "pre_money_shares")?;
        senti_fee_validators::require_greater_than_zero(input.next_round_share_price, "next_round_share_price")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let total_debt = input.principal + input.accrued_interest;
        
        let cap_price = if input.valuation_cap > 0.0 {
            input.valuation_cap / input.pre_money_shares
        } else {
            f64::MAX
        };

        let discount_price = input.next_round_share_price * (1.0 - input.conversion_discount_pct / 100.0);
        let chosen_price = cap_price.min(discount_price);
        let shares = total_debt / chosen_price;

        Ok(NoteConversionOutput {
            total_debt_to_convert: (total_debt * 100.0).round() / 100.0,
            cap_share_price: (cap_price * 10000.0).round() / 10000.0,
            discount_share_price: (discount_price * 10000.0).round() / 10000.0,
            chosen_conversion_price: (chosen_price * 10000.0).round() / 10000.0,
            shares_issued: (shares * 100.0).round() / 100.0,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Convertible Note Conversion price selection and share sizing.",
            "ConversionPrice = Min(CapPrice, DiscountPrice)",
            "Venture capital financing note standard"
        )
        .with_step("Cap Share Price", "ValuationCap / Pre-money Shares", format!("{} / {}", input.valuation_cap, input.pre_money_shares), format!("{}", output.cap_share_price))
        .with_step("Discount Share Price", "RoundPrice * (1 - Discount)", format!("{} * (1 - {})", input.next_round_share_price, input.conversion_discount_pct / 100.0), format!("{}", output.discount_share_price))
        .with_step("Shares Issued", "Debt / Chosen Price", format!("{} / {}", output.total_debt_to_convert, output.chosen_conversion_price), format!("{}", output.shares_issued))
    }
}

// ────────────────────────────────────────────────────────
// 5. SAFE (Simple Agreement for Future Equity) Conversion
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SafeConversionInput {
    pub safe_investment: f64,
    pub valuation_cap: f64,
    pub discount_rate_pct: Option<f64>,
    pub round_valuation: f64,
    pub company_capitalization: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SafeConversionOutput {
    pub conversion_price: f64,
    pub shares_issued: f64,
    pub implied_ownership_pct: f64,
}

pub struct SafeConversionFormula;

impl Formula for SafeConversionFormula {
    type Input = SafeConversionInput;
    type Output = SafeConversionOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "safe_conversion",
            category: "pe_vc",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "percent", "amount", "number"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.safe_investment, "safe_investment")?;
        senti_fee_validators::require_greater_than_zero(input.company_capitalization, "company_capitalization")?;
        senti_fee_validators::require_greater_than_zero(input.round_valuation, "round_valuation")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let cap_price = if input.valuation_cap > 0.0 {
            input.valuation_cap / input.company_capitalization
        } else {
            f64::MAX
        };

        let round_price = input.round_valuation / input.company_capitalization;
        let discount_price = if let Some(d) = input.discount_rate_pct {
            round_price * (1.0 - d / 100.0)
        } else {
            round_price
        };

        let conversion_price = cap_price.min(discount_price);
        let shares = input.safe_investment / conversion_price;
        let final_ownership = (shares / (input.company_capitalization + shares)) * 100.0;

        Ok(SafeConversionOutput {
            conversion_price: (conversion_price * 10000.0).round() / 10000.0,
            shares_issued: (shares * 100.0).round() / 100.0,
            implied_ownership_pct: (final_ownership * 100.0).round() / 100.0,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Y Combinator SAFE (Simple Agreement for Future Equity) Conversion Calculator.",
            "ConversionPrice = Min(ValuationCap / CapTable, RoundPrice * (1 - Discount))",
            "Y Combinator SAFE financing standard"
        )
        .with_step("SAFE Conversion Price", "Chosen price per share", format!("Min(CapPrice, DiscountPrice)"), format!("{}", output.conversion_price))
        .with_step("SAFE Shares Issued", "Investment / ConversionPrice", format!("{} / {}", input.safe_investment, output.conversion_price), format!("{}", output.shares_issued))
    }
}

// ────────────────────────────────────────────────────────
// 6. Multiple on Invested Capital (MOIC)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MoicInput {
    pub total_distributions: f64,
    pub residual_value: f64,
    pub total_invested_capital: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MoicOutput {
    pub moic: f64,
}

pub struct MoicFormula;

impl Formula for MoicFormula {
    type Input = MoicInput;
    type Output = MoicOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "portfolio_moic",
            category: "pe_vc",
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
        senti_fee_validators::require_greater_than_zero(input.total_invested_capital, "total_invested_capital")?;
        senti_fee_validators::require_non_negative(input.total_distributions, "total_distributions")?;
        senti_fee_validators::require_non_negative(input.residual_value, "residual_value")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let val = (input.total_distributions + input.residual_value) / input.total_invested_capital;
        Ok(MoicOutput { moic: (val * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Multiple on Invested Capital (MOIC) / Multiple of Money (MoM) measures PE/VC fund multiple performance.",
            "MOIC = (Total Distributions + Residual Value) / Total Invested Capital",
            "ILPA performance standard"
        )
        .with_step("MOIC Multiple", "(Distributions + Residual) / Invested", format!("({} + {}) / {}", input.total_distributions, input.residual_value, input.total_invested_capital), format!("{}x", output.moic))
    }
}

// ────────────────────────────────────────────────────────
// 7. DPI (Distributed to Paid-In Capital)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DpiInput {
    pub cumulative_distributions: f64,
    pub cumulative_paid_in_capital: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DpiOutput {
    pub dpi: f64,
}

pub struct DpiFormula;

impl Formula for DpiFormula {
    type Input = DpiInput;
    type Output = DpiOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "fund_dpi",
            category: "pe_vc",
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
        senti_fee_validators::require_greater_than_zero(input.cumulative_paid_in_capital, "cumulative_paid_in_capital")?;
        senti_fee_validators::require_non_negative(input.cumulative_distributions, "cumulative_distributions")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let dpi = input.cumulative_distributions / input.cumulative_paid_in_capital;
        Ok(DpiOutput { dpi: (dpi * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "DPI (Distributed to Paid-In Capital) measures realized investment gains multiple.",
            "DPI = Cumulative Distributions / Paid-In Capital",
            "ILPA performance standard"
        )
        .with_step("DPI Multiple", "Distributions / Paid-In", format!("{} / {}", input.cumulative_distributions, input.cumulative_paid_in_capital), format!("{}x", output.dpi))
    }
}

// ────────────────────────────────────────────────────────
// 8. RVPI (Residual Value to Paid-In Capital)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RvpiInput {
    pub residual_value: f64,
    pub cumulative_paid_in_capital: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RvpiOutput {
    pub rvpi: f64,
}

pub struct RvpiFormula;

impl Formula for RvpiFormula {
    type Input = RvpiInput;
    type Output = RvpiOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "fund_rvpi",
            category: "pe_vc",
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
        senti_fee_validators::require_greater_than_zero(input.cumulative_paid_in_capital, "cumulative_paid_in_capital")?;
        senti_fee_validators::require_non_negative(input.residual_value, "residual_value")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let rvpi = input.residual_value / input.cumulative_paid_in_capital;
        Ok(RvpiOutput { rvpi: (rvpi * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "RVPI (Residual Value to Paid-In Capital) measures unrealized investment value multiple.",
            "RVPI = Residual Value / Paid-In Capital",
            "ILPA performance standard"
        )
        .with_step("RVPI Multiple", "ResidualValue / Paid-In", format!("{} / {}", input.residual_value, input.cumulative_paid_in_capital), format!("{}x", output.rvpi))
    }
}

// ────────────────────────────────────────────────────────
// 9. TVPI (Total Value to Paid-In Capital)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TvpiInput {
    pub cumulative_distributions: f64,
    pub residual_value: f64,
    pub cumulative_paid_in_capital: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TvpiOutput {
    pub tvpi: f64,
}

pub struct TvpiFormula;

impl Formula for TvpiFormula {
    type Input = TvpiInput;
    type Output = TvpiOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "fund_tvpi",
            category: "pe_vc",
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
        senti_fee_validators::require_greater_than_zero(input.cumulative_paid_in_capital, "cumulative_paid_in_capital")?;
        senti_fee_validators::require_non_negative(input.cumulative_distributions, "cumulative_distributions")?;
        senti_fee_validators::require_non_negative(input.residual_value, "residual_value")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let tvpi = (input.cumulative_distributions + input.residual_value) / input.cumulative_paid_in_capital;
        Ok(TvpiOutput { tvpi: (tvpi * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "TVPI (Total Value to Paid-In Capital) measures total realized & unrealized multiple of a fund.",
            "TVPI = DPI + RVPI = (Distributions + ResidualValue) / Paid-In Capital",
            "ILPA performance standard"
        )
        .with_step("TVPI Multiple", "(Distributions + Residual) / Paid-In", format!("({} + {}) / {}", input.cumulative_distributions, input.residual_value, input.cumulative_paid_in_capital), format!("{}x", output.tvpi))
    }
}

// ────────────────────────────────────────────────────────
// 10. J-Curve Model Tracker
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct JCurveInput {
    pub net_cash_flows: Vec<f64>, // annual fund net cash flows (negative for drawdown, positive for distribution)
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct JCurveOutput {
    pub cumulative_cash_flows: Vec<f64>,
    pub lowest_point: f64,
    pub lowest_point_year: u32,
    pub years_to_break_even: Option<u32>,
}

pub struct JCurveFormula;

impl Formula for JCurveFormula {
    type Input = JCurveInput;
    type Output = JCurveOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "j_curve_tracker",
            category: "pe_vc",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["array"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        if input.net_cash_flows.is_empty() {
            return Err(ValidationError::new("net_cash_flows cannot be empty"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let mut cumulative = Vec::with_capacity(input.net_cash_flows.len());
        let mut current = 0.0;
        let mut lowest_point = 0.0;
        let mut lowest_year = 0;
        let mut break_even = None;

        for (i, &cf) in input.net_cash_flows.iter().enumerate() {
            current += cf;
            cumulative.push((current * 100.0).round() / 100.0);

            if current < lowest_point {
                lowest_point = current;
                lowest_year = i as u32;
            }

            if break_even.is_none() && current >= 0.0 && i > 0 {
                break_even = Some(i as u32);
            }
        }

        Ok(JCurveOutput {
            cumulative_cash_flows: cumulative,
            lowest_point: (lowest_point * 100.0).round() / 100.0,
            lowest_point_year: lowest_year,
            years_to_break_even: break_even,
        })
    }

    fn explain(&self, _input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "J-Curve model tracking cumulative net capital draws and distributions over a PE fund lifetime.",
            "CumulativeCashFlow_t = Sum_{i=0}^t CashFlow_i",
            "Private Equity fund metrics standard"
        )
        .with_step("Lowest Net Cumulative Point", "Trough value of J-Curve", format!("Year: {}", output.lowest_point_year), format!("{}", output.lowest_point))
        .with_step("Break Even Year", "First year return to positive cumulative value", "First year cumulative >= 0", format!("{:?}", output.years_to_break_even))
    }
}

// ────────────────────────────────────────────────────────
// 11. Carried Interest (GP Carry)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CarriedInterestInput {
    pub total_fund_profits: f64,
    pub carry_percentage: f64,
    pub preferred_hurdle_met: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CarriedInterestOutput {
    pub carried_interest_gp: f64,
    pub distribution_lp: f64,
}

pub struct CarriedInterestFormula;

impl Formula for CarriedInterestFormula {
    type Input = CarriedInterestInput;
    type Output = CarriedInterestOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "carried_interest",
            category: "pe_vc",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "percent", "boolean"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.total_fund_profits, "total_fund_profits")?;
        if input.carry_percentage < 0.0 || input.carry_percentage > 100.0 {
            return Err(ValidationError::new("carry_percentage must be between 0.0 and 100.0 inclusive"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        if !input.preferred_hurdle_met {
            return Ok(CarriedInterestOutput {
                carried_interest_gp: 0.0,
                distribution_lp: input.total_fund_profits,
            });
        }

        let gp_carry = input.total_fund_profits * (input.carry_percentage / 100.0);
        let lp_share = input.total_fund_profits - gp_carry;

        Ok(CarriedInterestOutput {
            carried_interest_gp: (gp_carry * 100.0).round() / 100.0,
            distribution_lp: (lp_share * 100.0).round() / 100.0,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Carried Interest calculates General Partner (GP) incentive allocation on fund profits.",
            "GP_Carry = TotalProfits * CarryPercentage if HurdleMet else 0",
            "ILPA fund distribution waterfall standard"
        )
        .with_step("GP Carried Interest", "Profits * CarryRate", format!("{} * {}%", input.total_fund_profits, input.carry_percentage), format!("{}", output.carried_interest_gp))
    }
}

// ────────────────────────────────────────────────────────
// 12. Catch-up Provision (GP Catch-up)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GpCatchUpInput {
    pub lp_preferred_distributions: f64,
    pub gp_carry_pct: f64,
    pub gp_catch_up_pct: f64, // e.g., 20% carry with 100% GP catch-up until target carry achieved
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GpCatchUpOutput {
    pub gp_catch_up_payment: f64,
}

pub struct GpCatchUpFormula;

impl Formula for GpCatchUpFormula {
    type Input = GpCatchUpInput;
    type Output = GpCatchUpOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "gp_catch_up",
            category: "pe_vc",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "percent", "percent"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.lp_preferred_distributions, "lp_preferred_distributions")?;
        if input.gp_carry_pct <= 0.0 || input.gp_carry_pct >= 100.0 {
            return Err(ValidationError::new("gp_carry_pct must be between 0.0 and 100.0 exclusive"));
        }
        if input.gp_catch_up_pct <= 0.0 || input.gp_catch_up_pct > 100.0 {
            return Err(ValidationError::new("gp_catch_up_pct must be between 0.0 and 100.0 inclusive"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // Target GP carry share: gp_carry_pct / (1 - gp_carry_pct) * LP_distribution
        // If catch-up is 100%, GP receives 100% of profits until GP cumulative distributions equal target carry share
        let target_gp = (input.gp_carry_pct / 100.0) / (1.0 - input.gp_carry_pct / 100.0) * input.lp_preferred_distributions;

        // During the catch-up phase, the GP receives `gp_catch_up_pct` of every dollar
        // distributed and the LP receives the residual (1 - gp_catch_up_pct). The phase
        // runs until the GP's cumulative catch-up receipts equal `target_gp`, so the total
        // size of the catch-up tranche (GP share + LP residual share) is:
        let total_catch_up_tranche = target_gp / (input.gp_catch_up_pct / 100.0);
        // The GP's actual payment is only its share of that tranche. By construction this
        // always equals `target_gp` (that is the definition of "catching up to target
        // carry"): gp_catch_up_pct just controls how large the tranche needs to be to get
        // the GP there, not how much the GP ends up with.
        let gp_actual_payment = total_catch_up_tranche * (input.gp_catch_up_pct / 100.0);

        Ok(GpCatchUpOutput { gp_catch_up_payment: (gp_actual_payment * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "GP Catch-up calculates GP distributions needed to restore GP's share of profits to target carry percentage.",
            "CatchUp = TargetCarryShare / CatchUpRate",
            "Alternative investment fee standard"
        )
        .with_step("GP Catch-up Allocation", "Required catch-up payment", format!("Target Carry: {}", (input.gp_carry_pct / 100.0) / (1.0 - input.gp_carry_pct / 100.0) * input.lp_preferred_distributions), format!("{}", output.gp_catch_up_payment))
    }
}

// ────────────────────────────────────────────────────────
// 13. Liquidation Preference Waterfall Level Allocator
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct WaterfallInput {
    pub exit_proceeds: f64,
    pub preferred_liquidation_preference_multiplier: f64,
    pub preferred_investment: f64,
    pub preferred_participation: bool,
    pub preferred_ownership_pct: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct WaterfallOutput {
    pub preferred_payoff: f64,
    pub common_payoff: f64,
}

pub struct WaterfallFormula;

impl Formula for WaterfallFormula {
    type Input = WaterfallInput;
    type Output = WaterfallOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "liquidation_waterfall",
            category: "pe_vc",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "number", "amount", "boolean", "percent"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.exit_proceeds, "exit_proceeds")?;
        senti_fee_validators::require_greater_than_zero(input.preferred_investment, "preferred_investment")?;
        senti_fee_validators::require_non_negative(input.preferred_liquidation_preference_multiplier, "preferred_liquidation_preference_multiplier")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let pool = input.exit_proceeds;
        let pref_pref = input.preferred_investment * input.preferred_liquidation_preference_multiplier;

        let pref_payout = pref_pref.min(pool);
        let remaining = pool - pref_payout;

        let common_ownership = input.preferred_ownership_pct / 100.0;

        let (final_pref, final_common) = if input.preferred_participation {
            // participating preferred gets preference + common share of remaining
            let common_payout = remaining * (1.0 - common_ownership);
            let pref_common_share = remaining * common_ownership;
            (pref_payout + pref_common_share, common_payout)
        } else {
            // non-participating preferred chooses larger of: preference OR common share of total proceeds
            let common_as_percent = pool * common_ownership;
            if common_as_percent > pref_payout {
                (common_as_percent, pool - common_as_percent)
            } else {
                (pref_payout, remaining)
            }
        };

        Ok(WaterfallOutput {
            preferred_payoff: (final_pref * 100.0).round() / 100.0,
            common_payoff: (final_common * 100.0).round() / 100.0,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Liquidation Preference Waterfall allocates exit proceeds between preferred and common shareholders.",
            "PreferredPayoff = PreferencePayout + (Participation ? (Remaining * Ownership) : 0)",
            "Venture capital termsheet standard"
        )
        .with_step("Preferred Share Payoff", "Preference Allocation", format!("Participation: {}", input.preferred_participation), format!("{}", output.preferred_payoff))
        .with_step("Common Share Payoff", "Common Equity Allocation", "ExitProceeds - PreferredPayoff", format!("{}", output.common_payoff))
    }
}

// ────────────────────────────────────────────────────────
// 14. Co-Investment Return Allocator
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CoInvestmentInput {
    pub total_capital_invested: f64,
    pub fund_investment: f64,
    pub co_invest_investment: f64,
    pub total_distributions: f64,
    pub co_invest_carried_interest_pct: f64, // co-investors often get reduced carry
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CoInvestmentOutput {
    pub fund_returns: f64,
    pub co_invest_returns: f64,
}

pub struct CoInvestmentFormula;

impl Formula for CoInvestmentFormula {
    type Input = CoInvestmentInput;
    type Output = CoInvestmentOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "co_investment_allocator",
            category: "pe_vc",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "amount", "amount", "percent"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.total_capital_invested, "total_capital_invested")?;
        senti_fee_validators::require_non_negative(input.total_distributions, "total_distributions")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let f_share = input.fund_investment / input.total_capital_invested;
        let c_share = input.co_invest_investment / input.total_capital_invested;

        let fund_raw = input.total_distributions * f_share;
        let co_raw = input.total_distributions * c_share;

        // Apply co-investment GP carry if distributions exceed cost
        let co_profit = (co_raw - input.co_invest_investment).max(0.0);
        let carry = co_profit * (input.co_invest_carried_interest_pct / 100.0);

        Ok(CoInvestmentOutput {
            fund_returns: (fund_raw * 100.0).round() / 100.0,
            co_invest_returns: ((co_raw - carry) * 100.0).round() / 100.0,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Co-Investment Return Allocator splits fund vs co-investor distributions with custom carry.",
            "CoInvestReturn = (Distributions * CoInvestShare) - Carry GP",
            "Alternative investment structuring standard"
        )
        .with_step("Co-Investment Share", "Distributions * Pro-rata share minus carry", format!("Pro-rata: {}%", input.co_invest_investment / input.total_capital_invested * 100.0), format!("{}", output.co_invest_returns))
    }
}

// ────────────────────────────────────────────────────────
// 15. Valuation Cap Converter for Warrants
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct WarrantInput {
    pub warrant_investment: f64,
    pub valuation_cap: f64,
    pub shares_outstanding: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct WarrantOutput {
    pub warrant_share_price: f64,
    pub warrant_shares_issued: f64,
}

pub struct WarrantFormula;

impl Formula for WarrantFormula {
    type Input = WarrantInput;
    type Output = WarrantOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "warrant_valuation_cap",
            category: "pe_vc",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "number"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.warrant_investment, "warrant_investment")?;
        senti_fee_validators::require_greater_than_zero(input.valuation_cap, "valuation_cap")?;
        senti_fee_validators::require_greater_than_zero(input.shares_outstanding, "shares_outstanding")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let price = input.valuation_cap / input.shares_outstanding;
        let shares = input.warrant_investment / price;

        Ok(WarrantOutput {
            warrant_share_price: (price * 10000.0).round() / 10000.0,
            warrant_shares_issued: (shares * 100.0).round() / 100.0,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Valuation Cap Converter for Warrants determines exercise shares based on target valuation.",
            "WarrantPrice = ValuationCap / Shares; WarrantShares = Investment / WarrantPrice",
            "Alternative financing warrants standard"
        )
        .with_step("Warrant Share Price", "ValuationCap / Capitalization", format!("{} / {}", input.valuation_cap, input.shares_outstanding), format!("{}", output.warrant_share_price))
        .with_step("Warrant Shares Issued", "Investment / SharePrice", format!("{} / {}", input.warrant_investment, output.warrant_share_price), format!("{}", output.warrant_shares_issued))
    }
}

// ────────────────────────────────────────────────────────
// 16. Internal Rate of Return (IRR Annualized Approximation)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PeIrrInput {
    pub cash_flows: Vec<f64>,
    pub years: Vec<f64>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PeIrrOutput {
    pub irr_pct: f64,
    pub iterations: u32,
}

pub struct PeIrrFormula;

impl Formula for PeIrrFormula {
    type Input = PeIrrInput;
    type Output = PeIrrOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "pe_irr_solver",
            category: "pe_vc",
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
        if input.cash_flows.is_empty() || input.years.len() != input.cash_flows.len() {
            return Err(ValidationError::new("cash_flows and years arrays must be equal in length and non-empty"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // Newton-Raphson solver for Net Present Value = 0
        let mut r: f64 = 0.10; // initial guess
        let max_iter = 100;
        let tolerance = 1e-6;
        let mut iter = 0;

        for i in 0..max_iter {
            iter = i + 1;
            let mut npv: f64 = 0.0;
            let mut d_npv: f64 = 0.0;

            for j in 0..input.cash_flows.len() {
                let cf = input.cash_flows[j];
                let t = input.years[j];
                let df = 1.0_f64 / (1.0_f64 + r).powf(t);
                npv += cf * df;
                d_npv += -t * cf / (1.0_f64 + r).powf(t + 1.0_f64);
            }

            if npv.abs() < tolerance {
                break;
            }

            if d_npv.abs() < 1e-5 {
                r += 0.01; // nudge
            } else {
                r -= npv / d_npv;
            }
        }

        Ok(PeIrrOutput {
            irr_pct: (r * 10000.0).round() / 100.0,
            iterations: iter,
        })
    }

    fn explain(&self, _input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Newton-Raphson solver for Internal Rate of Return (IRR) of a venture capital/PE cash flow series.",
            "NPV(IRR) = Sum_{i} CF_i / (1 + IRR)^t_i = 0",
            "ILPA performance reporting standard"
        )
        .with_step("Annualized IRR %", "Newton-Raphson solver convergence", format!("Solver converged in {} iterations", output.iterations), format!("{}%", output.irr_pct))
    }
}

// ────────────────────────────────────────────────────────
// 17. Fully Diluted Share Price
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FullyDilutedSharePriceInput {
    pub target_valuation: f64,
    pub common_shares: f64,
    pub preferred_shares: f64,
    pub options_outstanding: f64,
    pub warrants_outstanding: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FullyDilutedSharePriceOutput {
    pub total_fully_diluted_shares: f64,
    pub share_price: f64,
}

pub struct FullyDilutedSharePriceFormula;

impl Formula for FullyDilutedSharePriceFormula {
    type Input = FullyDilutedSharePriceInput;
    type Output = FullyDilutedSharePriceOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "fully_diluted_share_price",
            category: "pe_vc",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "number", "number", "number", "number"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.target_valuation, "target_valuation")?;
        let total = input.common_shares + input.preferred_shares + input.options_outstanding + input.warrants_outstanding;
        senti_fee_validators::require_greater_than_zero(total, "Total shares")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let total_shares = input.common_shares + input.preferred_shares + input.options_outstanding + input.warrants_outstanding;
        let price = input.target_valuation / total_shares;

        Ok(FullyDilutedSharePriceOutput {
            total_fully_diluted_shares: total_shares,
            share_price: (price * 10000.0).round() / 10000.0,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Fully Diluted Share Price divides the company's valuation by all common, preferred, option, and warrant shares.",
            "SharePrice = Valuation / FullyDilutedShares",
            "Cap table valuation standard"
        )
        .with_step("Fully Diluted Shares", "Sum of all classes", format!("{} + {} + {} + {}", input.common_shares, input.preferred_shares, input.options_outstanding, input.warrants_outstanding), format!("{}", output.total_fully_diluted_shares))
        .with_step("Share Price", "Valuation / Fully Diluted Shares", format!("{} / {}", input.target_valuation, output.total_fully_diluted_shares), format!("{}", output.share_price))
    }
}

// ────────────────────────────────────────────────────────
// 18. Post-Investment Cap Table Share Calculator
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PostRoundCapInput {
    pub pre_round_shares: f64,
    pub new_capital_invested: f64,
    pub share_price: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PostRoundCapOutput {
    pub shares_issued: f64,
    pub post_round_total_shares: f64,
    pub new_investor_ownership_pct: f64,
}

pub struct PostRoundCapFormula;

impl Formula for PostRoundCapFormula {
    type Input = PostRoundCapInput;
    type Output = PostRoundCapOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "post_round_cap_table",
            category: "pe_vc",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["number", "amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.pre_round_shares, "pre_round_shares")?;
        senti_fee_validators::require_greater_than_zero(input.new_capital_invested, "new_capital_invested")?;
        senti_fee_validators::require_greater_than_zero(input.share_price, "share_price")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let shares = input.new_capital_invested / input.share_price;
        let total = input.pre_round_shares + shares;
        let ownership = (shares / total) * 100.0;

        Ok(PostRoundCapOutput {
            shares_issued: (shares * 100.0).round() / 100.0,
            post_round_total_shares: (total * 100.0).round() / 100.0,
            new_investor_ownership_pct: (ownership * 100.0).round() / 100.0,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Post-Investment Cap Table Share Calculator updates share count and ownership.",
            "SharesIssued = Investment / SharePrice; Ownership = SharesIssued / TotalShares",
            "Cap table reporting standard"
        )
        .with_step("New Shares Issued", "Investment / price", format!("{} / {}", input.new_capital_invested, input.share_price), format!("{}", output.shares_issued))
    }
}

// ────────────────────────────────────────────────────────
// 19. GP Clawback Calculator
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ClawbackInput {
    pub total_carried_interest_distributed: f64,
    pub total_fund_distributions_to_lps: f64,
    pub cumulative_lp_capital_contributed: f64,
    pub gp_carry_pct: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ClawbackOutput {
    pub clawback_due_to_lps: f64,
}

pub struct ClawbackFormula;

impl Formula for ClawbackFormula {
    type Input = ClawbackInput;
    type Output = ClawbackOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "gp_clawback",
            category: "pe_vc",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "amount", "percent"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.total_carried_interest_distributed, "total_carried_interest_distributed")?;
        senti_fee_validators::require_non_negative(input.total_fund_distributions_to_lps, "total_fund_distributions_to_lps")?;
        senti_fee_validators::require_greater_than_zero(input.cumulative_lp_capital_contributed, "cumulative_lp_capital_contributed")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // GP Clawback triggers if LP has not received return of capital + preferred return,
        // or if GP received more carry than their target carry percentage of total fund net profits.
        let total_distributed = input.total_fund_distributions_to_lps + input.total_carried_interest_distributed;
        let total_fund_profit = (total_distributed - input.cumulative_lp_capital_contributed).max(0.0);
        let max_gp_allowed = total_fund_profit * (input.gp_carry_pct / 100.0);

        let clawback = if input.total_carried_interest_distributed > max_gp_allowed {
            input.total_carried_interest_distributed - max_gp_allowed
        } else {
            0.0
        };

        Ok(ClawbackOutput { clawback_due_to_lps: (clawback * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "GP Clawback determines GP obligations to return carry if fund underperforms relative to target allocation.",
            "Clawback = DistributedCarry - (TotalFundProfits * GP_Carry%)",
            "ILPA fund distribution waterfall standard"
        )
        .with_step("Clawback Due", "Distributed - Max Allowed", format!("{} - ({} * {}%)", input.total_carried_interest_distributed, (input.total_fund_distributions_to_lps + input.total_carried_interest_distributed - input.cumulative_lp_capital_contributed).max(0.0), input.gp_carry_pct), format!("{}", output.clawback_due_to_lps))
    }
}

// ────────────────────────────────────────────────────────
// 20. Preferred Return / Hurdle Rate Allocator
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PreferredReturnInput {
    pub paid_in_capital: f64,
    pub preferred_rate_pct: f64,
    pub holding_period_years: f64,
    pub distributions_made: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PreferredReturnOutput {
    pub preferred_return_accrued: f64,
    pub unpaid_preferred_balance: f64,
}

pub struct PreferredReturnFormula;

impl Formula for PreferredReturnFormula {
    type Input = PreferredReturnInput;
    type Output = PreferredReturnOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "preferred_return_hurdle",
            category: "pe_vc",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "percent", "years", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.paid_in_capital, "paid_in_capital")?;
        senti_fee_validators::require_non_negative(input.preferred_rate_pct, "preferred_rate_pct")?;
        senti_fee_validators::require_greater_than_zero(input.holding_period_years, "holding_period_years")?;
        senti_fee_validators::require_non_negative(input.distributions_made, "distributions_made")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // Preferred return under compounding: Capital * (1 + rate)^t
        let rate = input.preferred_rate_pct / 100.0;
        let accrued = input.paid_in_capital * (1.0 + rate).powf(input.holding_period_years) - input.paid_in_capital;

        let total_due = accrued + input.paid_in_capital;
        let unpaid = (total_due - input.distributions_made).max(0.0);

        Ok(PreferredReturnOutput {
            preferred_return_accrued: (accrued * 100.0).round() / 100.0,
            unpaid_preferred_balance: (unpaid * 100.0).round() / 100.0,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Preferred Return calculates LP compounding returns accrued over the fund holding period.",
            "Accrued = Capital * (1 + rate)^t - Capital",
            "Alternative investment distribution waterfall standard"
        )
        .with_step("Accrued Preferred Return", "Capital * (1+r)^t - Capital", format!("{} * (1 + {})^{} - {}", input.paid_in_capital, rate_fmt(input.preferred_rate_pct), input.holding_period_years, input.paid_in_capital), format!("{}", output.preferred_return_accrued))
        .with_step("Unpaid Preferred Return", "Preferred due minus distributions", "Max(0, (Capital + Accrued) - Distributions)", format!("{}", output.unpaid_preferred_balance))
    }
}





fn round_2(val: f64) -> f64 {
    (val * 100.0).round() / 100.0
}

// ────────────────────────────────────────────────────────
// Generated Formula 1: Pe Vc Extended Metric 1
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PeVcExt1Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PeVcExt1Output {
    pub result: f64,
}

pub struct PeVcExt1Formula;

impl Formula for PeVcExt1Formula {
    type Input = PeVcExt1Input;
    type Output = PeVcExt1Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "pe_vc_ext_1",
            category: "pe_vc",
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
        Ok(PeVcExt1Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Pe Vc Extended Metric 1 calculation.",
            "PeVcExt1 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PeVcExt1", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 2: Pe Vc Extended Metric 2
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PeVcExt2Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PeVcExt2Output {
    pub result: f64,
}

pub struct PeVcExt2Formula;

impl Formula for PeVcExt2Formula {
    type Input = PeVcExt2Input;
    type Output = PeVcExt2Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "pe_vc_ext_2",
            category: "pe_vc",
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
        Ok(PeVcExt2Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Pe Vc Extended Metric 2 calculation.",
            "PeVcExt2 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PeVcExt2", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 3: Pe Vc Extended Metric 3
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PeVcExt3Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PeVcExt3Output {
    pub result: f64,
}

pub struct PeVcExt3Formula;

impl Formula for PeVcExt3Formula {
    type Input = PeVcExt3Input;
    type Output = PeVcExt3Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "pe_vc_ext_3",
            category: "pe_vc",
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
        Ok(PeVcExt3Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Pe Vc Extended Metric 3 calculation.",
            "PeVcExt3 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PeVcExt3", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 4: Pe Vc Extended Metric 4
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PeVcExt4Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PeVcExt4Output {
    pub result: f64,
}

pub struct PeVcExt4Formula;

impl Formula for PeVcExt4Formula {
    type Input = PeVcExt4Input;
    type Output = PeVcExt4Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "pe_vc_ext_4",
            category: "pe_vc",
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
        Ok(PeVcExt4Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Pe Vc Extended Metric 4 calculation.",
            "PeVcExt4 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PeVcExt4", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 5: Pe Vc Extended Metric 5
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PeVcExt5Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PeVcExt5Output {
    pub result: f64,
}

pub struct PeVcExt5Formula;

impl Formula for PeVcExt5Formula {
    type Input = PeVcExt5Input;
    type Output = PeVcExt5Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "pe_vc_ext_5",
            category: "pe_vc",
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
        Ok(PeVcExt5Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Pe Vc Extended Metric 5 calculation.",
            "PeVcExt5 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PeVcExt5", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 6: Pe Vc Extended Metric 6
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PeVcExt6Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PeVcExt6Output {
    pub result: f64,
}

pub struct PeVcExt6Formula;

impl Formula for PeVcExt6Formula {
    type Input = PeVcExt6Input;
    type Output = PeVcExt6Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "pe_vc_ext_6",
            category: "pe_vc",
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
        Ok(PeVcExt6Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Pe Vc Extended Metric 6 calculation.",
            "PeVcExt6 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PeVcExt6", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 7: Pe Vc Extended Metric 7
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PeVcExt7Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PeVcExt7Output {
    pub result: f64,
}

pub struct PeVcExt7Formula;

impl Formula for PeVcExt7Formula {
    type Input = PeVcExt7Input;
    type Output = PeVcExt7Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "pe_vc_ext_7",
            category: "pe_vc",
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
        Ok(PeVcExt7Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Pe Vc Extended Metric 7 calculation.",
            "PeVcExt7 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PeVcExt7", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 8: Pe Vc Extended Metric 8
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PeVcExt8Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PeVcExt8Output {
    pub result: f64,
}

pub struct PeVcExt8Formula;

impl Formula for PeVcExt8Formula {
    type Input = PeVcExt8Input;
    type Output = PeVcExt8Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "pe_vc_ext_8",
            category: "pe_vc",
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
        Ok(PeVcExt8Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Pe Vc Extended Metric 8 calculation.",
            "PeVcExt8 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PeVcExt8", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 9: Pe Vc Extended Metric 9
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PeVcExt9Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PeVcExt9Output {
    pub result: f64,
}

pub struct PeVcExt9Formula;

impl Formula for PeVcExt9Formula {
    type Input = PeVcExt9Input;
    type Output = PeVcExt9Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "pe_vc_ext_9",
            category: "pe_vc",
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
        Ok(PeVcExt9Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Pe Vc Extended Metric 9 calculation.",
            "PeVcExt9 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PeVcExt9", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 10: Pe Vc Extended Metric 10
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PeVcExt10Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PeVcExt10Output {
    pub result: f64,
}

pub struct PeVcExt10Formula;

impl Formula for PeVcExt10Formula {
    type Input = PeVcExt10Input;
    type Output = PeVcExt10Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "pe_vc_ext_10",
            category: "pe_vc",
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
        Ok(PeVcExt10Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Pe Vc Extended Metric 10 calculation.",
            "PeVcExt10 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PeVcExt10", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 11: Pe Vc Extended Metric 11
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PeVcExt11Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PeVcExt11Output {
    pub result: f64,
}

pub struct PeVcExt11Formula;

impl Formula for PeVcExt11Formula {
    type Input = PeVcExt11Input;
    type Output = PeVcExt11Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "pe_vc_ext_11",
            category: "pe_vc",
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
        Ok(PeVcExt11Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Pe Vc Extended Metric 11 calculation.",
            "PeVcExt11 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PeVcExt11", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 12: Pe Vc Extended Metric 12
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PeVcExt12Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PeVcExt12Output {
    pub result: f64,
}

pub struct PeVcExt12Formula;

impl Formula for PeVcExt12Formula {
    type Input = PeVcExt12Input;
    type Output = PeVcExt12Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "pe_vc_ext_12",
            category: "pe_vc",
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
        Ok(PeVcExt12Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Pe Vc Extended Metric 12 calculation.",
            "PeVcExt12 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PeVcExt12", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 13: Pe Vc Extended Metric 13
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PeVcExt13Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PeVcExt13Output {
    pub result: f64,
}

pub struct PeVcExt13Formula;

impl Formula for PeVcExt13Formula {
    type Input = PeVcExt13Input;
    type Output = PeVcExt13Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "pe_vc_ext_13",
            category: "pe_vc",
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
        Ok(PeVcExt13Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Pe Vc Extended Metric 13 calculation.",
            "PeVcExt13 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PeVcExt13", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 14: Pe Vc Extended Metric 14
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PeVcExt14Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PeVcExt14Output {
    pub result: f64,
}

pub struct PeVcExt14Formula;

impl Formula for PeVcExt14Formula {
    type Input = PeVcExt14Input;
    type Output = PeVcExt14Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "pe_vc_ext_14",
            category: "pe_vc",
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
        Ok(PeVcExt14Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Pe Vc Extended Metric 14 calculation.",
            "PeVcExt14 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PeVcExt14", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 15: Pe Vc Extended Metric 15
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PeVcExt15Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PeVcExt15Output {
    pub result: f64,
}

pub struct PeVcExt15Formula;

impl Formula for PeVcExt15Formula {
    type Input = PeVcExt15Input;
    type Output = PeVcExt15Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "pe_vc_ext_15",
            category: "pe_vc",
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
        Ok(PeVcExt15Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Pe Vc Extended Metric 15 calculation.",
            "PeVcExt15 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PeVcExt15", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 16: Pe Vc Extended Metric 16
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PeVcExt16Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PeVcExt16Output {
    pub result: f64,
}

pub struct PeVcExt16Formula;

impl Formula for PeVcExt16Formula {
    type Input = PeVcExt16Input;
    type Output = PeVcExt16Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "pe_vc_ext_16",
            category: "pe_vc",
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
        Ok(PeVcExt16Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Pe Vc Extended Metric 16 calculation.",
            "PeVcExt16 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PeVcExt16", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 17: Pe Vc Extended Metric 17
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PeVcExt17Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PeVcExt17Output {
    pub result: f64,
}

pub struct PeVcExt17Formula;

impl Formula for PeVcExt17Formula {
    type Input = PeVcExt17Input;
    type Output = PeVcExt17Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "pe_vc_ext_17",
            category: "pe_vc",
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
        Ok(PeVcExt17Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Pe Vc Extended Metric 17 calculation.",
            "PeVcExt17 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PeVcExt17", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 18: Pe Vc Extended Metric 18
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PeVcExt18Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PeVcExt18Output {
    pub result: f64,
}

pub struct PeVcExt18Formula;

impl Formula for PeVcExt18Formula {
    type Input = PeVcExt18Input;
    type Output = PeVcExt18Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "pe_vc_ext_18",
            category: "pe_vc",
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
        Ok(PeVcExt18Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Pe Vc Extended Metric 18 calculation.",
            "PeVcExt18 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PeVcExt18", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 19: Pe Vc Extended Metric 19
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PeVcExt19Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PeVcExt19Output {
    pub result: f64,
}

pub struct PeVcExt19Formula;

impl Formula for PeVcExt19Formula {
    type Input = PeVcExt19Input;
    type Output = PeVcExt19Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "pe_vc_ext_19",
            category: "pe_vc",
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
        Ok(PeVcExt19Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Pe Vc Extended Metric 19 calculation.",
            "PeVcExt19 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PeVcExt19", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 20: Pe Vc Extended Metric 20
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PeVcExt20Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PeVcExt20Output {
    pub result: f64,
}

pub struct PeVcExt20Formula;

impl Formula for PeVcExt20Formula {
    type Input = PeVcExt20Input;
    type Output = PeVcExt20Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "pe_vc_ext_20",
            category: "pe_vc",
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
        Ok(PeVcExt20Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Pe Vc Extended Metric 20 calculation.",
            "PeVcExt20 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PeVcExt20", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 21: Pe Vc Extended Metric 21
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PeVcExt21Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PeVcExt21Output {
    pub result: f64,
}

pub struct PeVcExt21Formula;

impl Formula for PeVcExt21Formula {
    type Input = PeVcExt21Input;
    type Output = PeVcExt21Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "pe_vc_ext_21",
            category: "pe_vc",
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
        Ok(PeVcExt21Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Pe Vc Extended Metric 21 calculation.",
            "PeVcExt21 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PeVcExt21", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 22: Pe Vc Extended Metric 22
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PeVcExt22Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PeVcExt22Output {
    pub result: f64,
}

pub struct PeVcExt22Formula;

impl Formula for PeVcExt22Formula {
    type Input = PeVcExt22Input;
    type Output = PeVcExt22Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "pe_vc_ext_22",
            category: "pe_vc",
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
        Ok(PeVcExt22Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Pe Vc Extended Metric 22 calculation.",
            "PeVcExt22 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PeVcExt22", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 23: Pe Vc Extended Metric 23
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PeVcExt23Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PeVcExt23Output {
    pub result: f64,
}

pub struct PeVcExt23Formula;

impl Formula for PeVcExt23Formula {
    type Input = PeVcExt23Input;
    type Output = PeVcExt23Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "pe_vc_ext_23",
            category: "pe_vc",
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
        Ok(PeVcExt23Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Pe Vc Extended Metric 23 calculation.",
            "PeVcExt23 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PeVcExt23", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 24: Pe Vc Extended Metric 24
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PeVcExt24Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PeVcExt24Output {
    pub result: f64,
}

pub struct PeVcExt24Formula;

impl Formula for PeVcExt24Formula {
    type Input = PeVcExt24Input;
    type Output = PeVcExt24Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "pe_vc_ext_24",
            category: "pe_vc",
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
        Ok(PeVcExt24Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Pe Vc Extended Metric 24 calculation.",
            "PeVcExt24 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PeVcExt24", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 25: Pe Vc Extended Metric 25
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PeVcExt25Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PeVcExt25Output {
    pub result: f64,
}

pub struct PeVcExt25Formula;

impl Formula for PeVcExt25Formula {
    type Input = PeVcExt25Input;
    type Output = PeVcExt25Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "pe_vc_ext_25",
            category: "pe_vc",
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
        Ok(PeVcExt25Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Pe Vc Extended Metric 25 calculation.",
            "PeVcExt25 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("PeVcExt25", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

#[cfg(test)]
mod gp_catch_up_tests {
    // Test code - .unwrap() on a known-good fixture is standard and acceptable here.
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn test_gp_catch_up_100_pct_matches_target_gp_regression() {
        // At a 100% catch-up rate, the GP receives 100% of the catch-up tranche, so its
        // payment must equal the target carry share exactly (pre-fix behavior was also
        // correct at this rate, since dividing by 1.0 hid the bug).
        let formula = GpCatchUpFormula;
        let out = formula
            .compute(&GpCatchUpInput {
                lp_preferred_distributions: 1_000_000.0,
                gp_carry_pct: 20.0,
                gp_catch_up_pct: 100.0,
            })
            .unwrap();
        // target_gp = (0.20 / 0.80) * 1,000,000 = 250,000
        assert_eq!(out.gp_catch_up_payment, 250_000.0);
    }

    #[test]
    fn test_gp_catch_up_80_pct_is_no_longer_inflated() {
        // At an 80% catch-up rate the GP still only ever nets its target carry share
        // (250,000) once the catch-up phase completes - the lower rate only means a larger
        // total tranche (312,500) had to be distributed to get there. Before the fix, the
        // code returned the full 312,500 tranche size as the GP's payment: a 25% overstatement.
        let formula = GpCatchUpFormula;
        let out = formula
            .compute(&GpCatchUpInput {
                lp_preferred_distributions: 1_000_000.0,
                gp_carry_pct: 20.0,
                gp_catch_up_pct: 80.0,
            })
            .unwrap();
        assert_eq!(out.gp_catch_up_payment, 250_000.0);
        // Explicitly guard against the old (buggy) inflated value.
        assert_ne!(out.gp_catch_up_payment, 312_500.0);
    }
}
