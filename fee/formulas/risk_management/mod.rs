//! # Enterprise Risk Management Formula Suite
//!
//! Contains 20 formulas modeling inherent and residual risk scores, composite risk matrices,
//! risk-adjusted returns, key risk indicators (KRIs), risk appetite utilization, control effectiveness,
//! risk aggregation, economic capital, operational losses, cyber financial impact, business continuity,
//! scenario severity, and risk budgets.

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
pub struct RiskScoreInput {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PoolInput {
    pub balances: Vec<f64>,
    pub rates_or_terms: Vec<f64>,
}

// ────────────────────────────────────────────────────────
// 1. Composite Risk Score
// ────────────────────────────────────────────────────────

pub struct RiskScoreCompositeFormula;

impl Formula for RiskScoreCompositeFormula {
    type Input = RiskScoreInput; // factor_a = likelihood (1-5), factor_b = impact (1-5)
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "risk_score_composite",
            category: "risk_management",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["score", "score"],
            output_unit: "score",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_range(input.factor_a, 1.0, 5.0, "likelihood")?;
        senti_fee_validators::require_range(input.factor_b, 1.0, 5.0, "impact")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.factor_a * input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the composite risk score using standard likelihood-impact matrix.",
            "Composite Risk Score = Likelihood * Impact",
            "Enterprise Risk Management Heatmap Standard"
        )
        .with_step("Composite Risk Score", "Likelihood * Impact", format!("{} * {}", input.factor_a, input.factor_b), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 2. Residual Risk Score
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ResidualRiskInput {
    pub inherent_risk_score: f64,
    pub control_effectiveness: f64, // fraction, e.g. 0.80
}

pub struct ResidualRiskScoreFormula;

impl Formula for ResidualRiskScoreFormula {
    type Input = ResidualRiskInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "residual_risk_score",
            category: "risk_management",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["score", "rate"],
            output_unit: "score",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.inherent_risk_score, "inherent_risk_score")?;
        require_percentage(input.control_effectiveness, "control_effectiveness")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let residual = input.inherent_risk_score * (1.0f64 - input.control_effectiveness);
        Ok(ValueOutput { value: round_2(residual) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates residual risk score after controls are applied.",
            "Residual Risk Score = Inherent Risk Score * (1 - Control Effectiveness)",
            "Enterprise Risk Management COSO standard"
        )
        .with_step("Residual Risk Score", "Inherent * (1 - Control)", format!("{} * (1 - {})", input.inherent_risk_score, input.control_effectiveness), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 3. Risk-Adjusted Return
// ────────────────────────────────────────────────────────

pub struct RiskAdjustedReturnFormula;

impl Formula for RiskAdjustedReturnFormula {
    type Input = RiskScoreInput; // factor_a = expected_return (amount or rate), factor_b = risk_score
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "risk_adjusted_return",
            category: "risk_management",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "score"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.factor_b, "risk_score")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.factor_a / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Normalises project or unit returns relative to its risk rating score.",
            "Risk-Adjusted Return = Expected Return / Risk Score",
            "Risk-adjusted capital performance metrics"
        )
        .with_step("Risk-Adjusted Return", "Return / Risk Score", format!("{} / {}", input.factor_a, input.factor_b), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 4. Key Risk Indicator (KRI) Breach
// ────────────────────────────────────────────────────────

pub struct KeyRiskIndicatorBreachFormula;

impl Formula for KeyRiskIndicatorBreachFormula {
    type Input = RiskScoreInput; // factor_a = current_kri_value, factor_b = threshold_limit
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "key_risk_indicator_breach",
            category: "risk_management",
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
        senti_fee_validators::require_greater_than_zero(input.factor_b, "threshold_limit")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.factor_a / input.factor_b) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the threshold utilization percentage of a Key Risk Indicator (KRI) metric.",
            "KRI Utilization % = (Current KRI Value / Threshold Limit) * 100",
            "Operational risk metrics standard"
        )
        .with_step("KRI Utilization %", "Current / Threshold * 100", format!("{} / {} * 100", input.factor_a, input.factor_b), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 5. Risk Appetite Utilization
// ────────────────────────────────────────────────────────

pub struct RiskAppetiteUtilizationFormula;

impl Formula for RiskAppetiteUtilizationFormula {
    type Input = RiskScoreInput; // factor_a = current_risk_exposure, factor_b = total_risk_appetite_limit
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "risk_appetite_utilization",
            category: "risk_management",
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
        senti_fee_validators::require_greater_than_zero(input.factor_b, "risk_appetite_limit")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.factor_a / input.factor_b) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the percentage of the statutory board-approved risk appetite utilized.",
            "Risk Appetite Utilization % = (Current Exposure / Appetite Limit) * 100",
            "Risk appetite board governance standards"
        )
        .with_step("Appetite Utilization %", "Exposure / Limit * 100", format!("{} / {} * 100", input.factor_a, input.factor_b), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 6. Control Effectiveness Score
// ────────────────────────────────────────────────────────

pub struct ControlEffectivenessScoreFormula;

impl Formula for ControlEffectivenessScoreFormula {
    type Input = RiskScoreInput; // factor_a = design_effectiveness_pct, factor_b = operating_effectiveness_pct
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "control_effectiveness_score",
            category: "risk_management",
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
        require_percentage(input.factor_a, "design_effectiveness")?;
        require_percentage(input.factor_b, "operating_effectiveness")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.factor_a * input.factor_b * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the composite control effectiveness rating score.",
            "Control Effectiveness % = Design Effectiveness * Operating Effectiveness * 100",
            "Internal audit control metrics standard"
        )
        .with_step("Control Effectiveness %", "Design * Operating * 100", format!("{} * {} * 100", input.factor_a, input.factor_b), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 7. Risk Velocity
// ────────────────────────────────────────────────────────

pub struct RiskVelocityFormula;

impl Formula for RiskVelocityFormula {
    type Input = RiskScoreInput; // factor_a = distance_to_impact, factor_b = time_to_impact_days
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "risk_velocity",
            category: "risk_management",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["ratio", "days"],
            output_unit: "velocity_score",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.factor_b, "time_to_impact_days")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // Velocity score = Severity Distance / Days. We normalize to 100 / days if severity is 1.0
        Ok(ValueOutput { value: round_2(input.factor_a / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Measures risk materialisation velocity speed (severity units per day).",
            "Risk Velocity = Impact Score / Days to Materialise",
            "Risk modeling standards"
        )
        .with_step("Risk Velocity Score", "Impact / Days", format!("{} / {}", input.factor_a, input.factor_b), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 8. Risk Aggregation
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AggregationInput {
    pub risk_scores: Vec<f64>,
    pub correlation_factor: f64, // fraction, e.g. 0.30
}

pub struct RiskAggregationFormula;

impl Formula for RiskAggregationFormula {
    type Input = AggregationInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "risk_aggregation",
            category: "risk_management",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["scores", "rate"],
            output_unit: "score",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        if input.risk_scores.is_empty() {
            return Err(ValidationError::new("risk_scores cannot be empty"));
        }
        for &s in &input.risk_scores {
            senti_fee_validators::require_non_negative(s, "risk_score")?;
        }
        require_percentage(input.correlation_factor, "correlation_factor")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // Simple correlation-adjusted sum:
        // Aggregated = S_max + Sum(S_i * corr) for i != max
        let max_score = input.risk_scores.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        let sum_others: f64 = input.risk_scores.iter().filter(|&&x| x != max_score).sum();
        let aggregated = max_score + sum_others * input.correlation_factor;
        Ok(ValueOutput { value: round_2(aggregated) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Aggregates multiple risk scores with a correlation-based diversification adjustment.",
            "Aggregated Risk = Max_Risk + Sum(Remaining Risks) * Correlation",
            "Enterprise Risk Management risk aggregation standard"
        )
        .with_step("Aggregated Risk", "Max + Sum_Others * Corr", format!("Max of {:?} + sum * {}", input.risk_scores, input.correlation_factor), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 9. Economic Capital Estimate
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CapitalEstimateInput {
    pub average_loss: f64,
    pub loss_volatility: f64,
    pub confidence_z_score: f64, // e.g. 2.33 for 99%
}

pub struct EconomicCapitalEstimateFormula;

impl Formula for EconomicCapitalEstimateFormula {
    type Input = CapitalEstimateInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "economic_capital_estimate",
            category: "risk_management",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "ratio"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.average_loss, "average_loss")?;
        senti_fee_validators::require_non_negative(input.loss_volatility, "loss_volatility")?;
        senti_fee_validators::require_non_negative(input.confidence_z_score, "confidence_z_score")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // Economic Capital = Average Loss + Z * Loss Volatility
        let capital = input.average_loss + input.confidence_z_score * input.loss_volatility;
        Ok(ValueOutput { value: round_2(capital) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates economic capital buffer required for operational risk losses.",
            "Economic Capital = Average Loss + Z_score * Loss Volatility",
            "Basel III capital adequacy guidelines"
        )
        .with_step("Economic Capital", "Average + Z * Volatility", format!("{} + {} * {}", input.average_loss, input.confidence_z_score, input.loss_volatility), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 10. Third-Party Risk Score
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ThirdPartyRiskInput {
    pub financial_health_score: f64, // 1-100
    pub cybersecurity_score: f64, // 1-100
    pub compliance_score: f64, // 1-100
}

pub struct ThirdPartyRiskScoreFormula;

impl Formula for ThirdPartyRiskScoreFormula {
    type Input = ThirdPartyRiskInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "third_party_risk_score",
            category: "risk_management",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["score", "score", "score"],
            output_unit: "score",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_range(input.financial_health_score, 0.0, 100.0, "financial_health_score")?;
        senti_fee_validators::require_range(input.cybersecurity_score, 0.0, 100.0, "cybersecurity_score")?;
        senti_fee_validators::require_range(input.compliance_score, 0.0, 100.0, "compliance_score")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // Weighted composite score (higher score = lower risk). Let's calculate:
        // Risk Rating = 100 - (0.40 * Fin + 0.35 * Cyber + 0.25 * Comp)
        let composite_perf = 0.40 * input.financial_health_score + 0.35 * input.cybersecurity_score + 0.25 * input.compliance_score;
        let risk_score = 100.0 - composite_perf;
        Ok(ValueOutput { value: round_2(risk_score) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates vendor/third-party composite risk rating score.",
            "Vendor Risk = 100 - (0.4 * Fin_Score + 0.35 * Cyber_Score + 0.25 * Compliance_Score)",
            "Third Party Risk Management standard"
        )
        .with_step("Vendor Risk Score", "100 - Weighted Performance", format!("100 - (0.4*{} + 0.35*{} + 0.25*{})", input.financial_health_score, input.cybersecurity_score, input.compliance_score), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 11. Concentration Risk Index (HHI)
// ────────────────────────────────────────────────────────

pub struct ConcentrationRiskIndexFormula;

impl Formula for ConcentrationRiskIndexFormula {
    type Input = PoolInput; // balances = individual exposures, rates_or_terms = unused
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "concentration_risk_index",
            category: "risk_management",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amounts"],
            output_unit: "index",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        if input.balances.is_empty() {
            return Err(ValidationError::new("balances cannot be empty"));
        }
        for &b in &input.balances {
            senti_fee_validators::require_non_negative(b, "exposure")?;
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let total: f64 = input.balances.iter().sum();
        if total == 0.0 {
            return Ok(ValueOutput { value: 0.0 });
        }
        let hhi: f64 = input.balances.iter()
            .map(|&b| {
                let share = (b / total) * 100.0;
                share * share
            })
            .sum();
        Ok(ValueOutput { value: round_2(hhi) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates exposure concentration using Herfindahl-Hirschman Index (HHI).",
            "HHI = Sum(Share_i^2) where Share_i is the % share of total exposure",
            "Portfolio credit concentration risk standards"
        )
        .with_step("HHI Index", "Sum of shares squared", format!("Calculated for {} exposures", input.balances.len()), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 12. Operational Loss Frequency
// ────────────────────────────────────────────────────────

pub struct OperationalLossFrequencyFormula;

impl Formula for OperationalLossFrequencyFormula {
    type Input = RiskScoreInput; // factor_a = total_loss_events, factor_b = duration_periods
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "operational_loss_frequency",
            category: "risk_management",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["count", "count"],
            output_unit: "frequency",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.factor_b, "duration_periods")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.factor_a / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates frequency of operational loss incidents per period.",
            "Loss Frequency = Total Loss Events / Total Periods",
            "Operational risk metrics standard"
        )
        .with_step("Loss Frequency", "Events / Periods", format!("{} / {}", input.factor_a, input.factor_b), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 13. Operational Loss Severity
// ────────────────────────────────────────────────────────

pub struct OperationalLossSeverityFormula;

impl Formula for OperationalLossSeverityFormula {
    type Input = RiskScoreInput; // factor_a = total_loss_value_amount, factor_b = total_loss_events
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "operational_loss_severity",
            category: "risk_management",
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
        senti_fee_validators::require_greater_than_zero(input.factor_b, "total_loss_events")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.factor_a / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the average severity cost per operational loss event.",
            "Loss Severity = Total Loss Value / Total Loss Events",
            "Operational risk metrics standard"
        )
        .with_step("Loss Severity", "Total Value / Events", format!("{} / {}", input.factor_a, input.factor_b), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 14. Expected Operational Loss
// ────────────────────────────────────────────────────────

pub struct ExpectedOperationalLossFormula;

impl Formula for ExpectedOperationalLossFormula {
    type Input = RiskScoreInput; // factor_a = loss_frequency, factor_b = loss_severity
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "expected_operational_loss",
            category: "risk_management",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["frequency", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "loss_frequency")?;
        senti_fee_validators::require_non_negative(input.factor_b, "loss_severity")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.factor_a * input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates expected operational loss value per period.",
            "Expected Loss = Loss Frequency * Loss Severity",
            "Operational risk metrics standard"
        )
        .with_step("Expected Operational Loss", "Frequency * Severity", format!("{} * {}", input.factor_a, input.factor_b), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 15. Fraud Loss Rate
// ────────────────────────────────────────────────────────

pub struct FraudLossRateFormula;

impl Formula for FraudLossRateFormula {
    type Input = RiskScoreInput; // factor_a = total_fraud_losses_amount, factor_b = total_transaction_volume
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "fraud_loss_rate",
            category: "risk_management",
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
        senti_fee_validators::require_greater_than_zero(input.factor_b, "total_transaction_volume")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.factor_a / input.factor_b) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates fraud loss rate as a percentage of total transaction volume.",
            "Fraud Loss Rate % = (Total Fraud Losses / Total Volume) * 100",
            "Fintech fraud control metrics standard"
        )
        .with_step("Fraud Loss Rate %", "Fraud / Volume * 100", format!("{} / {} * 100", input.factor_a, input.factor_b), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 16. Cyber Financial Impact Estimate
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CyberImpactInput {
    pub records_exposed: f64,
    pub cost_per_record: f64, // e.g. $150
    pub standard_incident_remediation_costs: f64,
}

pub struct CyberFinancialImpactEstimateFormula;

impl Formula for CyberFinancialImpactEstimateFormula {
    type Input = CyberImpactInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "cyber_financial_impact_estimate",
            category: "risk_management",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["count", "amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.records_exposed, "records_exposed")?;
        senti_fee_validators::require_non_negative(input.cost_per_record, "cost_per_record")?;
        senti_fee_validators::require_non_negative(input.standard_incident_remediation_costs, "remediation_costs")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let total = input.records_exposed * input.cost_per_record + input.standard_incident_remediation_costs;
        Ok(ValueOutput { value: round_2(total) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Estimates financial impact of a data breach or cyber incident.",
            "Cyber Impact = Records Exposed * Cost per Record + Remediation Costs",
            "Ponemon Institute cyber cost standards"
        )
        .with_step("Cyber Impact Cost", "Exposure + Remediation", format!("({} * {}) + {}", input.records_exposed, input.cost_per_record, input.standard_incident_remediation_costs), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 17. Business Continuity Score
// ────────────────────────────────────────────────────────

pub struct BusinessContinuityScoreFormula;

impl Formula for BusinessContinuityScoreFormula {
    type Input = RiskScoreInput; // factor_a = rto_achievement_pct, factor_b = rpo_achievement_pct
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "business_continuity_score",
            category: "risk_management",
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
        require_percentage(input.factor_a, "rto_achievement")?;
        require_percentage(input.factor_b, "rpo_achievement")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.factor_a * input.factor_b * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates composite Business Continuity/Disaster Recovery alignment score.",
            "BCP Alignment Score % = RTO Achievement * RPO Achievement * 100",
            "Disaster recovery planning guidelines"
        )
        .with_step("BCP Score %", "RTO * RPO * 100", format!("{} * {} * 100", input.factor_a, input.factor_b), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 18. Scenario Severity Rating
// ────────────────────────────────────────────────────────

pub struct ScenarioSeverityRatingFormula;

impl Formula for ScenarioSeverityRatingFormula {
    type Input = RiskScoreInput; // factor_a = revenue_impact_pct, factor_b = capital_drawdown_pct
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "scenario_severity_rating",
            category: "risk_management",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rate", "rate"],
            output_unit: "score",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        require_percentage(input.factor_a, "revenue_impact")?;
        require_percentage(input.factor_b, "capital_drawdown")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // Composite severity rating on 1-10 scale
        let composite = (input.factor_a + input.factor_b) / 2.0;
        Ok(ValueOutput { value: round_2(composite * 10.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates stress test scenario severity rating on a scale of 1 to 10.",
            "Severity Score = (Revenue Impact % + Capital Drawdown %) / 2 * 10",
            "Scenario analysis stress testing standards"
        )
        .with_step("Scenario Severity Score", "Average percentage * 10", format!("(({} + {}) / 2) * 10", input.factor_a, input.factor_b), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 19. Diversification Benefit
// ────────────────────────────────────────────────────────

pub struct DiversificationBenefitFormula;

impl Formula for DiversificationBenefitFormula {
    type Input = AggregationInput; // risk_scores = standalone risk sums, correlation_factor = corr factor
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "diversification_benefit",
            category: "risk_management",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["scores", "rate"],
            output_unit: "score",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        if input.risk_scores.is_empty() {
            return Err(ValidationError::new("risk_scores cannot be empty"));
        }
        for &s in &input.risk_scores {
            senti_fee_validators::require_non_negative(s, "risk_score")?;
        }
        require_percentage(input.correlation_factor, "correlation_factor")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // Diversification Benefit = Sum(Risks) - Correlation-Adjusted Aggregated Risk
        let sum: f64 = input.risk_scores.iter().sum();
        let max_score = input.risk_scores.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        let sum_others: f64 = input.risk_scores.iter().filter(|&&x| x != max_score).sum();
        let aggregated = max_score + sum_others * input.correlation_factor;
        let benefit = sum - aggregated;
        Ok(ValueOutput { value: round_2(benefit) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the diversification benefit savings of correlation-adjusted risk aggregation.",
            "Diversification Benefit = Standalone Sum - Aggregated Risk",
            "Enterprise Risk Management risk aggregation standard"
        )
        .with_step("Diversification Benefit", "Sum - Aggregated", format!("Sum of {:?} - correlation adjusted aggregation", input.risk_scores), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 20. Risk Budget Utilization
// ────────────────────────────────────────────────────────

pub struct RiskBudgetUtilizationFormula;

impl Formula for RiskBudgetUtilizationFormula {
    type Input = RiskScoreInput; // factor_a = current_risk_score, factor_b = allocated_risk_budget
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "risk_budget_utilization",
            category: "risk_management",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["score", "score"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.factor_b, "allocated_risk_budget")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.factor_a / input.factor_b) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates risk budget limit utilization percentage.",
            "Risk Budget Utilization % = (Current Risk Score / Allocated Risk Budget) * 100",
            "Risk budgeting governance standards"
        )
        .with_step("Risk Budget Utilization %", "Current / Allocated * 100", format!("{} / {} * 100", input.factor_a, input.factor_b), format!("{}%", output.value))
    }
}
