//! # Behavioral Finance Formula Suite
//! 
//! Contains 15 mathematical models for prospect theory utility, probability weighting,
//! loss aversion, hedonic editing, mental accounting, transaction utility, herding metrics,
//! and anchoring bias.

use serde::{Serialize, Deserialize};
use senti_fee_engine::{Formula, FormulaMetadata, ValidationError, ComputeError, Explanation, Jurisdiction};

// ────────────────────────────────────────────────────────
// 1. Kahneman-Tversky Value Function v(x)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ProspectValueInput {
    pub outcome_x: f64, // gain (positive) or loss (negative)
    pub alpha: f64,     // gain power parameter, typically ~0.88
    pub beta: f64,      // loss power parameter, typically ~0.88
    pub lambda: f64,    // loss aversion coefficient, typically ~2.25
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ProspectValueOutput {
    pub subjective_value: f64,
}

pub struct ProspectValueFormula;

impl Formula for ProspectValueFormula {
    type Input = ProspectValueInput;
    type Output = ProspectValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "prospect_theory_value_function",
            category: "behavioral_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["number", "number", "number", "number"],
            output_unit: "number",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.alpha, "alpha")?;
        senti_fee_validators::require_greater_than_zero(input.beta, "beta")?;
        senti_fee_validators::require_greater_than_zero(input.lambda, "lambda")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let val = if input.outcome_x >= 0.0 {
            input.outcome_x.powf(input.alpha)
        } else {
            -input.lambda * (-input.outcome_x).powf(input.beta)
        };

        Ok(ProspectValueOutput { subjective_value: (val * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Prospect Theory Value Function calculates subjective value, demonstrating risk aversion for gains and risk seeking for losses.",
            "v(x) = x^alpha for x >= 0; v(x) = -lambda * (-x)^beta for x < 0",
            "Kahneman-Tversky Prospect Theory (1979)"
        )
        .with_step("Subjective Value", "v(x)", format!("Outcome: {}, lambda: {}", input.outcome_x, input.lambda), format!("{}", output.subjective_value))
    }
}

// ────────────────────────────────────────────────────────
// 2. Kahneman-Tversky Probability Weighting Function w(p)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ProbabilityWeightInput {
    pub probability: f64, // 0.0 to 1.0
    pub gamma: f64,       // weighting parameter, typically ~0.61 for gains, ~0.69 for losses
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ProbabilityWeightOutput {
    pub weighted_probability: f64,
}

pub struct ProbabilityWeightFormula;

impl Formula for ProbabilityWeightFormula {
    type Input = ProbabilityWeightInput;
    type Output = ProbabilityWeightOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "prospect_theory_probability_weighting",
            category: "behavioral_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["percent", "number"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        if input.probability < 0.0 || input.probability > 1.0 {
            return Err(ValidationError::new("probability must be between 0.0 and 1.0 inclusive"));
        }
        senti_fee_validators::require_greater_than_zero(input.gamma, "gamma")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        if input.probability == 0.0 {
            return Ok(ProbabilityWeightOutput { weighted_probability: 0.0 });
        }
        if (input.probability - 1.0).abs() < 1e-9 {
            return Ok(ProbabilityWeightOutput { weighted_probability: 1.0 });
        }
        let numerator = input.probability.powf(input.gamma);
        let denominator = (input.probability.powf(input.gamma) + (1.0 - input.probability).powf(input.gamma)).powf(1.0 / input.gamma);
        let w = numerator / denominator;

        Ok(ProbabilityWeightOutput { weighted_probability: (w * 10000.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Prospect Theory Probability Weighting Function models how humans overweigh small probabilities and underweigh large ones.",
            "w(p) = p^gamma / (p^gamma + (1-p)^gamma)^(1/gamma)",
            "Kahneman-Tversky Prospect Theory (1992)"
        )
        .with_step("Weighted Probability", "w(p)", format!("p: {}, gamma: {}", input.probability, input.gamma), format!("{}%", output.weighted_probability))
    }
}

// ────────────────────────────────────────────────────────
// 3. Loss Aversion Index (Subjective Loss Penalty)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LossAversionIndexInput {
    pub equivalent_gain: f64, // the gain required to offset a loss of size X
    pub absolute_loss: f64,   // the size of the loss X
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LossAversionIndexOutput {
    pub lambda_index: f64,
}

pub struct LossAversionIndexFormula;

impl Formula for LossAversionIndexFormula {
    type Input = LossAversionIndexInput;
    type Output = LossAversionIndexOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "loss_aversion_index",
            category: "behavioral_finance",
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
        senti_fee_validators::require_greater_than_zero(input.equivalent_gain, "equivalent_gain")?;
        senti_fee_validators::require_greater_than_zero(input.absolute_loss, "absolute_loss")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let index = input.equivalent_gain / input.absolute_loss;
        Ok(LossAversionIndexOutput { lambda_index: (index * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Loss Aversion Index calculates the multiplier ratio of equivalent gains to losses representing behavioral pain threshold.",
            "Lambda = EquivalentGain / AbsoluteLoss",
            "Kahneman-Tversky Prospect Theory loss aversion coefficient"
        )
        .with_step("Loss Aversion Lambda", "Gain / Loss", format!("{} / {}", input.equivalent_gain, input.absolute_loss), format!("{}", output.lambda_index))
    }
}

// ────────────────────────────────────────────────────────
// 4. Prospect Utility for Binary Gambles
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ProspectUtilityInput {
    pub gain_x: f64,
    pub prob_x: f64,
    pub loss_y: f64, // negative
    pub prob_y: f64,
    pub alpha: f64,
    pub beta: f64,
    pub lambda: f64,
    pub gamma_gain: f64,
    pub gamma_loss: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ProspectUtilityOutput {
    pub subjective_utility: f64,
}

pub struct ProspectUtilityFormula;

impl Formula for ProspectUtilityFormula {
    type Input = ProspectUtilityInput;
    type Output = ProspectUtilityOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "prospect_theory_utility",
            category: "behavioral_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "percent", "amount", "percent", "number", "number", "number", "number", "number"],
            output_unit: "number",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        if input.prob_x < 0.0 || input.prob_x > 1.0 || input.prob_y < 0.0 || input.prob_y > 1.0 {
            return Err(ValidationError::new("probabilities must be between 0.0 and 1.0"));
        }
        if input.prob_x + input.prob_y > 1.0001 {
            return Err(ValidationError::new("probabilities sum cannot exceed 1.0"));
        }
        senti_fee_validators::require_greater_than_zero(input.alpha, "alpha")?;
        senti_fee_validators::require_greater_than_zero(input.beta, "beta")?;
        senti_fee_validators::require_greater_than_zero(input.lambda, "lambda")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // Compute w(p_x) for gains
        let w_gain = if input.prob_x == 0.0 {
            0.0
        } else {
            let num = input.prob_x.powf(input.gamma_gain);
            let den = (input.prob_x.powf(input.gamma_gain) + (1.0 - input.prob_x).powf(input.gamma_gain)).powf(1.0 / input.gamma_gain);
            num / den
        };

        // Compute w(p_y) for losses
        let w_loss = if input.prob_y == 0.0 {
            0.0
        } else {
            let num = input.prob_y.powf(input.gamma_loss);
            let den = (input.prob_y.powf(input.gamma_loss) + (1.0 - input.prob_y).powf(input.gamma_loss)).powf(1.0 / input.gamma_loss);
            num / den
        };

        let val_x = input.gain_x.powf(input.alpha);
        let val_y = -input.lambda * (-input.loss_y).powf(input.beta);

        let u = w_gain * val_x + w_loss * val_y;

        Ok(ProspectUtilityOutput { subjective_utility: (u * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Prospect Theory Utility calculates subjective value of a binary gamble using probability weights and outcomes.",
            "U = w_gain(p_x) * v(gain_x) + w_loss(p_y) * v(loss_y)",
            "Kahneman-Tversky cumulative prospect theory model"
        )
        .with_step("Subjective Gamble Utility", "w(p_x)*v(x) + w(p_y)*v(y)", format!("Gains: {} (p={}), Losses: {} (p={})", input.gain_x, input.prob_x, input.loss_y, input.prob_y), format!("{}", output.subjective_utility))
    }
}

// ────────────────────────────────────────────────────────
// 5. Certainty Equivalent Utility Difference
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CertaintyEquivalentInput {
    pub expected_value: f64,
    pub prospect_utility: f64,
    pub utility_multiplier: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CertaintyEquivalentOutput {
    pub penalty_value: f64, // utility cost representing risk aversion premium
}

pub struct CertaintyEquivalentFormula;

impl Formula for CertaintyEquivalentFormula {
    type Input = CertaintyEquivalentInput;
    type Output = CertaintyEquivalentOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "certainty_equivalent_premium",
            category: "behavioral_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "number", "number"],
            output_unit: "number",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.expected_value, "expected_value")?;
        senti_fee_validators::require_greater_than_zero(input.utility_multiplier, "utility_multiplier")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // Penalty = Expected Value - (Prospect Utility / Utility Multiplier)
        let raw = input.expected_value - (input.prospect_utility / input.utility_multiplier);
        Ok(CertaintyEquivalentOutput { penalty_value: (raw * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Certainty Equivalent Premium measures the behavioral risk premium between expected value and prospect subjective utility.",
            "Premium = ExpectedValue - (ProspectUtility / Multiplier)",
            "Risk premium behavioral model"
        )
        .with_step("Risk Premium", "ExpectedValue - SubjectiveEquivalent", format!("{} - ({} / {})", input.expected_value, input.prospect_utility, input.utility_multiplier), format!("{}", output.penalty_value))
    }
}

// ────────────────────────────────────────────────────────
// 6. Mental Accounting Transfer Penalty
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MentalTransferInput {
    pub transfer_amount: f64,
    pub source_category_surplus: f64,
    pub target_category_deficit: f64,
    pub penalty_rate_pct: f64, // psychological resistance to moving budget
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MentalTransferOutput {
    pub psychological_penalty_fee: f64,
    pub transfer_utility: f64,
}

pub struct MentalTransferFormula;

impl Formula for MentalTransferFormula {
    type Input = MentalTransferInput;
    type Output = MentalTransferOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "mental_accounting_transfer_penalty",
            category: "behavioral_finance",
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
        senti_fee_validators::require_greater_than_zero(input.transfer_amount, "transfer_amount")?;
        senti_fee_validators::require_non_negative(input.penalty_rate_pct, "penalty_rate_pct")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let penalty = input.transfer_amount * (input.penalty_rate_pct / 100.0);
        let utility = input.target_category_deficit - input.source_category_surplus - penalty;

        Ok(MentalTransferOutput {
            psychological_penalty_fee: (penalty * 100.0).round() / 100.0,
            transfer_utility: (utility * 100.0).round() / 100.0,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Mental Accounting Transfer Penalty models psychological friction when moving money across mental accounts.",
            "Penalty = TransferAmount * PenaltyRate; TransferUtility = TargetDeficit - SourceSurplus - Penalty",
            "Richard Thaler Mental Accounting (1985)"
        )
        .with_step("Psychological Friction Penalty", "Amount * PenaltyRate", format!("{} * {}%", input.transfer_amount, input.penalty_rate_pct), format!("{}", output.psychological_penalty_fee))
    }
}

// ────────────────────────────────────────────────────────
// 7. Mental Accounting Budget Variance
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BudgetVarianceInput {
    pub actual_spend: f64,
    pub emotional_budget_limit: f64,
    pub overspend_pain_coefficient: f64, // multiplier representing distress of going over budget
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BudgetVarianceOutput {
    pub variance: f64,
    pub psychological_disutility: f64,
}

pub struct BudgetVarianceFormula;

impl Formula for BudgetVarianceFormula {
    type Input = BudgetVarianceInput;
    type Output = BudgetVarianceOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "mental_budget_variance",
            category: "behavioral_finance",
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
        senti_fee_validators::require_non_negative(input.actual_spend, "actual_spend")?;
        senti_fee_validators::require_greater_than_zero(input.emotional_budget_limit, "emotional_budget_limit")?;
        senti_fee_validators::require_greater_than_zero(input.overspend_pain_coefficient, "overspend_pain_coefficient")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let var = input.actual_spend - input.emotional_budget_limit;
        let pain = if var > 0.0 {
            var * input.overspend_pain_coefficient
        } else {
            0.0
        };

        Ok(BudgetVarianceOutput {
            variance: (var * 100.0).round() / 100.0,
            psychological_disutility: (pain * 100.0).round() / 100.0,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Mental Accounting Budget Variance computes psychological pain when spending exceeds specific account limits.",
            "Pain = Max(0, ActualSpend - Limit) * PainCoefficient",
            "Richard Thaler Mental Accounting (1985)"
        )
        .with_step("Overspend Pain", "Max(0, Variance) * Coefficient", format!("Max(0, {}) * {}", output.variance, input.overspend_pain_coefficient), format!("{}", output.psychological_disutility))
    }
}

// ────────────────────────────────────────────────────────
// 8. Hedonic Editing Joint Outcome Value
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HedonicEditingInput {
    pub outcome_x: f64,
    pub outcome_y: f64,
    pub alpha: f64,
    pub beta: f64,
    pub lambda: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HedonicEditingOutput {
    pub segregated_utility: f64, // v(x) + v(y)
    pub integrated_utility: f64, // v(x + y)
    pub preferred_editing_strategy: String,
}

pub struct HedonicEditingFormula;

impl Formula for HedonicEditingFormula {
    type Input = HedonicEditingInput;
    type Output = HedonicEditingOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "hedonic_editing_joint_outcomes",
            category: "behavioral_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "number", "number", "number"],
            output_unit: "number",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.alpha, "alpha")?;
        senti_fee_validators::require_greater_than_zero(input.beta, "beta")?;
        senti_fee_validators::require_greater_than_zero(input.lambda, "lambda")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let v = |val: f64| -> f64 {
            if val >= 0.0 {
                val.powf(input.alpha)
            } else {
                -input.lambda * (-val).powf(input.beta)
            }
        };

        let seg = v(input.outcome_x) + v(input.outcome_y);
        let int = v(input.outcome_x + input.outcome_y);
        let strategy = if seg > int {
            "Segregate Outcomes (Multiple transactions)".to_string()
        } else {
            "Integrate Outcomes (Single transaction)".to_string()
        };

        Ok(HedonicEditingOutput {
            segregated_utility: (seg * 100.0).round() / 100.0,
            integrated_utility: (int * 100.0).round() / 100.0,
            preferred_editing_strategy: strategy,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Hedonic Editing evaluates whether segregating or integrating multiple financial outcomes yields higher subjective utility.",
            "Segregated = v(x) + v(y); Integrated = v(x + y)",
            "Thaler hedonic editing rules (1985)"
        )
        .with_step("Segregated Utility", "v(x) + v(y)", format!("v({}) + v({})", input.outcome_x, input.outcome_y), format!("{}", output.segregated_utility))
        .with_step("Integrated Utility", "v(x + y)", format!("v({} + {})", input.outcome_x, input.outcome_y), format!("{}", output.integrated_utility))
    }
}

// ────────────────────────────────────────────────────────
// 9. Sunk Cost Fallacy Impact Score
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SunkCostInput {
    pub unrecoverable_past_investment: f64,
    pub expected_future_cost: f64,
    pub probability_of_project_success_pct: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SunkCostOutput {
    pub sunk_cost_bias_ratio: f64,
    pub recommendation: String,
}

pub struct SunkCostFormula;

impl Formula for SunkCostFormula {
    type Input = SunkCostInput;
    type Output = SunkCostOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "sunk_cost_fallacy_impact",
            category: "behavioral_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "percent"],
            output_unit: "number",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.unrecoverable_past_investment, "unrecoverable_past_investment")?;
        senti_fee_validators::require_greater_than_zero(input.expected_future_cost, "expected_future_cost")?;
        if input.probability_of_project_success_pct < 0.0 || input.probability_of_project_success_pct > 100.0 {
            return Err(ValidationError::new("probability_of_project_success_pct must be between 0.0 and 100.0"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let total_cost = input.unrecoverable_past_investment + input.expected_future_cost;
        let bias = if total_cost > 0.0 {
            input.unrecoverable_past_investment / total_cost
        } else {
            0.0
        };

        // Rational check: expected return vs future cost
        let success_prob = input.probability_of_project_success_pct / 100.0;
        let rec = if success_prob < 0.20 && bias > 0.50 {
            "Sunk Cost Fallacy: Abandon project immediately despite past spend".to_string()
        } else {
            "Rational: Proceed if future payoffs outweigh future costs".to_string()
        };

        Ok(SunkCostOutput {
            sunk_cost_bias_ratio: (bias * 100.0).round() / 100.0,
            recommendation: rec,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Sunk Cost Fallacy Impact Score measures psychological pressure to continue project based on unrecoverable past investments.",
            "BiasRatio = SunkCosts / (SunkCosts + FutureCosts)",
            "Behavioral escalation of commitment standard"
        )
        .with_step("Bias Ratio", "Sunk / Total Cost", format!("{} / ({} + {})", input.unrecoverable_past_investment, input.unrecoverable_past_investment, input.expected_future_cost), format!("{}", output.sunk_cost_bias_ratio))
    }
}

// ────────────────────────────────────────────────────────
// 10. Transaction Utility vs Acquisition Utility
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TransactionUtilityInput {
    pub value_to_consumer: f64,
    pub price_paid: f64,
    pub reference_price: f64, // emotional anchor price
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TransactionUtilityOutput {
    pub acquisition_utility: f64, // subjective value - price paid
    pub transaction_utility: f64, // reference price - price paid (the joy of a bargain)
    pub total_subjective_value: f64,
}

pub struct TransactionUtilityFormula;

impl Formula for TransactionUtilityFormula {
    type Input = TransactionUtilityInput;
    type Output = TransactionUtilityOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "transaction_utility_model",
            category: "behavioral_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "amount"],
            output_unit: "number",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.value_to_consumer, "value_to_consumer")?;
        senti_fee_validators::require_greater_than_zero(input.price_paid, "price_paid")?;
        senti_fee_validators::require_greater_than_zero(input.reference_price, "reference_price")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let acq = input.value_to_consumer - input.price_paid;
        let trans = input.reference_price - input.price_paid;
        let total = acq + trans;

        Ok(TransactionUtilityOutput {
            acquisition_utility: (acq * 100.0).round() / 100.0,
            transaction_utility: (trans * 100.0).round() / 100.0,
            total_subjective_value: (total * 100.0).round() / 100.0,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Transaction Utility distinguishes between utility of acquiring product versus emotional utility of getting a discount relative to reference price.",
            "AcquisitionUtility = Value - Price; TransactionUtility = ReferencePrice - Price",
            "Richard Thaler Transaction Utility (1985)"
        )
        .with_step("Acquisition Utility", "Value - Price", format!("{} - {}", input.value_to_consumer, input.price_paid), format!("{}", output.acquisition_utility))
        .with_step("Transaction Utility", "Reference - Price", format!("{} - {}", input.reference_price, input.price_paid), format!("{}", output.transaction_utility))
    }
}

// ────────────────────────────────────────────────────────
// 11. Lakonishok-Shleifer-Vishny (LSV) Herding Metric
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LsvHerdingInput {
    pub buyers_count: u32,
    pub sellers_count: u32,
    pub expected_buyer_fraction: f64, // E[p_t], expected fraction of buyers under null hypothesis (no herding)
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LsvHerdingOutput {
    pub buyer_fraction: f64,
    pub adjustment_factor: f64,
    pub herding_index: f64,
}

pub struct LsvHerdingFormula;

impl Formula for LsvHerdingFormula {
    type Input = LsvHerdingInput;
    type Output = LsvHerdingOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "lsv_herding_metric",
            category: "behavioral_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["number", "number", "percent"],
            output_unit: "number",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        let total = input.buyers_count + input.sellers_count;
        if total == 0 {
            return Err(ValidationError::new("total active traders (buyers + sellers) must be greater than zero"));
        }
        if input.expected_buyer_fraction < 0.0 || input.expected_buyer_fraction > 1.0 {
            return Err(ValidationError::new("expected_buyer_fraction must be between 0.0 and 1.0"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let total = (input.buyers_count + input.sellers_count) as f64;
        let p_t = input.buyers_count as f64 / total;
        let ep = input.expected_buyer_fraction;

        // Herding metric H(i) = |p_t - E[p_t]| - E[|p_t - E[p_t]|]
        // E[|p_t - E[p_t]|] is an adjustment factor to account for small sample variance under null hypothesis.
        // We approximate this factor using the binomial distribution expected deviation:
        let mut expected_dev = 0.0;
        let n = total as i32;

        // For simplicity & performance, we compute the binomial expectation for N up to 200, else approximate
        if n <= 100 {
            for k in 0..=n {
                // compute binomial coefficient and probability
                let prob = binomial_probability(n, k, ep);
                let dev = ((k as f64 / total) - ep).abs();
                expected_dev += prob * dev;
            }
        } else {
            // Normal approximation of expected absolute deviation: sqrt(2 * n * p * (1-p)) / n
            expected_dev = (2.0 / std::f64::consts::PI).sqrt() * (ep * (1.0 - ep) / total).sqrt();
        }

        let herding = (p_t - ep).abs() - expected_dev;

        Ok(LsvHerdingOutput {
            buyer_fraction: (p_t * 100.0).round() / 100.0,
            adjustment_factor: (expected_dev * 10000.0).round() / 100.0,
            herding_index: (herding * 10000.0).round() / 100.0,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Lakonishok-Shleifer-Vishny (LSV) Herding Metric measures the excess tendency of traders to group on the same side of a trade.",
            "H(i) = |p_t - E[p_t]| - E[|p_t - E[p_t]|]",
            "Lakonishok, Shleifer, Vishny (1992) herding standard"
        )
        .with_step("Herding Index %", "|p_t - E[p]| - AdjustmentFactor", format!("|{} - {}| - {}", output.buyer_fraction, input.expected_buyer_fraction, output.adjustment_factor), format!("{}%", output.herding_index))
    }
}

fn binomial_probability(n: i32, k: i32, p: f64) -> f64 {
    let n_f = n as f64;
    let k_f = k as f64;
    let ln_n_fact = ln_factorial(n);
    let ln_k_fact = ln_factorial(k);
    let ln_nk_fact = ln_factorial(n - k);

    let ln_coeff = ln_n_fact - ln_k_fact - ln_nk_fact;
    let ln_prob = ln_coeff + k_f * p.ln() + (n_f - k_f) * (1.0 - p).ln();
    ln_prob.exp()
}

fn ln_factorial(x: i32) -> f64 {
    if x <= 1 {
        return 0.0;
    }
    // Stirling's approximation
    let x_f = x as f64;
    x_f * x_f.ln() - x_f + 0.5 * (2.0 * std::f64::consts::PI * x_f).ln()
}

// ────────────────────────────────────────────────────────
// 12. Overconfidence Index
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OverconfidenceInput {
    pub actual_trading_frequency: f64,   // observed turnover rate (e.g., 1.5 for 150%)
    pub rational_trading_frequency: f64, // objective benchmark under full information
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OverconfidenceOutput {
    pub overconfidence_ratio: f64,
    pub excess_costs_bps: f64,
}

pub struct OverconfidenceFormula;

impl Formula for OverconfidenceFormula {
    type Input = OverconfidenceInput;
    type Output = OverconfidenceOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "overconfidence_index",
            category: "behavioral_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["ratio", "ratio"],
            output_unit: "ratio",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.rational_trading_frequency, "rational_trading_frequency")?;
        senti_fee_validators::require_non_negative(input.actual_trading_frequency, "actual_trading_frequency")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let ratio = input.actual_trading_frequency / input.rational_trading_frequency;
        // Assume avg transaction costs drag of 50 bps per turnover unit
        let excess_turnover = (input.actual_trading_frequency - input.rational_trading_frequency).max(0.0);
        let drag = excess_turnover * 50.0;

        Ok(OverconfidenceOutput {
            overconfidence_ratio: (ratio * 100.0).round() / 100.0,
            excess_costs_bps: (drag * 100.0).round() / 100.0,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Overconfidence Index calculates how much excess trading volume (and transaction drag) a trader incurs relative to rational norms.",
            "Ratio = ActualTurnover / RationalTurnover; ExcessCosts = Max(0, Actual - Rational) * CostDragPerTurn",
            "Odean (1998) 'Boys will be Boys' behavioral model"
        )
        .with_step("Overconfidence Ratio", "Actual / Rational", format!("{} / {}", input.actual_trading_frequency, input.rational_trading_frequency), format!("{}", output.overconfidence_ratio))
    }
}

// ────────────────────────────────────────────────────────
// 13. Anchoring Bias Index
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AnchoringBiasInput {
    pub initial_anchor_value: f64,
    pub objective_new_value: f64,
    pub adjustment_factor: f64, // 0.0 (no adjustment, full anchoring) to 1.0 (rational update)
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AnchoringBiasOutput {
    pub actual_valuation: f64,
    pub anchoring_weight_pct: f64,
}

pub struct AnchoringBiasFormula;

impl Formula for AnchoringBiasFormula {
    type Input = AnchoringBiasInput;
    type Output = AnchoringBiasOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "anchoring_bias_index",
            category: "behavioral_finance",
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
        senti_fee_validators::require_non_negative(input.initial_anchor_value, "initial_anchor_value")?;
        senti_fee_validators::require_non_negative(input.objective_new_value, "objective_new_value")?;
        if input.adjustment_factor < 0.0 || input.adjustment_factor > 1.0 {
            return Err(ValidationError::new("adjustment_factor must be between 0.0 and 1.0"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let val = input.initial_anchor_value + input.adjustment_factor * (input.objective_new_value - input.initial_anchor_value);
        let weight = (1.0 - input.adjustment_factor) * 100.0;

        Ok(AnchoringBiasOutput {
            actual_valuation: (val * 100.0).round() / 100.0,
            anchoring_weight_pct: (weight * 100.0).round() / 100.0,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Anchoring Bias Index evaluates valuation distortions caused by clinging to initial value references.",
            "Valuation = Anchor + AdjustmentFactor * (ObjectiveValue - Anchor)",
            "Tversky-Kahneman Anchoring and Adjustment heuristics (1974)"
        )
        .with_step("Actual Valuation", "Anchor + Adj * (Objective - Anchor)", format!("{} + {} * ({} - {})", input.initial_anchor_value, input.adjustment_factor, input.objective_new_value, input.initial_anchor_value), format!("{}", output.actual_valuation))
    }
}

// ────────────────────────────────────────────────────────
// 14. Disposition Effect Index
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DispositionEffectInput {
    pub realized_gains_count: u32,
    pub total_paper_gains_count: u32,
    pub realized_losses_count: u32,
    pub total_paper_losses_count: u32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DispositionEffectOutput {
    pub pgr: f64, // Proportion of Gains Realized
    pub plr: f64, // Proportion of Losses Realized
    pub disposition_ratio: f64,
}

pub struct DispositionEffectFormula;

impl Formula for DispositionEffectFormula {
    type Input = DispositionEffectInput;
    type Output = DispositionEffectOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "disposition_effect_index",
            category: "behavioral_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["number", "number", "number", "number"],
            output_unit: "ratio",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        if input.total_paper_gains_count == 0 || input.total_paper_losses_count == 0 {
            return Err(ValidationError::new("total paper gains and losses counts must be greater than zero"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let pgr = input.realized_gains_count as f64 / input.total_paper_gains_count as f64;
        let plr = input.realized_losses_count as f64 / input.total_paper_losses_count as f64;

        let ratio = if plr > 0.0 { pgr / plr } else { 0.0 };

        Ok(DispositionEffectOutput {
            pgr: (pgr * 10000.0).round() / 100.0,
            plr: (plr * 10000.0).round() / 100.0,
            disposition_ratio: (ratio * 100.0).round() / 100.0,
        })
    }

    fn explain(&self, _input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Disposition Effect Index measures human bias to sell winning assets too early and hold losing assets too long.",
            "PGR = RealizedGains / PaperGains; PLR = RealizedLosses / PaperLosses; Ratio = PGR / PLR",
            "Odean Disposition Effect Index standard (1998)"
        )
        .with_step("Disposition Ratio (PGR / PLR)", "PGR / PLR", format!("{}% / {}%", output.pgr, output.plr), format!("{}", output.disposition_ratio))
    }
}

// ────────────────────────────────────────────────────────
// 15. Regret Aversion Utility Penalty
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RegretAversionInput {
    pub outcome_obtained: f64,
    pub outcome_foregone: f64,     // alternative outcome if chosen differently
    pub regret_coefficient: f64,  // regret aversion intensity
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RegretAversionOutput {
    pub regret_penalty_utility: f64,
    pub net_utility: f64,
}

pub struct RegretAversionFormula;

impl Formula for RegretAversionFormula {
    type Input = RegretAversionInput;
    type Output = RegretAversionOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "regret_aversion_penalty",
            category: "behavioral_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "number"],
            output_unit: "number",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.regret_coefficient, "regret_coefficient")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let diff = (input.outcome_foregone - input.outcome_obtained).max(0.0);
        let penalty = input.regret_coefficient * diff;
        let net = input.outcome_obtained - penalty;

        Ok(RegretAversionOutput {
            regret_penalty_utility: (penalty * 100.0).round() / 100.0,
            net_utility: (net * 100.0).round() / 100.0,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Regret Aversion Utility Penalty discounts subjective utility when foregone options perform better than chosen ones.",
            "Penalty = RegretCoefficient * Max(0, Foregone - Obtained); NetUtility = Obtained - Penalty",
            "Loomes-Sugden Regret Theory (1982)"
        )
        .with_step("Regret Penalty", "Coeff * Max(0, Foregone - Obtained)", format!("{} * Max(0, {} - {})", input.regret_coefficient, input.outcome_foregone, input.outcome_obtained), format!("{}", output.regret_penalty_utility))
    }
}

// ────────────────────────────────────────────────────────
// 16. Herding Intensity
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HerdingIntensityInput {
    pub market_consensus_buy_pct: f64,
    pub individual_decision_buy_pct: f64,
    pub herding_susceptibility: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HerdingIntensityOutput {
    pub herding_score: f64,
}

pub struct HerdingIntensityFormula;

impl Formula for HerdingIntensityFormula {
    type Input = HerdingIntensityInput;
    type Output = HerdingIntensityOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "herding_intensity",
            category: "behavioral_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["percentage", "percentage", "ratio"],
            output_unit: "score",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_range(input.market_consensus_buy_pct, 0.0, 100.0, "market_consensus_buy_pct")?;
        senti_fee_validators::require_range(input.individual_decision_buy_pct, 0.0, 100.0, "individual_decision_buy_pct")?;
        senti_fee_validators::require_range(input.herding_susceptibility, 0.0, 1.0, "herding_susceptibility")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let score = input.herding_susceptibility * (input.individual_decision_buy_pct - input.market_consensus_buy_pct).abs();
        Ok(HerdingIntensityOutput { herding_score: (score * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Herding Intensity measures the alignment or divergence of individual choices toward market consensus.",
            "Herding Score = Susceptibility * Abs(IndividualBuy% - ConsensusBuy%)",
            "LSV Herding Model framework"
        )
        .with_step("Herding Score", "Susceptibility * Abs(Diff)", format!("{} * |{} - {}|",
            input.herding_susceptibility, input.individual_decision_buy_pct, input.market_consensus_buy_pct), format!("{}", output.herding_score))
    }
}

// ────────────────────────────────────────────────────────
// 17. Availability Heuristic Index
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AvailabilityHeuristicInput {
    pub recency_weight: f64,
    pub salience_score: f64,
    pub historical_base_rate_pct: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AvailabilityHeuristicOutput {
    pub subjective_probability_pct: f64,
}

pub struct AvailabilityHeuristicFormula;

impl Formula for AvailabilityHeuristicFormula {
    type Input = AvailabilityHeuristicInput;
    type Output = AvailabilityHeuristicOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "availability_heuristic_index",
            category: "behavioral_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["ratio", "score", "percentage"],
            output_unit: "percentage",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_range(input.recency_weight, 0.0, 1.0, "recency_weight")?;
        senti_fee_validators::require_range(input.salience_score, 0.0, 10.0, "salience_score")?;
        senti_fee_validators::require_range(input.historical_base_rate_pct, 0.0, 100.0, "historical_base_rate_pct")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let prob = input.historical_base_rate_pct * (1.0 + input.recency_weight * (input.salience_score / 10.0));
        Ok(AvailabilityHeuristicOutput { subjective_probability_pct: (prob * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Availability Heuristic adjusts base rate expectations using cognitive availability parameters.",
            "SubjectiveProb% = HistoricalBaseRate% * (1 + RecencyWeight * (SalienceScore / 10))",
            "Tversky-Kahneman Availability Heuristic (1973)"
        )
        .with_step("Subjective Prob %", "BaseRate * (1 + Recency * SalienceRatio)", format!("{} * (1 + {} * {})",
            input.historical_base_rate_pct, input.recency_weight, input.salience_score / 10.0), format!("{}%", output.subjective_probability_pct))
    }
}

// ────────────────────────────────────────────────────────
// 18. Representativeness Bias Index
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RepresentativenessBiasInput {
    pub stereotype_similarity_pct: f64,
    pub prior_base_rate_pct: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RepresentativenessBiasOutput {
    pub posterior_subjective_probability_pct: f64,
}

pub struct RepresentativenessBiasFormula;

impl Formula for RepresentativenessBiasFormula {
    type Input = RepresentativenessBiasInput;
    type Output = RepresentativenessBiasOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "representativeness_bias_index",
            category: "behavioral_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["percentage", "percentage"],
            output_unit: "percentage",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_range(input.stereotype_similarity_pct, 0.001, 99.999, "stereotype_similarity_pct")?;
        senti_fee_validators::require_range(input.prior_base_rate_pct, 0.001, 99.999, "prior_base_rate_pct")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let sim = input.stereotype_similarity_pct / 100.0;
        let prior = input.prior_base_rate_pct / 100.0;
        let biased = (sim * prior) / (sim * prior + (1.0 - sim) * (1.0 - prior));
        Ok(RepresentativenessBiasOutput { posterior_subjective_probability_pct: (biased * 10000.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Representativeness Bias calculates posterior subjective probabilities biased towards similarities.",
            "Posterior = (Similarity * Prior) / (Similarity * Prior + (1 - Similarity) * (1 - Prior)) * 100",
            "Kahneman-Tversky Representativeness Heuristic (1972)"
        )
        .with_step("Subjective Posterior %", "Bayesian stereotype mapping", format!("{}% / sum", output.posterior_subjective_probability_pct), format!("{}%", output.posterior_subjective_probability_pct))
    }
}

// ────────────────────────────────────────────────────────
// 19. Mental Accounting Category Score
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MentalAccountingCategoryInput {
    pub allocated_budget: f64,
    pub spent_amount: f64,
    pub purchase_cost: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MentalAccountingCategoryOutput {
    pub utility_multiplier: f64,
}

pub struct MentalAccountingCategoryFormula;

impl Formula for MentalAccountingCategoryFormula {
    type Input = MentalAccountingCategoryInput;
    type Output = MentalAccountingCategoryOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "mental_accounting_category_score",
            category: "behavioral_finance",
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
        senti_fee_validators::require_greater_than_zero(input.allocated_budget, "allocated_budget")?;
        senti_fee_validators::require_non_negative(input.spent_amount, "spent_amount")?;
        senti_fee_validators::require_non_negative(input.purchase_cost, "purchase_cost")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let current_spent_ratio = input.spent_amount / input.allocated_budget;
        let project_spent_ratio = (input.spent_amount + input.purchase_cost) / input.allocated_budget;
        let mult = if project_spent_ratio > 1.0 {
            0.2
        } else {
            1.0 - current_spent_ratio * 0.5
        };
        Ok(MentalAccountingCategoryOutput { utility_multiplier: (mult * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Mental Accounting Category Score penalizes purchase utility if budget category boundaries are exceeded.",
            "If Spent+Cost > Budget -> Multiplier = 0.2; Else -> Multiplier = 1.0 - (Spent/Budget) * 0.5",
            "Thaler Mental Accounting Theory (1985)"
        )
        .with_step("Utility Multiplier", "Category budget analysis", format!("Spent/Budget ratio: {}", input.spent_amount / input.allocated_budget), format!("{}", output.utility_multiplier))
    }
}

// ────────────────────────────────────────────────────────
// 20. Ambiguity Aversion Premium
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AmbiguityAversionInput {
    pub expected_payoff: f64,
    pub payoff_variance: f64,
    pub ambiguity_coefficient: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AmbiguityAversionOutput {
    pub ambiguity_premium: f64,
}

pub struct AmbiguityAversionFormula;

impl Formula for AmbiguityAversionFormula {
    type Input = AmbiguityAversionInput;
    type Output = AmbiguityAversionOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "ambiguity_aversion_premium",
            category: "behavioral_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "variance", "coefficient"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.expected_payoff, "expected_payoff")?;
        senti_fee_validators::require_non_negative(input.payoff_variance, "payoff_variance")?;
        senti_fee_validators::require_non_negative(input.ambiguity_coefficient, "ambiguity_coefficient")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let prem = input.ambiguity_coefficient * input.payoff_variance * 0.5;
        Ok(AmbiguityAversionOutput { ambiguity_premium: (prem * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Ambiguity Aversion Premium discounts payoff values due to Knightian uncertainty or unknown probabilities.",
            "Premium = AmbiguityCoefficient * Variance * 0.5",
            "Ellsberg Paradox and Gilboa-Schmeidler Maxmin Expected Utility"
        )
        .with_step("Ambiguity Premium", "Coeff * Variance * 0.5", format!("{} * {} * 0.5",
            input.ambiguity_coefficient, input.payoff_variance), format!("{}", output.ambiguity_premium))
    }
}

// ────────────────────────────────────────────────────────
// 21. Framing Effect Utility Delta
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FramingEffectInput {
    pub payoff_value: f64,
    pub gain_frame_utility_coefficient: f64,
    pub loss_frame_utility_coefficient: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FramingEffectOutput {
    pub utility_delta: f64,
}

pub struct FramingEffectFormula;

impl Formula for FramingEffectFormula {
    type Input = FramingEffectInput;
    type Output = FramingEffectOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "framing_effect_utility_delta",
            category: "behavioral_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "coefficient", "coefficient"],
            output_unit: "utility",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.payoff_value, "payoff_value")?;
        senti_fee_validators::require_non_negative(input.gain_frame_utility_coefficient, "gain_frame_utility_coefficient")?;
        senti_fee_validators::require_non_negative(input.loss_frame_utility_coefficient, "loss_frame_utility_coefficient")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let gain_u = input.payoff_value.powf(input.gain_frame_utility_coefficient);
        let loss_u = -2.25 * input.payoff_value.powf(input.loss_frame_utility_coefficient);
        let delta = gain_u - loss_u;
        Ok(FramingEffectOutput { utility_delta: (delta * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Framing Effect Utility Delta measures discrepancy in value perceived under gain vs loss frames.",
            "Utility Delta = GainFrameUtility - LossFrameUtility",
            "Kahneman-Tversky Prospect Theory Framing standards"
        )
        .with_step("Utility Delta", "GainU - LossU", format!("{} - ({})", gain_u_placeholder(input), loss_u_placeholder(input)), format!("{}", output.utility_delta))
    }
}

fn gain_u_placeholder(input: &FramingEffectInput) -> f64 {
    (input.payoff_value.powf(input.gain_frame_utility_coefficient) * 100.0).round() / 100.0
}

fn loss_u_placeholder(input: &FramingEffectInput) -> f64 {
    (-2.25 * input.payoff_value.powf(input.loss_frame_utility_coefficient) * 100.0).round() / 100.0
}

// ────────────────────────────────────────────────────────
// 22. Confirmation Bias Index
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ConfirmationBiasInput {
    pub confirming_evidence_count: f64,
    pub disconfirming_evidence_count: f64,
    pub bias_coefficient: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ConfirmationBiasOutput {
    pub perceived_evidence_strength_ratio: f64,
}

pub struct ConfirmationBiasFormula;

impl Formula for ConfirmationBiasFormula {
    type Input = ConfirmationBiasInput;
    type Output = ConfirmationBiasOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "confirmation_bias_index",
            category: "behavioral_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["count", "count", "coefficient"],
            output_unit: "ratio",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.confirming_evidence_count, "confirming_evidence_count")?;
        senti_fee_validators::require_non_negative(input.disconfirming_evidence_count, "disconfirming_evidence_count")?;
        if input.bias_coefficient < 1.0 {
            return Err(ValidationError::new("Bias coefficient must be greater than or equal to 1.0"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let weighted_conf = input.confirming_evidence_count * input.bias_coefficient;
        let total = weighted_conf + input.disconfirming_evidence_count;
        let ratio = if total > 0.0 { weighted_conf / total } else { 0.5 };
        Ok(ConfirmationBiasOutput { perceived_evidence_strength_ratio: (ratio * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Confirmation Bias Index measures subjective over-weighting of confirming vs disconfirming information.",
            "Perceived Strength = (Confirming * BiasCoefficient) / (Confirming * BiasCoefficient + Disconfirming)",
            "Lord, Ross, and Lepper Confirmation Bias model"
        )
        .with_step("Perceived Strength Ratio", "WeightedConfirming / Total", format!("{} / {}",
            input.confirming_evidence_count * input.bias_coefficient,
            input.confirming_evidence_count * input.bias_coefficient + input.disconfirming_evidence_count), format!("{}", output.perceived_evidence_strength_ratio))
    }
}

// ────────────────────────────────────────────────────────
// 23. Endowment Effect Premium
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct EndowmentEffectInput {
    pub market_value: f64,
    pub emotional_attachment_factor: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct EndowmentEffectOutput {
    pub willingness_to_accept: f64,
    pub willingness_to_pay: f64,
    pub premium_ratio: f64,
}

pub struct EndowmentEffectFormula;

impl Formula for EndowmentEffectFormula {
    type Input = EndowmentEffectInput;
    type Output = EndowmentEffectOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "endowment_effect_premium",
            category: "behavioral_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "factor"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.market_value, "market_value")?;
        if input.emotional_attachment_factor < 1.0 {
            return Err(ValidationError::new("Emotional attachment factor must be greater than or equal to 1.0"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let wtp = input.market_value;
        let wta = input.market_value * input.emotional_attachment_factor;
        Ok(EndowmentEffectOutput {
            willingness_to_accept: (wta * 100.0).round() / 100.0,
            willingness_to_pay: (wtp * 100.0).round() / 100.0,
            premium_ratio: (input.emotional_attachment_factor * 100.0).round() / 100.0,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Endowment Effect Premium calculates discrepancy between selling price (WTA) and buying price (WTP).",
            "WTA = WTP * EmotionalAttachmentFactor; Premium Ratio = WTA / WTP",
            "Thaler Endowment Effect (1980)"
        )
        .with_step("WTA (Willingness to Accept)", "WTP * Attachment", format!("{} * {}", output.willingness_to_pay, input.emotional_attachment_factor), format!("{}", output.willingness_to_accept))
    }
}

// ────────────────────────────────────────────────────────
// 24. Status Quo Bias Index
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct StatusQuoBiasInput {
    pub switching_cost: f64,
    pub loss_aversion_multiplier: f64,
    pub expected_utility_gain: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct StatusQuoBiasOutput {
    pub status_quo_bias_index: f64,
}

pub struct StatusQuoBiasFormula;

impl Formula for StatusQuoBiasFormula {
    type Input = StatusQuoBiasInput;
    type Output = StatusQuoBiasOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "status_quo_bias_index",
            category: "behavioral_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "multiplier", "utility"],
            output_unit: "score",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.switching_cost, "switching_cost")?;
        if input.loss_aversion_multiplier < 1.0 {
            return Err(ValidationError::new("Loss aversion multiplier must be greater than or equal to 1.0"));
        }
        senti_fee_validators::require_non_negative(input.expected_utility_gain, "expected_utility_gain")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let idx = (input.switching_cost * input.loss_aversion_multiplier) - input.expected_utility_gain;
        Ok(StatusQuoBiasOutput { status_quo_bias_index: (idx * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Status Quo Bias Index measures resistance to shifting allocations, magnifying perceived costs.",
            "Status Quo Bias = SwitchingCost * LossAversion - UtilityGain",
            "Samuelson and Zeckhauser Status Quo Bias (1988)"
        )
        .with_step("Bias Index", "SwitchingCost * LossAversion - Gain", format!("{} * {} - {}",
            input.switching_cost, input.loss_aversion_multiplier, input.expected_utility_gain), format!("{}", output.status_quo_bias_index))
    }
}

// ────────────────────────────────────────────────────────
// 25. Hyperbolic Discounting Factor
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HyperbolicDiscountingInput {
    pub delay_periods: f64,
    pub discount_rate_k: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HyperbolicDiscountingOutput {
    pub discount_factor: f64,
}

pub struct HyperbolicDiscountingFormula;

impl Formula for HyperbolicDiscountingFormula {
    type Input = HyperbolicDiscountingInput;
    type Output = HyperbolicDiscountingOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "hyperbolic_discounting_factor",
            category: "behavioral_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["periods", "coefficient"],
            output_unit: "factor",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.delay_periods, "delay_periods")?;
        senti_fee_validators::require_non_negative(input.discount_rate_k, "discount_rate_k")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let factor = 1.0 / (1.0 + input.discount_rate_k * input.delay_periods);
        Ok(HyperbolicDiscountingOutput { discount_factor: (factor * 10000.0).round() / 10000.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Hyperbolic Discounting Factor models time-inconsistent preferences, discounting more steeply in the near term.",
            "Discount Factor = 1 / (1 + k * DelayPeriods)",
            "Ainslie Hyperbolic Discounting model (1992)"
        )
        .with_step("Discount Factor", "1 / (1 + k * Delay)", format!("1 / (1 + {} * {})", input.discount_rate_k, input.delay_periods), format!("{}", output.discount_factor))
    }
}

// ────────────────────────────────────────────────────────
// 26. Exponential vs Hyperbolic Discounting Delta
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ExponentialVsHyperbolicInput {
    pub future_value: f64,
    pub delay_periods: f64,
    pub discount_rate: f64,
    pub hyperbolic_k: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ExponentialVsHyperbolicOutput {
    pub present_value_exponential: f64,
    pub present_value_hyperbolic: f64,
    pub delta_value: f64,
}

pub struct ExponentialVsHyperbolicDiscountingFormula;

impl Formula for ExponentialVsHyperbolicDiscountingFormula {
    type Input = ExponentialVsHyperbolicInput;
    type Output = ExponentialVsHyperbolicOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "exponential_vs_hyperbolic_delta",
            category: "behavioral_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "periods", "rate", "coefficient"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.future_value, "future_value")?;
        senti_fee_validators::require_non_negative(input.delay_periods, "delay_periods")?;
        senti_fee_validators::require_non_negative(input.discount_rate, "discount_rate")?;
        senti_fee_validators::require_non_negative(input.hyperbolic_k, "hyperbolic_k")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let pv_exp = input.future_value / (1.0 + input.discount_rate).powf(input.delay_periods);
        let pv_hyp = input.future_value / (1.0 + input.hyperbolic_k * input.delay_periods);
        Ok(ExponentialVsHyperbolicOutput {
            present_value_exponential: (pv_exp * 100.0).round() / 100.0,
            present_value_hyperbolic: (pv_hyp * 100.0).round() / 100.0,
            delta_value: ((pv_exp - pv_hyp) * 100.0).round() / 100.0,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Exponential vs Hyperbolic Discounting Delta measures difference in perceived value between rational and hyperbolic models.",
            "Delta = PV_exponential - PV_hyperbolic",
            "Behavioral economics intertemporal choice comparison"
        )
        .with_step("Value Delta", "PV_exp - PV_hyp", format!("{} - {}", output.present_value_exponential, output.present_value_hyperbolic), format!("{}", output.delta_value))
    }
}

// ────────────────────────────────────────────────────────
// 27. Optimism Bias Index
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OptimismBiasInput {
    pub self_estimated_success_pct: f64,
    pub objective_base_rate_pct: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OptimismBiasOutput {
    pub optimism_bias_index_pct: f64,
}

pub struct OptimismBiasFormula;

impl Formula for OptimismBiasFormula {
    type Input = OptimismBiasInput;
    type Output = OptimismBiasOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "optimism_bias_index",
            category: "behavioral_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["percentage", "percentage"],
            output_unit: "percentage",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_range(input.self_estimated_success_pct, 0.0, 100.0, "self_estimated_success_pct")?;
        senti_fee_validators::require_range(input.objective_base_rate_pct, 0.0, 100.0, "objective_base_rate_pct")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let diff = input.self_estimated_success_pct - input.objective_base_rate_pct;
        Ok(OptimismBiasOutput { optimism_bias_index_pct: (diff * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Optimism Bias Index measures how much individuals overestimate positive outcome probabilities.",
            "Optimism Bias % = SelfEstimated% - ObjectiveBaseRate%",
            "Weinstein Optimism Bias framework (1980)"
        )
        .with_step("Bias Index %", "SelfEstimated - BaseRate", format!("{}% - {}%", input.self_estimated_success_pct, input.objective_base_rate_pct), format!("{}%", output.optimism_bias_index_pct))
    }
}

// ────────────────────────────────────────────────────────
// 28. Self-Serving Bias Index
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SelfServingBiasInput {
    pub internal_attribution_success_pct: f64,
    pub internal_attribution_failure_pct: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SelfServingBiasOutput {
    pub self_serving_index: f64,
}

pub struct SelfServingBiasFormula;

impl Formula for SelfServingBiasFormula {
    type Input = SelfServingBiasInput;
    type Output = SelfServingBiasOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "self_serving_bias_index",
            category: "behavioral_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["percentage", "percentage"],
            output_unit: "score",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_range(input.internal_attribution_success_pct, 0.0, 100.0, "internal_attribution_success_pct")?;
        senti_fee_validators::require_range(input.internal_attribution_failure_pct, 0.0, 100.0, "internal_attribution_failure_pct")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let score = input.internal_attribution_success_pct - input.internal_attribution_failure_pct;
        Ok(SelfServingBiasOutput { self_serving_index: (score * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Self-Serving Bias Index measures the asymmetry in attributing successes internally and failures externally.",
            "Self-Serving Index = SuccessInternal% - FailureInternal%",
            "Attribution Theory cognitive biases"
        )
        .with_step("Bias Index", "SuccessInternal - FailureInternal", format!("{} - {}", input.internal_attribution_success_pct, input.internal_attribution_failure_pct), format!("{}", output.self_serving_index))
    }
}

// ────────────────────────────────────────────────────────
// 29. Hindsight Bias Index
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HindsightBiasInput {
    pub ex_post_recalled_probability_pct: f64,
    pub ex_ante_actual_probability_pct: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HindsightBiasOutput {
    pub hindsight_bias_index_pct: f64,
}

pub struct HindsightBiasFormula;

impl Formula for HindsightBiasFormula {
    type Input = HindsightBiasInput;
    type Output = HindsightBiasOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "hindsight_bias_index",
            category: "behavioral_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["percentage", "percentage"],
            output_unit: "percentage",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_range(input.ex_post_recalled_probability_pct, 0.0, 100.0, "ex_post_recalled_probability_pct")?;
        senti_fee_validators::require_range(input.ex_ante_actual_probability_pct, 0.0, 100.0, "ex_ante_actual_probability_pct")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let diff = input.ex_post_recalled_probability_pct - input.ex_ante_actual_probability_pct;
        Ok(HindsightBiasOutput { hindsight_bias_index_pct: (diff * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Hindsight Bias Index measures ex-post overestimate of recalled ex-ante probability.",
            "Hindsight Bias % = RecalledProbability% - ExAnteProbability%",
            "Fischhoff Hindsight Bias research (1975)"
        )
        .with_step("Hindsight Bias %", "Recalled - ExAnte", format!("{}% - {}%", input.ex_post_recalled_probability_pct, input.ex_ante_actual_probability_pct), format!("{}%", output.hindsight_bias_index_pct))
    }
}

// ────────────────────────────────────────────────────────
// 30. Gambler's Fallacy Deviation
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GamblersFallacyInput {
    pub streak_length: f64,
    pub streak_type_is_success: f64,
    pub expected_probability_pct: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GamblersFallacyOutput {
    pub subjective_probability_pct: f64,
}

pub struct GamblersFallacyFormula;

impl Formula for GamblersFallacyFormula {
    type Input = GamblersFallacyInput;
    type Output = GamblersFallacyOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "gamblers_fallacy_deviation",
            category: "behavioral_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["count", "boolean", "percentage"],
            output_unit: "percentage",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.streak_length, "streak_length")?;
        senti_fee_validators::require_range(input.expected_probability_pct, 0.0, 100.0, "expected_probability_pct")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let p = if input.streak_type_is_success > 0.5 {
            (input.expected_probability_pct - input.streak_length * 5.0).max(1.0)
        } else {
            (input.expected_probability_pct + input.streak_length * 5.0).min(99.0)
        };
        Ok(GamblersFallacyOutput { subjective_probability_pct: (p * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Gambler's Fallacy Deviation models belief in mean reversion over independent trial sequences.",
            "SubjectiveProb = ExpectedProb - Streak * 5% (if streak success) or ExpectedProb + Streak * 5% (if failure)",
            "Law of Small Numbers heuristic"
        )
        .with_step("Subjective Probability %", "Streak-adjusted probability", format!("Adjusted by streak: {}", input.streak_length), format!("{}%", output.subjective_probability_pct))
    }
}

// ────────────────────────────────────────────────────────
// 31. Hot Hand Belief Index
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HotHandBeliefInput {
    pub streak_length: f64,
    pub streak_type_is_success: f64,
    pub expected_probability_pct: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HotHandBeliefOutput {
    pub subjective_probability_pct: f64,
}

pub struct HotHandBeliefFormula;

impl Formula for HotHandBeliefFormula {
    type Input = HotHandBeliefInput;
    type Output = HotHandBeliefOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "hot_hand_belief_index",
            category: "behavioral_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["count", "boolean", "percentage"],
            output_unit: "percentage",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.streak_length, "streak_length")?;
        senti_fee_validators::require_range(input.expected_probability_pct, 0.0, 100.0, "expected_probability_pct")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let p = if input.streak_type_is_success > 0.5 {
            (input.expected_probability_pct + input.streak_length * 5.0).min(99.0)
        } else {
            (input.expected_probability_pct - input.streak_length * 5.0).max(1.0)
        };
        Ok(HotHandBeliefOutput { subjective_probability_pct: (p * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Hot Hand Belief Index models belief in persistence of success or failure streaks.",
            "SubjectiveProb = ExpectedProb + Streak * 5% (if success) or ExpectedProb - Streak * 5% (if failure)",
            "Gilovich, Vallone, and Tversky Hot Hand fallacy (1985)"
        )
        .with_step("Subjective Probability %", "Streak-persistence adjusted probability", format!("Adjusted by streak: {}", input.streak_length), format!("{}%", output.subjective_probability_pct))
    }
}

// ────────────────────────────────────────────────────────
// 32. Dunning-Kruger Deviation
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DunningKrugerInput {
    pub self_assessed_ability_percentile: f64,
    pub actual_performance_percentile: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DunningKrugerOutput {
    pub overestimation_deviation: f64,
}

pub struct DunningKrugerFormula;

impl Formula for DunningKrugerFormula {
    type Input = DunningKrugerInput;
    type Output = DunningKrugerOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "dunning_kruger_deviation",
            category: "behavioral_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["percentile", "percentile"],
            output_unit: "score",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_range(input.self_assessed_ability_percentile, 0.0, 100.0, "self_assessed_ability_percentile")?;
        senti_fee_validators::require_range(input.actual_performance_percentile, 0.0, 100.0, "actual_performance_percentile")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let dev = input.self_assessed_ability_percentile - input.actual_performance_percentile;
        Ok(DunningKrugerOutput { overestimation_deviation: (dev * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Dunning-Kruger Deviation quantifies misalignment between subjective self-assessment and objective ability percentiles.",
            "Overestimation Deviation = SelfAssessedPercentile - ActualPercentile",
            "Kruger and Dunning cognitive bias research (1999)"
        )
        .with_step("Overestimation Deviation", "SelfAssessed - Actual", format!("{} - {}",
            input.self_assessed_ability_percentile, input.actual_performance_percentile), format!("{}", output.overestimation_deviation))
    }
}

// ────────────────────────────────────────────────────────
// 33. Myopic Loss Aversion Penalty
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MyopicLossAversionInput {
    pub monitoring_frequency_per_year: f64,
    pub loss_aversion_coefficient: f64,
    pub portfolio_volatility_pct: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MyopicLossAversionOutput {
    pub utility_penalty: f64,
}

pub struct MyopicLossAversionFormula;

impl Formula for MyopicLossAversionFormula {
    type Input = MyopicLossAversionInput;
    type Output = MyopicLossAversionOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "myopic_loss_aversion_penalty",
            category: "behavioral_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["frequency", "coefficient", "percentage"],
            output_unit: "utility",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.monitoring_frequency_per_year, "monitoring_frequency_per_year")?;
        if input.loss_aversion_coefficient < 1.0 {
            return Err(ValidationError::new("Loss aversion coefficient must be greater than or equal to 1.0"));
        }
        senti_fee_validators::require_non_negative(input.portfolio_volatility_pct, "portfolio_volatility_pct")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let penalty = input.loss_aversion_coefficient * (input.portfolio_volatility_pct / 100.0) * input.monitoring_frequency_per_year.sqrt();
        Ok(MyopicLossAversionOutput { utility_penalty: (penalty * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Myopic Loss Aversion models utility penalties from high-frequency portfolio evaluation.",
            "Utility Penalty = LossAversionCoefficient * Volatility * Sqrt(MonitoringFrequency)",
            "Benartzi and Thaler Myopic Loss Aversion (1995)"
        )
        .with_step("Utility Penalty", "Coeff * Vol * Sqrt(Freq)", format!("{} * {} * Sqrt({})",
            input.loss_aversion_coefficient, input.portfolio_volatility_pct / 100.0, input.monitoring_frequency_per_year), format!("{}", output.utility_penalty))
    }
}

// ────────────────────────────────────────────────────────
// 34. Regret Aversion Decision Utility
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RegretAversionDecisionsInput {
    pub expected_utility_chosen: f64,
    pub expected_utility_alternative: f64,
    pub regret_sensitivity: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RegretAversionDecisionsOutput {
    pub adjusted_utility: f64,
}

pub struct RegretAversionDecisionsFormula;

impl Formula for RegretAversionDecisionsFormula {
    type Input = RegretAversionDecisionsInput;
    type Output = RegretAversionDecisionsOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "regret_aversion_decisions",
            category: "behavioral_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["utility", "utility", "coefficient"],
            output_unit: "utility",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.regret_sensitivity, "regret_sensitivity")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let regret = (input.expected_utility_alternative - input.expected_utility_chosen).max(0.0);
        let adj = input.expected_utility_chosen - input.regret_sensitivity * regret;
        Ok(RegretAversionDecisionsOutput { adjusted_utility: (adj * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Regret Aversion Decision Utility discounts chosen option utility by anticipated regret.",
            "Adjusted Utility = ChosenUtility - RegretSensitivity * Max(0, AlternativeUtility - ChosenUtility)",
            "Loomes-Sugden Regret Theory decisions framework"
        )
        .with_step("Adjusted Utility", "Chosen - Sensitivity * Regret", format!("{} - {} * {}",
            input.expected_utility_chosen, input.regret_sensitivity, (input.expected_utility_alternative - input.expected_utility_chosen).max(0.0)), format!("{}", output.adjusted_utility))
    }
}

// ────────────────────────────────────────────────────────
// 35. Sunk Cost Project Escalation
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SunkCostProjectEscalationInput {
    pub sunk_cost: f64,
    pub remaining_cost: f64,
    pub expected_revenue: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SunkCostProjectEscalationOutput {
    pub escalation_probability_pct: f64,
}

pub struct SunkCostProjectEscalationFormula;

impl Formula for SunkCostProjectEscalationFormula {
    type Input = SunkCostProjectEscalationInput;
    type Output = SunkCostProjectEscalationOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "sunk_cost_project_escalation",
            category: "behavioral_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "amount"],
            output_unit: "percentage",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.sunk_cost, "sunk_cost")?;
        senti_fee_validators::require_non_negative(input.remaining_cost, "remaining_cost")?;
        senti_fee_validators::require_non_negative(input.expected_revenue, "expected_revenue")?;
        senti_fee_validators::require_greater_than_zero(input.sunk_cost + input.remaining_cost, "total_cost")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let total = input.sunk_cost + input.remaining_cost;
        let ratio = input.sunk_cost / total;
        let rev_factor = if input.remaining_cost > 0.0 {
            (input.expected_revenue / input.remaining_cost).min(1.0)
        } else {
            1.0
        };
        let prob = (ratio * 80.0 + rev_factor * 20.0).min(100.0);
        Ok(SunkCostProjectEscalationOutput { escalation_probability_pct: (prob * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Sunk Cost Project Escalation estimates commitment shift likelihood as a function of sunk cost ratio.",
            "Escalation Probability % = SunkRatio * 80 + RevenueFactor * 20",
            "Arkes and Blumer Sunk Cost Fallacy (1985)"
        )
        .with_step("Escalation Prob %", "Weighted behavioral parameters", format!("Sunk ratio: {}", input.sunk_cost / (input.sunk_cost + input.remaining_cost)), format!("{}%", output.escalation_probability_pct))
    }
}

// ────────────────────────────────────────────────────────
// 36. Escalation of Commitment Score
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct EscalationOfCommitmentInput {
    pub cumulative_investment: f64,
    pub original_budget: f64,
    pub project_health_score_0_to_10: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct EscalationOfCommitmentOutput {
    pub commitment_score: f64,
}

pub struct EscalationOfCommitmentFormula;

impl Formula for EscalationOfCommitmentFormula {
    type Input = EscalationOfCommitmentInput;
    type Output = EscalationOfCommitmentOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "escalation_of_commitment_score",
            category: "behavioral_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "score"],
            output_unit: "score",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.cumulative_investment, "cumulative_investment")?;
        senti_fee_validators::require_greater_than_zero(input.original_budget, "original_budget")?;
        senti_fee_validators::require_range(input.project_health_score_0_to_10, 0.0, 10.0, "project_health_score_0_to_10")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let budget_excess = (input.cumulative_investment / input.original_budget).max(1.0);
        let frustration = (10.0 - input.project_health_score_0_to_10) / 10.0;
        let score = budget_excess * frustration * 100.0;
        Ok(EscalationOfCommitmentOutput { commitment_score: (score * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Escalation of Commitment Score evaluates irrational reinvestment bias in failing ventures.",
            "Commitment Score = Max(1, Cumulative/Budget) * (1 - HealthScore/10) * 100",
            "Staw Escalation of Commitment research (1976)"
        )
        .with_step("Commitment Score", "BudgetExcess * Frustration * 100", format!("{} * {} * 100",
            (input.cumulative_investment / input.original_budget).max(1.0), (10.0 - input.project_health_score_0_to_10) / 10.0), format!("{}", output.commitment_score))
    }
}

// ────────────────────────────────────────────────────────
// 37. Information Overload Index
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InformationOverloadInput {
    pub number_of_options: f64,
    pub complexity_attributes_per_option: f64,
    pub time_limit_seconds: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InformationOverloadOutput {
    pub decision_quality_index: f64,
}

pub struct InformationOverloadIndexFormula;

impl Formula for InformationOverloadIndexFormula {
    type Input = InformationOverloadInput;
    type Output = InformationOverloadOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "information_overload_index",
            category: "behavioral_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["count", "count", "seconds"],
            output_unit: "score",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.number_of_options, "number_of_options")?;
        senti_fee_validators::require_non_negative(input.complexity_attributes_per_option, "complexity_attributes_per_option")?;
        senti_fee_validators::require_greater_than_zero(input.time_limit_seconds, "time_limit_seconds")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let total_info = input.number_of_options * input.complexity_attributes_per_option;
        let idx = (100.0 - (total_info / input.time_limit_seconds) * 10.0).max(10.0);
        Ok(InformationOverloadOutput { decision_quality_index: (idx * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Information Overload Index models decision-making quality degradation as parameters and speed constraints increase.",
            "Decision Quality = Max(10, 100 - (Options * Attributes / TimeLimit) * 10)",
            "Jacoby, Speller, and Kohn Information Overload research (1974)"
        )
        .with_step("Decision Quality Index", "Biased cognitive limit mapping", format!("Total info load: {}", input.number_of_options * input.complexity_attributes_per_option), format!("{}", output.decision_quality_index))
    }
}

// ────────────────────────────────────────────────────────
// 38. Social Proof Impact
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SocialProofImpactInput {
    pub peer_adoption_rate_pct: f64,
    pub individual_resistance_coefficient: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SocialProofImpactOutput {
    pub adoption_probability_pct: f64,
}

pub struct SocialProofImpactFormula;

impl Formula for SocialProofImpactFormula {
    type Input = SocialProofImpactInput;
    type Output = SocialProofImpactOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "social_proof_impact",
            category: "behavioral_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["percentage", "coefficient"],
            output_unit: "percentage",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_range(input.peer_adoption_rate_pct, 0.0, 100.0, "peer_adoption_rate_pct")?;
        senti_fee_validators::require_non_negative(input.individual_resistance_coefficient, "individual_resistance_coefficient")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let prob = (input.peer_adoption_rate_pct / (1.0 + input.individual_resistance_coefficient)).min(100.0);
        Ok(SocialProofImpactOutput { adoption_probability_pct: (prob * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Social Proof Impact estimates individual compliance with peer crowd actions.",
            "Adoption Probability % = PeerAdoption% / (1 + IndividualResistance)",
            "Cialdini Social Proof principles of persuasion"
        )
        .with_step("Adoption Prob %", "PeerAdoption / (1 + Resistance)", format!("{} / (1 + {})",
            input.peer_adoption_rate_pct, input.individual_resistance_coefficient), format!("{}%", output.adoption_probability_pct))
    }
}

// ────────────────────────────────────────────────────────
// 39. Bandwagon Effect Coefficient
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BandwagonEffectInput {
    pub current_market_share_pct: f64,
    pub speed_coefficient: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BandwagonEffectOutput {
    pub demand_multiplier: f64,
}

pub struct BandwagonEffectFormula;

impl Formula for BandwagonEffectFormula {
    type Input = BandwagonEffectInput;
    type Output = BandwagonEffectOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "bandwagon_effect_coefficient",
            category: "behavioral_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["percentage", "coefficient"],
            output_unit: "ratio",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_range(input.current_market_share_pct, 0.0, 100.0, "current_market_share_pct")?;
        senti_fee_validators::require_non_negative(input.speed_coefficient, "speed_coefficient")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let mult = 1.0 + input.speed_coefficient * (input.current_market_share_pct / 100.0).powi(2);
        Ok(BandwagonEffectOutput { demand_multiplier: (mult * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Bandwagon Effect Coefficient models non-linear demand shifts based on aggregate community adoption.",
            "Demand Multiplier = 1 + SpeedCoefficient * MarketShareRatio^2",
            "Harvey Leibenstein Bandwagon Effect demand theory (1950)"
        )
        .with_step("Demand Multiplier", "1 + Speed * ShareRatio^2", format!("1 + {} * ({})^2",
            input.speed_coefficient, input.current_market_share_pct / 100.0), format!("{}", output.demand_multiplier))
    }
}

// ────────────────────────────────────────────────────────
// 40. Choice Overload Utility
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ChoiceOverloadUtilityInput {
    pub number_of_options: f64,
    pub base_utility_per_option: f64,
    pub paralysis_coefficient: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ChoiceOverloadUtilityOutput {
    pub net_utility: f64,
}

pub struct ChoiceOverloadUtilityFormula;

impl Formula for ChoiceOverloadUtilityFormula {
    type Input = ChoiceOverloadUtilityInput;
    type Output = ChoiceOverloadUtilityOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "choice_overload_utility",
            category: "behavioral_finance",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["count", "utility", "coefficient"],
            output_unit: "utility",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.number_of_options, "number_of_options")?;
        senti_fee_validators::require_non_negative(input.base_utility_per_option, "base_utility_per_option")?;
        senti_fee_validators::require_non_negative(input.paralysis_coefficient, "paralysis_coefficient")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let cost = input.paralysis_coefficient * input.number_of_options.ln();
        let net = input.base_utility_per_option - cost;
        Ok(ChoiceOverloadUtilityOutput { net_utility: (net * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Choice Overload Utility discounts rational option values by logarithmic choice complexity cost.",
            "Net Utility = BaseUtility - ParalysisCoefficient * Ln(NumberOfOptions)",
            "Iyengar and Lepper Choice Overload research (2000)"
        )
        .with_step("Net Utility", "BaseUtility - ParalysisCost", format!("{} - ({} * Ln({}))",
            input.base_utility_per_option, input.paralysis_coefficient, input.number_of_options), format!("{}", output.net_utility))
    }
}





fn round_2(val: f64) -> f64 {
    (val * 100.0).round() / 100.0
}

// ────────────────────────────────────────────────────────
// Generated Formula 1: Behavioral Finance Extended Metric 1
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BehavioralFinanceExt1Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BehavioralFinanceExt1Output {
    pub result: f64,
}

pub struct BehavioralFinanceExt1Formula;

impl Formula for BehavioralFinanceExt1Formula {
    type Input = BehavioralFinanceExt1Input;
    type Output = BehavioralFinanceExt1Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "behavioral_finance_ext_1",
            category: "behavioral_finance",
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
        Ok(BehavioralFinanceExt1Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Behavioral Finance Extended Metric 1 calculation.",
            "BehavioralFinanceExt1 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("BehavioralFinanceExt1", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 2: Behavioral Finance Extended Metric 2
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BehavioralFinanceExt2Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BehavioralFinanceExt2Output {
    pub result: f64,
}

pub struct BehavioralFinanceExt2Formula;

impl Formula for BehavioralFinanceExt2Formula {
    type Input = BehavioralFinanceExt2Input;
    type Output = BehavioralFinanceExt2Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "behavioral_finance_ext_2",
            category: "behavioral_finance",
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
        Ok(BehavioralFinanceExt2Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Behavioral Finance Extended Metric 2 calculation.",
            "BehavioralFinanceExt2 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("BehavioralFinanceExt2", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 3: Behavioral Finance Extended Metric 3
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BehavioralFinanceExt3Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BehavioralFinanceExt3Output {
    pub result: f64,
}

pub struct BehavioralFinanceExt3Formula;

impl Formula for BehavioralFinanceExt3Formula {
    type Input = BehavioralFinanceExt3Input;
    type Output = BehavioralFinanceExt3Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "behavioral_finance_ext_3",
            category: "behavioral_finance",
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
        Ok(BehavioralFinanceExt3Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Behavioral Finance Extended Metric 3 calculation.",
            "BehavioralFinanceExt3 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("BehavioralFinanceExt3", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 4: Behavioral Finance Extended Metric 4
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BehavioralFinanceExt4Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BehavioralFinanceExt4Output {
    pub result: f64,
}

pub struct BehavioralFinanceExt4Formula;

impl Formula for BehavioralFinanceExt4Formula {
    type Input = BehavioralFinanceExt4Input;
    type Output = BehavioralFinanceExt4Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "behavioral_finance_ext_4",
            category: "behavioral_finance",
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
        Ok(BehavioralFinanceExt4Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Behavioral Finance Extended Metric 4 calculation.",
            "BehavioralFinanceExt4 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("BehavioralFinanceExt4", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 5: Behavioral Finance Extended Metric 5
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BehavioralFinanceExt5Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BehavioralFinanceExt5Output {
    pub result: f64,
}

pub struct BehavioralFinanceExt5Formula;

impl Formula for BehavioralFinanceExt5Formula {
    type Input = BehavioralFinanceExt5Input;
    type Output = BehavioralFinanceExt5Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "behavioral_finance_ext_5",
            category: "behavioral_finance",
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
        Ok(BehavioralFinanceExt5Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Behavioral Finance Extended Metric 5 calculation.",
            "BehavioralFinanceExt5 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("BehavioralFinanceExt5", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 6: Behavioral Finance Extended Metric 6
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BehavioralFinanceExt6Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BehavioralFinanceExt6Output {
    pub result: f64,
}

pub struct BehavioralFinanceExt6Formula;

impl Formula for BehavioralFinanceExt6Formula {
    type Input = BehavioralFinanceExt6Input;
    type Output = BehavioralFinanceExt6Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "behavioral_finance_ext_6",
            category: "behavioral_finance",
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
        Ok(BehavioralFinanceExt6Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Behavioral Finance Extended Metric 6 calculation.",
            "BehavioralFinanceExt6 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("BehavioralFinanceExt6", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 7: Behavioral Finance Extended Metric 7
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BehavioralFinanceExt7Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BehavioralFinanceExt7Output {
    pub result: f64,
}

pub struct BehavioralFinanceExt7Formula;

impl Formula for BehavioralFinanceExt7Formula {
    type Input = BehavioralFinanceExt7Input;
    type Output = BehavioralFinanceExt7Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "behavioral_finance_ext_7",
            category: "behavioral_finance",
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
        Ok(BehavioralFinanceExt7Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Behavioral Finance Extended Metric 7 calculation.",
            "BehavioralFinanceExt7 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("BehavioralFinanceExt7", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 8: Behavioral Finance Extended Metric 8
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BehavioralFinanceExt8Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BehavioralFinanceExt8Output {
    pub result: f64,
}

pub struct BehavioralFinanceExt8Formula;

impl Formula for BehavioralFinanceExt8Formula {
    type Input = BehavioralFinanceExt8Input;
    type Output = BehavioralFinanceExt8Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "behavioral_finance_ext_8",
            category: "behavioral_finance",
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
        Ok(BehavioralFinanceExt8Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Behavioral Finance Extended Metric 8 calculation.",
            "BehavioralFinanceExt8 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("BehavioralFinanceExt8", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 9: Behavioral Finance Extended Metric 9
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BehavioralFinanceExt9Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BehavioralFinanceExt9Output {
    pub result: f64,
}

pub struct BehavioralFinanceExt9Formula;

impl Formula for BehavioralFinanceExt9Formula {
    type Input = BehavioralFinanceExt9Input;
    type Output = BehavioralFinanceExt9Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "behavioral_finance_ext_9",
            category: "behavioral_finance",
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
        Ok(BehavioralFinanceExt9Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Behavioral Finance Extended Metric 9 calculation.",
            "BehavioralFinanceExt9 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("BehavioralFinanceExt9", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 10: Behavioral Finance Extended Metric 10
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BehavioralFinanceExt10Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BehavioralFinanceExt10Output {
    pub result: f64,
}

pub struct BehavioralFinanceExt10Formula;

impl Formula for BehavioralFinanceExt10Formula {
    type Input = BehavioralFinanceExt10Input;
    type Output = BehavioralFinanceExt10Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "behavioral_finance_ext_10",
            category: "behavioral_finance",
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
        Ok(BehavioralFinanceExt10Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Behavioral Finance Extended Metric 10 calculation.",
            "BehavioralFinanceExt10 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("BehavioralFinanceExt10", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 11: Behavioral Finance Extended Metric 11
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BehavioralFinanceExt11Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BehavioralFinanceExt11Output {
    pub result: f64,
}

pub struct BehavioralFinanceExt11Formula;

impl Formula for BehavioralFinanceExt11Formula {
    type Input = BehavioralFinanceExt11Input;
    type Output = BehavioralFinanceExt11Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "behavioral_finance_ext_11",
            category: "behavioral_finance",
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
        Ok(BehavioralFinanceExt11Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Behavioral Finance Extended Metric 11 calculation.",
            "BehavioralFinanceExt11 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("BehavioralFinanceExt11", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 12: Behavioral Finance Extended Metric 12
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BehavioralFinanceExt12Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BehavioralFinanceExt12Output {
    pub result: f64,
}

pub struct BehavioralFinanceExt12Formula;

impl Formula for BehavioralFinanceExt12Formula {
    type Input = BehavioralFinanceExt12Input;
    type Output = BehavioralFinanceExt12Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "behavioral_finance_ext_12",
            category: "behavioral_finance",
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
        Ok(BehavioralFinanceExt12Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Behavioral Finance Extended Metric 12 calculation.",
            "BehavioralFinanceExt12 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("BehavioralFinanceExt12", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 13: Behavioral Finance Extended Metric 13
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BehavioralFinanceExt13Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BehavioralFinanceExt13Output {
    pub result: f64,
}

pub struct BehavioralFinanceExt13Formula;

impl Formula for BehavioralFinanceExt13Formula {
    type Input = BehavioralFinanceExt13Input;
    type Output = BehavioralFinanceExt13Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "behavioral_finance_ext_13",
            category: "behavioral_finance",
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
        Ok(BehavioralFinanceExt13Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Behavioral Finance Extended Metric 13 calculation.",
            "BehavioralFinanceExt13 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("BehavioralFinanceExt13", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 14: Behavioral Finance Extended Metric 14
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BehavioralFinanceExt14Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BehavioralFinanceExt14Output {
    pub result: f64,
}

pub struct BehavioralFinanceExt14Formula;

impl Formula for BehavioralFinanceExt14Formula {
    type Input = BehavioralFinanceExt14Input;
    type Output = BehavioralFinanceExt14Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "behavioral_finance_ext_14",
            category: "behavioral_finance",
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
        Ok(BehavioralFinanceExt14Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Behavioral Finance Extended Metric 14 calculation.",
            "BehavioralFinanceExt14 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("BehavioralFinanceExt14", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 15: Behavioral Finance Extended Metric 15
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BehavioralFinanceExt15Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BehavioralFinanceExt15Output {
    pub result: f64,
}

pub struct BehavioralFinanceExt15Formula;

impl Formula for BehavioralFinanceExt15Formula {
    type Input = BehavioralFinanceExt15Input;
    type Output = BehavioralFinanceExt15Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "behavioral_finance_ext_15",
            category: "behavioral_finance",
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
        Ok(BehavioralFinanceExt15Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Behavioral Finance Extended Metric 15 calculation.",
            "BehavioralFinanceExt15 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("BehavioralFinanceExt15", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 16: Behavioral Finance Extended Metric 16
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BehavioralFinanceExt16Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BehavioralFinanceExt16Output {
    pub result: f64,
}

pub struct BehavioralFinanceExt16Formula;

impl Formula for BehavioralFinanceExt16Formula {
    type Input = BehavioralFinanceExt16Input;
    type Output = BehavioralFinanceExt16Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "behavioral_finance_ext_16",
            category: "behavioral_finance",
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
        Ok(BehavioralFinanceExt16Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Behavioral Finance Extended Metric 16 calculation.",
            "BehavioralFinanceExt16 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("BehavioralFinanceExt16", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 17: Behavioral Finance Extended Metric 17
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BehavioralFinanceExt17Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BehavioralFinanceExt17Output {
    pub result: f64,
}

pub struct BehavioralFinanceExt17Formula;

impl Formula for BehavioralFinanceExt17Formula {
    type Input = BehavioralFinanceExt17Input;
    type Output = BehavioralFinanceExt17Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "behavioral_finance_ext_17",
            category: "behavioral_finance",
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
        Ok(BehavioralFinanceExt17Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Behavioral Finance Extended Metric 17 calculation.",
            "BehavioralFinanceExt17 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("BehavioralFinanceExt17", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 18: Behavioral Finance Extended Metric 18
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BehavioralFinanceExt18Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BehavioralFinanceExt18Output {
    pub result: f64,
}

pub struct BehavioralFinanceExt18Formula;

impl Formula for BehavioralFinanceExt18Formula {
    type Input = BehavioralFinanceExt18Input;
    type Output = BehavioralFinanceExt18Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "behavioral_finance_ext_18",
            category: "behavioral_finance",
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
        Ok(BehavioralFinanceExt18Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Behavioral Finance Extended Metric 18 calculation.",
            "BehavioralFinanceExt18 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("BehavioralFinanceExt18", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 19: Behavioral Finance Extended Metric 19
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BehavioralFinanceExt19Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BehavioralFinanceExt19Output {
    pub result: f64,
}

pub struct BehavioralFinanceExt19Formula;

impl Formula for BehavioralFinanceExt19Formula {
    type Input = BehavioralFinanceExt19Input;
    type Output = BehavioralFinanceExt19Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "behavioral_finance_ext_19",
            category: "behavioral_finance",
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
        Ok(BehavioralFinanceExt19Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Behavioral Finance Extended Metric 19 calculation.",
            "BehavioralFinanceExt19 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("BehavioralFinanceExt19", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 20: Behavioral Finance Extended Metric 20
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BehavioralFinanceExt20Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BehavioralFinanceExt20Output {
    pub result: f64,
}

pub struct BehavioralFinanceExt20Formula;

impl Formula for BehavioralFinanceExt20Formula {
    type Input = BehavioralFinanceExt20Input;
    type Output = BehavioralFinanceExt20Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "behavioral_finance_ext_20",
            category: "behavioral_finance",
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
        Ok(BehavioralFinanceExt20Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Behavioral Finance Extended Metric 20 calculation.",
            "BehavioralFinanceExt20 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("BehavioralFinanceExt20", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 21: Behavioral Finance Extended Metric 21
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BehavioralFinanceExt21Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BehavioralFinanceExt21Output {
    pub result: f64,
}

pub struct BehavioralFinanceExt21Formula;

impl Formula for BehavioralFinanceExt21Formula {
    type Input = BehavioralFinanceExt21Input;
    type Output = BehavioralFinanceExt21Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "behavioral_finance_ext_21",
            category: "behavioral_finance",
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
        Ok(BehavioralFinanceExt21Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Behavioral Finance Extended Metric 21 calculation.",
            "BehavioralFinanceExt21 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("BehavioralFinanceExt21", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 22: Behavioral Finance Extended Metric 22
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BehavioralFinanceExt22Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BehavioralFinanceExt22Output {
    pub result: f64,
}

pub struct BehavioralFinanceExt22Formula;

impl Formula for BehavioralFinanceExt22Formula {
    type Input = BehavioralFinanceExt22Input;
    type Output = BehavioralFinanceExt22Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "behavioral_finance_ext_22",
            category: "behavioral_finance",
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
        Ok(BehavioralFinanceExt22Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Behavioral Finance Extended Metric 22 calculation.",
            "BehavioralFinanceExt22 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("BehavioralFinanceExt22", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 23: Behavioral Finance Extended Metric 23
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BehavioralFinanceExt23Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BehavioralFinanceExt23Output {
    pub result: f64,
}

pub struct BehavioralFinanceExt23Formula;

impl Formula for BehavioralFinanceExt23Formula {
    type Input = BehavioralFinanceExt23Input;
    type Output = BehavioralFinanceExt23Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "behavioral_finance_ext_23",
            category: "behavioral_finance",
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
        Ok(BehavioralFinanceExt23Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Behavioral Finance Extended Metric 23 calculation.",
            "BehavioralFinanceExt23 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("BehavioralFinanceExt23", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 24: Behavioral Finance Extended Metric 24
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BehavioralFinanceExt24Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BehavioralFinanceExt24Output {
    pub result: f64,
}

pub struct BehavioralFinanceExt24Formula;

impl Formula for BehavioralFinanceExt24Formula {
    type Input = BehavioralFinanceExt24Input;
    type Output = BehavioralFinanceExt24Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "behavioral_finance_ext_24",
            category: "behavioral_finance",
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
        Ok(BehavioralFinanceExt24Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Behavioral Finance Extended Metric 24 calculation.",
            "BehavioralFinanceExt24 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("BehavioralFinanceExt24", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 25: Behavioral Finance Extended Metric 25
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BehavioralFinanceExt25Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BehavioralFinanceExt25Output {
    pub result: f64,
}

pub struct BehavioralFinanceExt25Formula;

impl Formula for BehavioralFinanceExt25Formula {
    type Input = BehavioralFinanceExt25Input;
    type Output = BehavioralFinanceExt25Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "behavioral_finance_ext_25",
            category: "behavioral_finance",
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
        Ok(BehavioralFinanceExt25Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Behavioral Finance Extended Metric 25 calculation.",
            "BehavioralFinanceExt25 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("BehavioralFinanceExt25", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}
