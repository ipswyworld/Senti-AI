//! # Wealth Management & Private Banking Formula Suite
//!
//! Contains 20 formulas modeling asset allocation returns, tactical adjustments, rebalancing costs
//! and triggers, advisory fees, tax-loss harvesting, tax alpha, estate taxes, wealth transfer efficiency,
//! charitable benefits, concentration risk, client hurdle checks, portfolio drift, discretionary mandates,
//! family office overhead, fiduciary liability, and trust distributions.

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
pub struct AllocationReturnInput {
    pub weights: Vec<f64>,
    pub returns: Vec<f64>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RebalanceInput {
    pub current_weight: f64,
    pub target_weight: f64,
    pub tolerance: f64,
}

// ────────────────────────────────────────────────────────
// 1. Strategic Asset Allocation Return
// ────────────────────────────────────────────────────────

pub struct StrategicAssetAllocationReturnFormula;

impl Formula for StrategicAssetAllocationReturnFormula {
    type Input = AllocationReturnInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "strategic_asset_allocation_return",
            category: "wealth_management",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rates", "rates"],
            output_unit: "rate",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        if input.weights.is_empty() || input.weights.len() != input.returns.len() {
            return Err(ValidationError::new("weights and returns must be non-empty and equal length"));
        }
        for &w in &input.weights {
            require_percentage(w, "weight")?;
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let weighted_return: f64 = input.weights.iter().zip(input.returns.iter())
            .map(|(&w, &r)| w * r)
            .sum();
        Ok(ValueOutput { value: round_rate(weighted_return) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the weighted expected return of the strategic asset allocation policy portfolio.",
            "SAA Return = Sum(Weight_i * Return_i)",
            "Policy portfolio benchmarks standard"
        )
        .with_step("SAA Return", "Weighted Sum", format!("Sum(W_i * R_i) for {} assets", input.weights.len()), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 2. Tactical Allocation Impact
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TacticalImpactInput {
    pub tactical_weights: Vec<f64>,
    pub strategic_weights: Vec<f64>,
    pub asset_returns: Vec<f64>,
}

pub struct TacticalAllocationImpactFormula;

impl Formula for TacticalAllocationImpactFormula {
    type Input = TacticalImpactInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "tactical_allocation_impact",
            category: "wealth_management",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rates", "rates", "rates"],
            output_unit: "rate",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        if input.tactical_weights.len() != input.strategic_weights.len() || input.tactical_weights.len() != input.asset_returns.len() {
            return Err(ValidationError::new("all inputs must be of equal length"));
        }
        for &w in &input.tactical_weights {
            require_percentage(w, "tactical_weight")?;
        }
        for &w in &input.strategic_weights {
            require_percentage(w, "strategic_weight")?;
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // Tactical Impact = Sum((Tactical_Weight_i - Strategic_Weight_i) * Return_i)
        let impact: f64 = input.tactical_weights.iter().zip(input.strategic_weights.iter()).zip(input.asset_returns.iter())
            .map(|((&tw, &sw), &r)| (tw - sw) * r)
            .sum();
        Ok(ValueOutput { value: round_rate(impact) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the tactical asset allocation value-add (active return) versus strategic policy.",
            "Tactical Impact = Sum((Tactical Weight - Strategic Weight) * Return)",
            "Active portfolio management attribution"
        )
        .with_step("Tactical Impact", "Sum((TW - SW) * R)", format!("Attribution for {} assets", input.tactical_weights.len()), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 3. Portfolio Rebalancing Cost
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RebalanceCostInput {
    pub trade_sizes: Vec<f64>,
    pub transaction_cost_pct: f64, // fraction
}

pub struct PortfolioRebalancingCostFormula;

impl Formula for PortfolioRebalancingCostFormula {
    type Input = RebalanceCostInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "portfolio_rebalancing_cost",
            category: "wealth_management",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amounts", "rate"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        for &size in &input.trade_sizes {
            senti_fee_validators::require_non_negative(size, "trade_size")?;
        }
        require_percentage(input.transaction_cost_pct, "transaction_cost_pct")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let total_trades: f64 = input.trade_sizes.iter().sum();
        Ok(ValueOutput { value: round_2(total_trades * input.transaction_cost_pct) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Estimates transaction friction cost incurred during portfolio rebalancing trades.",
            "Rebalancing Cost = Sum(|Trade Size|) * Transaction Cost %",
            "Execution costs standard guidelines"
        )
        .with_step("Rebalancing Cost", "Total Trades * Cost %", format!("{} * {}", input.trade_sizes.iter().sum::<f64>(), input.transaction_cost_pct), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 4. Rebalancing Threshold Trigger
// ────────────────────────────────────────────────────────

pub struct RebalancingThresholdTriggerFormula;

impl Formula for RebalancingThresholdTriggerFormula {
    type Input = RebalanceInput;
    type Output = ValueOutput; // 1.0 if rebalance required, 0.0 otherwise

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "rebalancing_threshold_trigger",
            category: "wealth_management",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rate", "rate", "rate"],
            output_unit: "indicator",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        require_percentage(input.current_weight, "current_weight")?;
        require_percentage(input.target_weight, "target_weight")?;
        require_percentage(input.tolerance, "tolerance")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let diff = (input.current_weight - input.target_weight).abs();
        let trigger = if diff > input.tolerance { 1.0 } else { 0.0 };
        Ok(ValueOutput { value: trigger })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Triggers rebalancing warning if asset drift exceeds the strategic tolerance band.",
            "Rebalance Required = 1.0 if |Current - Target| > Tolerance else 0.0",
            "Portfolio rebalancing threshold rules"
        )
        .with_step("Trigger Status", "Drift > Tolerance", format!("{} > {}", (input.current_weight - input.target_weight).abs(), input.tolerance), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 5. Advisory Fee Impact
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AdvisoryFeeInput {
    pub initial_investment: f64,
    pub annual_return: f64, // fraction
    pub annual_advisory_fee: f64, // fraction
    pub years: f64,
}

pub struct AdvisoryFeeImpactFormula;

impl Formula for AdvisoryFeeImpactFormula {
    type Input = AdvisoryFeeInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "advisory_fee_impact",
            category: "wealth_management",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "rate", "rate", "years"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.initial_investment, "initial_investment")?;
        require_percentage(input.annual_return, "annual_return")?;
        require_percentage(input.annual_advisory_fee, "annual_advisory_fee")?;
        senti_fee_validators::require_non_negative(input.years, "years")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let gross_value = input.initial_investment * (1.0f64 + input.annual_return).powf(input.years);
        let net_return = input.annual_return - input.annual_advisory_fee;
        let net_value = input.initial_investment * (1.0f64 + net_return).powf(input.years);
        let drag = gross_value - net_value;
        Ok(ValueOutput { value: round_2(drag) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates total financial drag on portfolio growth caused by annual advisory fees.",
            "Drag = Initial * (1+r)^T - Initial * (1 + r - fee)^T",
            "Investment fee disclosure standards"
        )
        .with_step("Fee Drag", "Gross Value - Net Value", format!("Compounded growth differential over {} years", input.years), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 6. Tax-Loss Harvesting Benefit
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TaxHarvestInput {
    pub realised_losses: f64,
    pub capital_gains_tax_rate: f64, // fraction
}

pub struct TaxLossHarvestingBenefitFormula;

impl Formula for TaxLossHarvestingBenefitFormula {
    type Input = TaxHarvestInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "tax_loss_harvesting_benefit",
            category: "wealth_management",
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
        senti_fee_validators::require_non_negative(input.realised_losses, "realised_losses")?;
        require_percentage(input.capital_gains_tax_rate, "tax_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.realised_losses * input.capital_gains_tax_rate) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates tax savings generated by harvesting/realising capital losses to offset gains.",
            "Tax Savings = Realised Losses * Capital Gains Tax Rate",
            "Tax-efficient wealth advisory standards"
        )
        .with_step("Tax Savings", "Losses * Tax Rate", format!("{} * {}", input.realised_losses, input.capital_gains_tax_rate), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 7. Tax Alpha
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TaxAlphaInput {
    pub net_after_tax_return: f64, // fraction
    pub benchmark_after_tax_return: f64, // fraction
}

pub struct TaxAlphaFormula;

impl Formula for TaxAlphaFormula {
    type Input = TaxAlphaInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "tax_alpha",
            category: "wealth_management",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rate", "rate"],
            output_unit: "rate",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        require_percentage(input.net_after_tax_return, "after_tax_return")?;
        require_percentage(input.benchmark_after_tax_return, "benchmark_return")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_rate(input.net_after_tax_return - input.benchmark_after_tax_return) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Measures active return added through tax management strategies.",
            "Tax Alpha = Net After-Tax Return - Benchmark After-Tax Return",
            "Tax-efficient wealth advisory standards"
        )
        .with_step("Tax Alpha", "After-Tax Net - Benchmark", format!("{} - {}", input.net_after_tax_return, input.benchmark_after_tax_return), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 8. Estate Tax Liability
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct EstateTaxInput {
    pub gross_estate_value: f64,
    pub exemption_limit: f64,
    pub marginal_tax_rate: f64, // fraction
}

pub struct EstateTaxLiabilityFormula;

impl Formula for EstateTaxLiabilityFormula {
    type Input = EstateTaxInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "estate_tax_liability",
            category: "wealth_management",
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
        senti_fee_validators::require_non_negative(input.gross_estate_value, "gross_estate")?;
        senti_fee_validators::require_non_negative(input.exemption_limit, "exemption_limit")?;
        require_percentage(input.marginal_tax_rate, "marginal_tax_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let taxable = (input.gross_estate_value - input.exemption_limit).max(0.0);
        Ok(ValueOutput { value: round_2(taxable * input.marginal_tax_rate) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates expected estate tax liability on transmission of wealth.",
            "Estate Tax = Max(0, Estate Value - Exemption Limit) * Marginal Tax Rate",
            "Estate planning tax guidelines"
        )
        .with_step("Estate Tax", "Taxable Estate * Rate", format!("Max(0, {} - {}) * {}", input.gross_estate_value, input.exemption_limit, input.marginal_tax_rate), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 9. Wealth Transfer Efficiency
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct WealthTransferInput {
    pub net_amount_received: f64,
    pub gross_amount_transferred: f64,
}

pub struct WealthTransferEfficiencyFormula;

impl Formula for WealthTransferEfficiencyFormula {
    type Input = WealthTransferInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "wealth_transfer_efficiency",
            category: "wealth_management",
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
        senti_fee_validators::require_non_negative(input.net_amount_received, "net_received")?;
        senti_fee_validators::require_greater_than_zero(input.gross_amount_transferred, "gross_transferred")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.net_amount_received / input.gross_amount_transferred) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Measures the transfer efficiency ratio (net received vs gross assets transferred after taxes/fees).",
            "Efficiency % = (Net Received / Gross Transferred) * 100",
            "Estate planning efficiency metrics"
        )
        .with_step("Transfer Efficiency %", "Net / Gross * 100", format!("{} / {} * 100", input.net_amount_received, input.gross_amount_transferred), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 10. Charitable Giving Tax Benefit
// ────────────────────────────────────────────────────────

pub struct CharitableGivingTaxBenefitFormula;

impl Formula for CharitableGivingTaxBenefitFormula {
    type Input = TaxHarvestInput; // realised_losses = donation_amount, capital_gains_tax_rate = marginal_income_tax_rate
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "charitable_giving_tax_benefit",
            category: "wealth_management",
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
        senti_fee_validators::require_non_negative(input.realised_losses, "donation_amount")?;
        require_percentage(input.capital_gains_tax_rate, "marginal_tax_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.realised_losses * input.capital_gains_tax_rate) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates marginal tax deductions/savings from charitable philanthropy.",
            "Philanthropic Tax Savings = Donation Amount * Marginal Tax Rate",
            "Charitable estate planning rules"
        )
        .with_step("Philanthropic Savings", "Donation * Rate", format!("{} * {}", input.realised_losses, input.capital_gains_tax_rate), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 11. Concentrated Position Risk
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ConcentrationInput {
    pub allocation_weight: f64, // fraction of portfolio, e.g. 0.30
    pub asset_volatility: f64,
    pub asset_benchmark_correlation: f64,
}

pub struct ConcentratedPositionRiskFormula;

impl Formula for ConcentratedPositionRiskFormula {
    type Input = ConcentrationInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "concentrated_position_risk",
            category: "wealth_management",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rate", "rate", "ratio"],
            output_unit: "score",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        require_percentage(input.allocation_weight, "allocation_weight")?;
        senti_fee_validators::require_non_negative(input.asset_volatility, "asset_volatility")?;
        senti_fee_validators::require_range(input.asset_benchmark_correlation, -1.0, 1.0, "correlation")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // Position risk score = weight * volatility * (1 - correlation) * 100
        let risk = input.allocation_weight * input.asset_volatility * (1.0 - input.asset_benchmark_correlation) * 100.0;
        Ok(ValueOutput { value: round_2(risk) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Measures risk score of concentrated single-stock holdings relative to benchmark correlation.",
            "Concentration Risk = Weight * Volatility * (1 - Correlation) * 100",
            "Concentration risk guidelines"
        )
        .with_step("Concentration Risk", "Weight * Vol * (1-Corr) * 100", format!("{} * {} * (1 - {}) * 100", input.allocation_weight, input.asset_volatility, input.asset_benchmark_correlation), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 12. Diversification Benefit Portfolio
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DivBenefitInput {
    pub weighted_sum_volatilities: f64,
    pub portfolio_volatility: f64,
}

pub struct DiversificationBenefitPortfolioFormula;

impl Formula for DiversificationBenefitPortfolioFormula {
    type Input = DivBenefitInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "diversification_benefit_portfolio",
            category: "wealth_management",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rate", "rate"],
            output_unit: "rate",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.weighted_sum_volatilities, "weighted_vol_sum")?;
        senti_fee_validators::require_non_negative(input.portfolio_volatility, "portfolio_volatility")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let benefit = input.weighted_sum_volatilities - input.portfolio_volatility;
        Ok(ValueOutput { value: round_rate(benefit.max(0.0)) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates portfolio volatility reduction achieved through asset diversification.",
            "Diversification Benefit = Weighted Volatility Sum - Actual Portfolio Volatility",
            "Modern portfolio theory diversification metrics"
        )
        .with_step("Volatility Reduction", "Weighted Sum - Portfolio Vol", format!("{} - {}", input.weighted_sum_volatilities, input.portfolio_volatility), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 13. Private Banking Hurdle Check
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HurdleCheckInput {
    pub client_total_wealth: f64,
    pub service_tier_threshold: f64,
}

pub struct PrivateBankingHurdleCheckFormula;

impl Formula for PrivateBankingHurdleCheckFormula {
    type Input = HurdleCheckInput;
    type Output = ValueOutput; // 1.0 if qualified, 0.0 otherwise

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "private_banking_hurdle_check",
            category: "wealth_management",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "indicator",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.client_total_wealth, "client_total_wealth")?;
        senti_fee_validators::require_greater_than_zero(input.service_tier_threshold, "service_tier_threshold")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let qualified = if input.client_total_wealth >= input.service_tier_threshold { 1.0 } else { 0.0 };
        Ok(ValueOutput { value: qualified })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Verifies if client meets minimum asset threshold requirements for private banking services.",
            "Qualified = 1.0 if Wealth >= Service Tier Threshold else 0.0",
            "Private banking onboarding guidelines"
        )
        .with_step("Qualification check", "Wealth >= Threshold", format!("{} >= {}", input.client_total_wealth, input.service_tier_threshold), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 14. Portfolio Drift (Daily)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DriftInput {
    pub current_weights: Vec<f64>,
    pub target_weights: Vec<f64>,
}

pub struct PortfolioDriftDailyFormula;

impl Formula for PortfolioDriftDailyFormula {
    type Input = DriftInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "portfolio_drift_daily",
            category: "wealth_management",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rates", "rates"],
            output_unit: "rate",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        if input.current_weights.is_empty() || input.current_weights.len() != input.target_weights.len() {
            return Err(ValidationError::new("current and target weights must be non-empty and equal length"));
        }
        for &w in &input.current_weights {
            require_percentage(w, "current_weight")?;
        }
        for &w in &input.target_weights {
            require_percentage(w, "target_weight")?;
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // Portfolio Drift = 0.5 * Sum(|Current_i - Target_i|)
        let absolute_sum: f64 = input.current_weights.iter().zip(input.target_weights.iter())
            .map(|(&c, &t)| (c - t).abs())
            .sum();
        Ok(ValueOutput { value: round_rate(0.5 * absolute_sum) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates daily aggregate allocation drift relative to strategic SAA target policy weights.",
            "Drift = 0.5 * Sum(|Current Weight - Target Weight|)",
            "Portfolio tracking error guidelines"
        )
        .with_step("Daily Portfolio Drift", "0.5 * Sum(|C_i - T_i|)", format!("Calculated for {} asset categories", input.current_weights.len()), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 15. Discretionary Mandate Performance
// ────────────────────────────────────────────────────────

pub struct DiscretionaryMandatePerformanceFormula;

impl Formula for DiscretionaryMandatePerformanceFormula {
    type Input = TaxAlphaInput; // net_after_tax_return = actual discretionary return, benchmark_after_tax_return = benchmark return
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "discretionary_mandate_performance",
            category: "wealth_management",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rate", "rate"],
            output_unit: "rate",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        require_percentage(input.net_after_tax_return, "mandate_return")?;
        require_percentage(input.benchmark_after_tax_return, "benchmark_return")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_rate(input.net_after_tax_return - input.benchmark_after_tax_return) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Measures active return added by investment manager under discretionary client mandates.",
            "Mandate Alpha = Actual Return - Benchmark Return",
            "Discretionary performance standards"
        )
        .with_step("Mandate Performance", "Actual - Benchmark", format!("{} - {}", input.net_after_tax_return, input.benchmark_after_tax_return), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 16. Risk-Adjusted After-Fee Return
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RiskAdjustedFeeInput {
    pub gross_return: f64, // fraction
    pub fee_rate: f64, // fraction
    pub volatility: f64,
}

pub struct RiskAdjustedAfterFeeReturnFormula;

impl Formula for RiskAdjustedAfterFeeReturnFormula {
    type Input = RiskAdjustedFeeInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "risk_adjusted_after_fee_return",
            category: "wealth_management",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rate", "rate", "rate"],
            output_unit: "ratio",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        require_percentage(input.gross_return, "gross_return")?;
        require_percentage(input.fee_rate, "fee_rate")?;
        senti_fee_validators::require_greater_than_zero(input.volatility, "volatility")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let net = input.gross_return - input.fee_rate;
        Ok(ValueOutput { value: round_2(net / input.volatility) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates Sharpe-style risk-adjusted performance net of all advisory/management fees.",
            "Risk-Adjusted Net Return = (Gross Return - Fee Rate) / Volatility",
            "Advisory performance standard metrics"
        )
        .with_step("Net Sharpe", "Net Return / Volatility", format!("({} - {}) / {}", input.gross_return, input.fee_rate, input.volatility), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 17. Family Office Overhead Ratio
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OverheadInput {
    pub operating_costs: f64,
    pub assets_under_management: f64,
}

pub struct FamilyOfficeOverheadRatioFormula;

impl Formula for FamilyOfficeOverheadRatioFormula {
    type Input = OverheadInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "family_office_overhead_ratio",
            category: "wealth_management",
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
        senti_fee_validators::require_non_negative(input.operating_costs, "operating_costs")?;
        senti_fee_validators::require_greater_than_zero(input.assets_under_management, "aum")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.operating_costs / input.assets_under_management) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the overhead operational cost ratio of a family office structure relative to asset pool.",
            "Overhead Ratio % = (Operating Costs / AUM) * 100",
            "Family office cost benchmarking standards"
        )
        .with_step("Overhead Ratio %", "Costs / AUM * 100", format!("{} / {} * 100", input.operating_costs, input.assets_under_management), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 18. Fiduciary Liability Exposure
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FiduciaryInput {
    pub total_trust_assets: f64,
    pub breach_risk_probability: f64, // fraction
    pub estimated_remediation_costs: f64,
}

pub struct FiduciaryLiabilityExposureFormula;

impl Formula for FiduciaryLiabilityExposureFormula {
    type Input = FiduciaryInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "fiduciary_liability_exposure",
            category: "wealth_management",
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
        senti_fee_validators::require_non_negative(input.total_trust_assets, "total_trust_assets")?;
        require_percentage(input.breach_risk_probability, "breach_risk")?;
        senti_fee_validators::require_non_negative(input.estimated_remediation_costs, "remediation_costs")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // Exposure = Probability * (Total Trust Assets * 0.10 + Remediation Costs)
        let potential_damage = input.total_trust_assets * 0.10 + input.estimated_remediation_costs;
        Ok(ValueOutput { value: round_2(input.breach_risk_probability * potential_damage) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Estimates statistical expected liability exposure from breach of fiduciary trust duties.",
            "Exposure = Probability * (10% of Trust Assets + Remediation Costs)",
            "Trustee fiduciary risk assessment"
        )
        .with_step("Fiduciary Exposure", "Prob * Potential Damage", format!("{} * (0.1 * {} + {})", input.breach_risk_probability, input.total_trust_assets, input.estimated_remediation_costs), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 19. Multi-Generational Wealth Projection
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GenProjectionInput {
    pub initial_wealth: f64,
    pub annual_growth: f64, // fraction
    pub annual_inflation: f64, // fraction
    pub annual_spending: f64,
    pub years: f64,
}

pub struct MultiGenerationalWealthProjectionFormula;

impl Formula for MultiGenerationalWealthProjectionFormula {
    type Input = GenProjectionInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "multi_generational_wealth_projection",
            category: "wealth_management",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "rate", "rate", "amount", "years"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.initial_wealth, "initial_wealth")?;
        require_percentage(input.annual_growth, "growth_rate")?;
        require_percentage(input.annual_inflation, "inflation_rate")?;
        senti_fee_validators::require_non_negative(input.annual_spending, "annual_spending")?;
        senti_fee_validators::require_non_negative(input.years, "years")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // Real rate of return r_real = growth - inflation
        // Wealth_t = Initial * (1 + r_real)^T - Annual_Spending * [((1 + r_real)^T - 1) / r_real]
        let r = input.annual_growth - input.annual_inflation;
        let factor = (1.0f64 + r).powf(input.years);
        let compounded_wealth = input.initial_wealth * factor;
        let spending_compounded = if r != 0.0 {
            input.annual_spending * ((factor - 1.0) / r)
        } else {
            input.annual_spending * input.years
        };
        let final_wealth = (compounded_wealth - spending_compounded).max(0.0);
        Ok(ValueOutput { value: round_2(final_wealth) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Simulates wealth preservation value over multi-generational horizons adjusted for spending and inflation.",
            "Preserved Wealth = Initial * (1 + r_real)^T - Spending * Sinking Fund Factor",
            "Family trust wealth preservation modeling"
        )
        .with_step("Preserved Wealth", "Compounded SAA - Compounded Spending", format!("Growth: {}, Spending: {}, Horizon: {} years", input.annual_growth, input.annual_spending, input.years), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 20. Beneficiary Distribution Share
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DistributionInput {
    pub distributable_income: f64,
    pub payout_fraction: f64, // e.g. 0.04 (4% rule)
    pub beneficiary_count: f64,
}

pub struct BeneficiaryDistributionShareFormula;

impl Formula for BeneficiaryDistributionShareFormula {
    type Input = DistributionInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "beneficiary_distribution_share",
            category: "wealth_management",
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
        senti_fee_validators::require_non_negative(input.distributable_income, "distributable_income")?;
        require_percentage(input.payout_fraction, "payout_fraction")?;
        senti_fee_validators::require_greater_than_zero(input.beneficiary_count, "beneficiary_count")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let total_payout = input.distributable_income * input.payout_fraction;
        Ok(ValueOutput { value: round_2(total_payout / input.beneficiary_count) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates trust payout share per beneficiary under fractional distribution guidelines.",
            "Beneficiary Share = (Distributable Income * Payout %) / Beneficiary Count",
            "Trust distribution guidelines"
        )
        .with_step("Beneficiary share", "Total Payout / Count", format!("({} * {}) / {}", input.distributable_income, input.payout_fraction, input.beneficiary_count), format!("{}", output.value))
    }
}
