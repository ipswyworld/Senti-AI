//! # AI, Data Science & Financial Intelligence Formula Suite
//!
//! Contains 20 formulas modeling:
//! - Information theory and activations: Entropy, KL divergence, Sigmoid, Softmax
//! - Vector space metrics: Cosine similarity, Euclidean distance, Manhattan distance, TF-IDF
//! - Evaluation metrics: Precision, Recall, F1 score, ROC-AUC, Log Loss, Gini impurity
//! - Regression errors: MSE, MAE, R^2, Adjusted R^2, MAPE, Bias-Variance decomposition.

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
pub struct AiStandardInput {
    pub factor_a: f64,
    pub factor_b: f64,
}

// ────────────────────────────────────────────────────────
// 1. Information Entropy
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ProbabilitiesInput {
    pub probabilities: Vec<f64>,
}

pub struct InformationEntropyFormula;

impl Formula for InformationEntropyFormula {
    type Input = ProbabilitiesInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "information_entropy",
            category: "ai_data_science",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rates"],
            output_unit: "bits",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        if input.probabilities.is_empty() {
            return Err(ValidationError::new("probabilities list cannot be empty"));
        }
        let sum: f64 = input.probabilities.iter().cloned().sum();
        if (sum - 1.0).abs() > 0.01 {
            return Err(ValidationError::new("probabilities must sum to 1.0"));
        }
        for p in &input.probabilities {
            require_percentage(*p, "probability")?;
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let mut entropy = 0.0;
        for p in &input.probabilities {
            if *p > 0.0 {
                entropy -= p * p.log2();
            }
        }
        Ok(ValueOutput { value: round_2(entropy) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates Shannon Information Entropy representing uncertainty or information density.",
            "Entropy = -∑ p(x) * log2(p(x))",
            "Information theory standards"
        )
        .with_step("Entropy", "Shannon entropy summation", format!("Sample count: {}", input.probabilities.len()), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 2. Kullback-Leibler Divergence (KL Divergence)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct KlDivergenceInput {
    pub p: Vec<f64>,
    pub q: Vec<f64>,
}

pub struct KullbackLeiblerDivergenceFormula;

impl Formula for KullbackLeiblerDivergenceFormula {
    type Input = KlDivergenceInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "kullback_leibler_divergence",
            category: "ai_data_science",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rates", "rates"],
            output_unit: "bits",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        if input.p.is_empty() || input.p.len() != input.q.len() {
            return Err(ValidationError::new("p and q probability lists must be of equal non-zero length"));
        }
        for (pi, qi) in input.p.iter().zip(input.q.iter()) {
            require_percentage(*pi, "p")?;
            require_percentage(*qi, "q")?;
            if *qi == 0.0 && *pi > 0.0 {
                return Err(ValidationError::new("q cannot contain 0.0 where p is positive"));
            }
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let mut kl = 0.0;
        for (pi, qi) in input.p.iter().zip(input.q.iter()) {
            if *pi > 0.0 {
                kl += pi * (pi / qi).log2();
            }
        }
        Ok(ValueOutput { value: round_2(kl) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates relative entropy/Kullback-Leibler divergence between two probability distributions.",
            "KL Divergence = ∑ P(x) * log2(P(x) / Q(x))",
            "Information theory standards"
        )
        .with_step("KL Divergence", "Entropy divergence summation", format!("Vector size: {}", input.p.len()), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 3. Sigmoid Activation Function
// ────────────────────────────────────────────────────────

pub struct SigmoidActivationFormula;

impl Formula for SigmoidActivationFormula {
    type Input = AiStandardInput; // factor_a = x_value
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "sigmoid_activation",
            category: "ai_data_science",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["score", "none"],
            output_unit: "rate",
            requires: &[],
        }
    }

    fn validate(&self, _input: &Self::Input) -> Result<(), ValidationError> {
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // Sigmoid(x) = 1 / (1 + e^-x)
        let s = 1.0 / (1.0 + (-input.factor_a).exp());
        Ok(ValueOutput { value: round_rate(s) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates Sigmoid activation function mapping values between 0.0 and 1.0.",
            "Sigmoid = 1 / (1 + e^-x)",
            "Neural network activation standard"
        )
        .with_step("Sigmoid", "1 / (1 + e^-x)", format!("1 / (1 + e^-({}))", input.factor_a), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 4. Softmax Probability
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SoftmaxInput {
    pub logits: Vec<f64>,
    pub target_index: usize,
}

pub struct SoftmaxProbabilityFormula;

impl Formula for SoftmaxProbabilityFormula {
    type Input = SoftmaxInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "softmax_probability",
            category: "ai_data_science",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["scores", "index"],
            output_unit: "rate",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        if input.logits.is_empty() {
            return Err(ValidationError::new("logits cannot be empty"));
        }
        if input.target_index >= input.logits.len() {
            return Err(ValidationError::new("target_index out of bounds"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let max_logit = input.logits.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        let exps: Vec<f64> = input.logits.iter().map(|&x| (x - max_logit).exp()).collect();
        let sum: f64 = exps.iter().sum();
        let target_exp = exps[input.target_index];
        Ok(ValueOutput { value: round_rate(target_exp / sum) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates Softmax probability distribution for logit outputs.",
            "Softmax = e^(x_target) / ∑ e^(x_i)",
            "Neural network output activation standards"
        )
        .with_step("Softmax Probability", "Exponent division", format!("Logits count: {}, Target: {}", input.logits.len(), input.target_index), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 5. Cosine Similarity Score
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct VectorsInput {
    pub vector_a: Vec<f64>,
    pub vector_b: Vec<f64>,
}

pub struct CosineSimilarityScoreFormula;

impl Formula for CosineSimilarityScoreFormula {
    type Input = VectorsInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "cosine_similarity_score",
            category: "ai_data_science",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["vector", "vector"],
            output_unit: "score",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        if input.vector_a.is_empty() || input.vector_a.len() != input.vector_b.len() {
            return Err(ValidationError::new("vector_a and vector_b must have equal non-zero length"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let dot: f64 = input.vector_a.iter().zip(input.vector_b.iter()).map(|(&x, &y)| x * y).sum();
        let norm_a: f64 = input.vector_a.iter().map(|&x| x * x).sum::<f64>().sqrt();
        let norm_b: f64 = input.vector_b.iter().map(|&x| x * x).sum::<f64>().sqrt();
        if norm_a == 0.0 || norm_b == 0.0 {
            return Ok(ValueOutput { value: 0.0 });
        }
        Ok(ValueOutput { value: round_2(dot / (norm_a * norm_b)) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates cosine similarity angle match ratio between two vector spaces.",
            "Cosine Similarity = (A · B) / (||A|| * ||B||)",
            "Vector database match standards"
        )
        .with_step("Cosine Similarity", "Dot product / Norm product", format!("Vector dimensions: {}", input.vector_a.len()), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 6. Euclidean Distance Score
// ────────────────────────────────────────────────────────

pub struct EuclideanDistanceScoreFormula;

impl Formula for EuclideanDistanceScoreFormula {
    type Input = VectorsInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "euclidean_distance_score",
            category: "ai_data_science",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["vector", "vector"],
            output_unit: "score",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        if input.vector_a.is_empty() || input.vector_a.len() != input.vector_b.len() {
            return Err(ValidationError::new("vectors must have equal non-zero length"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let sum_sq: f64 = input.vector_a.iter().zip(input.vector_b.iter()).map(|(&x, &y)| (x - y).powi(2)).sum();
        Ok(ValueOutput { value: round_2(sum_sq.sqrt()) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the straight-line Euclidean distance between two data points.",
            "Euclidean Distance = sqrt(∑(x_i - y_i)^2)",
            "KNN clustering distance standards"
        )
        .with_step("Euclidean Distance", "Sqrt of sum of squared differences", format!("Dimensions: {}", input.vector_a.len()), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 7. Manhattan Distance Score
// ────────────────────────────────────────────────────────

pub struct ManhattanDistanceScoreFormula;

impl Formula for ManhattanDistanceScoreFormula {
    type Input = VectorsInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "manhattan_distance_score",
            category: "ai_data_science",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["vector", "vector"],
            output_unit: "score",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        if input.vector_a.is_empty() || input.vector_a.len() != input.vector_b.len() {
            return Err(ValidationError::new("vectors must have equal non-zero length"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let manhattan: f64 = input.vector_a.iter().zip(input.vector_b.iter()).map(|(&x, &y)| (x - y).abs()).sum();
        Ok(ValueOutput { value: round_2(manhattan) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the Manhattan (L1 norm / taxicab) distance between two data points.",
            "Manhattan Distance = ∑|x_i - y_i|",
            "Clustering distance standards"
        )
        .with_step("Manhattan Distance", "Sum of absolute differences", format!("Dimensions: {}", input.vector_a.len()), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 8. TF-IDF Weight
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TfidfInput {
    pub term_frequency: f64,
    pub total_documents: f64,
    pub documents_with_term: f64,
}

pub struct TfIdfWeightFormula;

impl Formula for TfIdfWeightFormula {
    type Input = TfidfInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "tf_idf_weight",
            category: "ai_data_science",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["count", "count", "count"],
            output_unit: "score",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.term_frequency, "term_frequency")?;
        senti_fee_validators::require_greater_than_zero(input.total_documents, "total_documents")?;
        senti_fee_validators::require_greater_than_zero(input.documents_with_term, "documents_with_term")?;
        if input.documents_with_term > input.total_documents {
            return Err(ValidationError::new("documents_with_term cannot exceed total_documents"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // TF-IDF = TF * ln(N / DF)
        let idf = (input.total_documents / input.documents_with_term).ln();
        Ok(ValueOutput { value: round_2(input.term_frequency * idf) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates TF-IDF weight representing document term significance.",
            "TF-IDF = Term Frequency * ln(Total Documents / Documents with Term)",
            "Information retrieval weighting standards"
        )
        .with_step("TF-IDF", "TF * ln(N / DF)", format!("{} * ln({} / {})", input.term_frequency, input.total_documents, input.documents_with_term), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 9. Precision Score
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ConfMatrixInput {
    pub true_positives: f64,
    pub false_positives: f64,
    pub false_negatives: f64,
}

pub struct PrecisionScoreFormula;

impl Formula for PrecisionScoreFormula {
    type Input = ConfMatrixInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "precision_score",
            category: "ai_data_science",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["count", "count", "count"],
            output_unit: "rate",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.true_positives, "true_positives")?;
        senti_fee_validators::require_non_negative(input.false_positives, "false_positives")?;
        let denom = input.true_positives + input.false_positives;
        if denom == 0.0 {
            return Err(ValidationError::new("true_positives + false_positives must be greater than zero"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_rate(input.true_positives / (input.true_positives + input.false_positives)) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates precision classifier success rate.",
            "Precision = TP / (TP + FP)",
            "Classifier evaluation standards"
        )
        .with_step("Precision", "TP / (TP + FP)", format!("{} / ({} + {})", input.true_positives, input.true_positives, input.false_positives), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 10. Recall Score
// ────────────────────────────────────────────────────────

pub struct RecallScoreFormula;

impl Formula for RecallScoreFormula {
    type Input = ConfMatrixInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "recall_score",
            category: "ai_data_science",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["count", "count", "count"],
            output_unit: "rate",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.true_positives, "true_positives")?;
        senti_fee_validators::require_non_negative(input.false_negatives, "false_negatives")?;
        let denom = input.true_positives + input.false_negatives;
        if denom == 0.0 {
            return Err(ValidationError::new("true_positives + false_negatives must be greater than zero"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_rate(input.true_positives / (input.true_positives + input.false_negatives)) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates recall classifier success rate (sensitivity).",
            "Recall = TP / (TP + FN)",
            "Classifier evaluation standards"
        )
        .with_step("Recall", "TP / (TP + FN)", format!("{} / ({} + {})", input.true_positives, input.true_positives, input.false_negatives), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 11. F1 Score Metric
// ────────────────────────────────────────────────────────

pub struct F1ScoreMetricFormula;

impl Formula for F1ScoreMetricFormula {
    type Input = ConfMatrixInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "f1_score_metric",
            category: "ai_data_science",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["count", "count", "count"],
            output_unit: "rate",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.true_positives, "true_positives")?;
        senti_fee_validators::require_non_negative(input.false_positives, "false_positives")?;
        senti_fee_validators::require_non_negative(input.false_negatives, "false_negatives")?;
        let tp = input.true_positives;
        let fp = input.false_positives;
        let fn_val = input.false_negatives;
        if tp + 0.5 * (fp + fn_val) == 0.0 {
            return Err(ValidationError::new("TP + 0.5 * (FP + FN) must be greater than zero"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // F1 = 2 * TP / (2 * TP + FP + FN)
        let numerator = 2.0 * input.true_positives;
        let denominator = 2.0 * input.true_positives + input.false_positives + input.false_negatives;
        Ok(ValueOutput { value: round_rate(numerator / denominator) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates F1 score harmonic mean of precision and recall.",
            "F1 Score = 2 * TP / (2 * TP + FP + FN)",
            "Classifier evaluation standards"
        )
        .with_step("F1 Score", "Harmonic evaluation", format!("2*{} / (2*{} + {} + {})", input.true_positives, input.true_positives, input.false_positives, input.false_negatives), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 12. ROC-AUC Approximation
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RocAucInput {
    pub fpr_coordinates: Vec<f64>, // sorted ascending from 0.0 to 1.0
    pub tpr_coordinates: Vec<f64>,
}

pub struct RocAucApproximationFormula;

impl Formula for RocAucApproximationFormula {
    type Input = RocAucInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "roc_auc_approximation",
            category: "ai_data_science",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["coordinates", "coordinates"],
            output_unit: "rate",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        if input.fpr_coordinates.is_empty() || input.fpr_coordinates.len() != input.tpr_coordinates.len() {
            return Err(ValidationError::new("coordinates list must be equal non-zero length"));
        }
        for (f, t) in input.fpr_coordinates.iter().zip(input.tpr_coordinates.iter()) {
            require_percentage(*f, "fpr")?;
            require_percentage(*t, "tpr")?;
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // Trapezoidal integration rule: AUC = ∑ 0.5 * (FPR_i - FPR_i-1) * (TPR_i + TPR_i-1)
        let mut auc = 0.0;
        for i in 1..input.fpr_coordinates.len() {
            let df = input.fpr_coordinates[i] - input.fpr_coordinates[i - 1];
            let avg_t = 0.5 * (input.tpr_coordinates[i] + input.tpr_coordinates[i - 1]);
            auc += df * avg_t;
        }
        Ok(ValueOutput { value: round_rate(auc) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Approximates area under ROC curve using trapezoidal rule integration.",
            "ROC-AUC ≈ ∑ 0.5 * (FPR_i - FPR_{i-1}) * (TPR_i + TPR_{i-1})",
            "Classifier evaluation standards"
        )
        .with_step("ROC-AUC", "Trapezoidal integration", format!("Coordinate points: {}", input.fpr_coordinates.len()), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 13. Mean Squared Error (MSE)
// ────────────────────────────────────────────────────────

pub struct MeanSquaredErrorFormula;

impl Formula for MeanSquaredErrorFormula {
    type Input = VectorsInput; // vector_a = actual values, vector_b = predicted values
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "mean_squared_error",
            category: "ai_data_science",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["vector", "vector"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        if input.vector_a.is_empty() || input.vector_a.len() != input.vector_b.len() {
            return Err(ValidationError::new("vectors must have equal non-zero length"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let sum_sq: f64 = input.vector_a.iter().zip(input.vector_b.iter()).map(|(&x, &y)| (x - y).powi(2)).sum();
        Ok(ValueOutput { value: round_2(sum_sq / (input.vector_a.len() as f64)) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates Mean Squared Error (MSE) representing regression loss variance.",
            "MSE = 1/n * ∑(actual - predicted)^2",
            "Regression performance standards"
        )
        .with_step("MSE", "1/n * sum of squared error", format!("Count: {}", input.vector_a.len()), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 14. Mean Absolute Error (MAE)
// ────────────────────────────────────────────────────────

pub struct MeanAbsoluteErrorFormula;

impl Formula for MeanAbsoluteErrorFormula {
    type Input = VectorsInput; // vector_a = actual values, vector_b = predicted values
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "mean_absolute_error",
            category: "ai_data_science",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["vector", "vector"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        if input.vector_a.is_empty() || input.vector_a.len() != input.vector_b.len() {
            return Err(ValidationError::new("vectors must have equal non-zero length"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let sum_abs: f64 = input.vector_a.iter().zip(input.vector_b.iter()).map(|(&x, &y)| (x - y).abs()).sum();
        Ok(ValueOutput { value: round_2(sum_abs / (input.vector_a.len() as f64)) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates Mean Absolute Error (MAE) representing regression loss magnitude.",
            "MAE = 1/n * ∑|actual - predicted|",
            "Regression performance standards"
        )
        .with_step("MAE", "1/n * sum of absolute error", format!("Count: {}", input.vector_a.len()), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 15. R-Squared Coefficient (R2)
// ────────────────────────────────────────────────────────

pub struct RSquaredCoefficientFormula;

impl Formula for RSquaredCoefficientFormula {
    type Input = AiStandardInput; // factor_a = ss_residual (sum of squared residuals), factor_b = ss_total (total sum of squares)
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "r_squared_coefficient",
            category: "ai_data_science",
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
        senti_fee_validators::require_non_negative(input.factor_a, "ss_residual")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "ss_total")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(1.0 - (input.factor_a / input.factor_b)) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates R-squared coefficient of determination indicating model variance fit.",
            "R^2 = 1 - (SS_Residual / SS_Total)",
            "Regression performance standards"
        )
        .with_step("R^2", "1 - (SSR / SST)", format!("1 - ({} / {})", input.factor_a, input.factor_b), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 16. Adjusted R-Squared
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AdjR2Input {
    pub r_squared: f64,
    pub sample_size: f64,
    pub predictors_count: f64,
}

pub struct AdjustedRSquaredFormula;

impl Formula for AdjustedRSquaredFormula {
    type Input = AdjR2Input;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "adjusted_r_squared",
            category: "ai_data_science",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["ratio", "count", "count"],
            output_unit: "ratio",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_range(input.r_squared, 0.0, 1.0, "r_squared")?;
        senti_fee_validators::require_greater_than_zero(input.sample_size, "sample_size")?;
        senti_fee_validators::require_non_negative(input.predictors_count, "predictors_count")?;
        if input.predictors_count >= (input.sample_size - 1.0) {
            return Err(ValidationError::new("sample_size must be strictly greater than predictors_count + 1"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // Adj R^2 = 1 - [(1 - R^2) * (n - 1) / (n - p - 1)]
        let term1 = 1.0 - input.r_squared;
        let term2 = (input.sample_size - 1.0) / (input.sample_size - input.predictors_count - 1.0);
        Ok(ValueOutput { value: round_2(1.0 - term1 * term2) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates adjusted R-squared coefficient scaling for predictor count expansions.",
            "Adjusted R^2 = 1 - [(1 - R^2) * (n - 1) / (n - p - 1)]",
            "Regression analysis standards"
        )
        .with_step("Adjusted R^2", "Adjustment calculation", format!("1 - [(1 - {}) * ({} - 1) / ({} - {} - 1)]", input.r_squared, input.sample_size, input.sample_size, input.predictors_count), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 17. Gini Impurity Split
// ────────────────────────────────────────────────────────

pub struct GiniImpuritySplitFormula;

impl Formula for GiniImpuritySplitFormula {
    type Input = ProbabilitiesInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "gini_impurity_split",
            category: "ai_data_science",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rates"],
            output_unit: "ratio",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        if input.probabilities.is_empty() {
            return Err(ValidationError::new("probabilities list cannot be empty"));
        }
        let sum: f64 = input.probabilities.iter().cloned().sum();
        if (sum - 1.0).abs() > 0.01 {
            return Err(ValidationError::new("probabilities must sum to 1.0"));
        }
        for p in &input.probabilities {
            require_percentage(*p, "probability")?;
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // Gini Impurity = 1 - ∑ p(x_i)^2
        let sum_sq: f64 = input.probabilities.iter().map(|&p| p * p).sum();
        Ok(ValueOutput { value: round_2(1.0 - sum_sq) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates Gini Impurity index used for partitioning splits in decision tree classifiers.",
            "Gini Impurity = 1 - ∑ p(x_i)^2",
            "CART decision tree algorithm standards"
        )
        .with_step("Gini Impurity", "1 - sum of squares", format!("Class counts: {}", input.probabilities.len()), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 18. Log Loss Metric
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LogLossInput {
    pub actual_labels: Vec<f64>, // 0.0 or 1.0
    pub predicted_probs: Vec<f64>,
}

pub struct LogLossMetricFormula;

impl Formula for LogLossMetricFormula {
    type Input = LogLossInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "log_loss_metric",
            category: "ai_data_science",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["binary_labels", "rates"],
            output_unit: "score",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        if input.actual_labels.is_empty() || input.actual_labels.len() != input.predicted_probs.len() {
            return Err(ValidationError::new("actual and predicted lists must be equal non-zero length"));
        }
        for (y, p) in input.actual_labels.iter().zip(input.predicted_probs.iter()) {
            if *y != 0.0 && *y != 1.0 {
                return Err(ValidationError::new("actual labels must be 0.0 or 1.0"));
            }
            require_percentage(*p, "predicted_probability")?;
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // LogLoss = -1/n * ∑ [y * ln(p) + (1 - y) * ln(1 - p)]
        let mut total = 0.0;
        let epsilon = 1e-15; // prevent log(0)
        for (y, p) in input.actual_labels.iter().zip(input.predicted_probs.iter()) {
            let p_clipped = p.max(epsilon).min(1.0 - epsilon);
            total += y * p_clipped.ln() + (1.0 - y) * (1.0 - p_clipped).ln();
        }
        let loss = -total / (input.actual_labels.len() as f64);
        Ok(ValueOutput { value: round_2(loss) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates Log Loss (Binary Cross-Entropy) representing model classification probability error.",
            "Log Loss = -1/n * ∑ [y * ln(p) + (1 - y) * ln(1 - p)]",
            "Classifier evaluation standards"
        )
        .with_step("Log Loss", "Cross entropy summation", format!("Sample count: {}", input.actual_labels.len()), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 19. Mean Absolute Percentage Error (MAPE)
// ────────────────────────────────────────────────────────

pub struct MeanAbsolutePercentageErrorFormula;

impl Formula for MeanAbsolutePercentageErrorFormula {
    type Input = VectorsInput; // vector_a = actual values, vector_b = predicted values
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "mean_absolute_percentage_error",
            category: "ai_data_science",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["vector", "vector"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        if input.vector_a.is_empty() || input.vector_a.len() != input.vector_b.len() {
            return Err(ValidationError::new("vectors must have equal non-zero length"));
        }
        for x in &input.vector_a {
            if *x == 0.0 {
                return Err(ValidationError::new("actual value cannot be zero for MAPE calculation"));
            }
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let sum_pct: f64 = input.vector_a.iter().zip(input.vector_b.iter()).map(|(&x, &y)| ((x - y) / x).abs()).sum();
        Ok(ValueOutput { value: round_2((sum_pct / (input.vector_a.len() as f64)) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates Mean Absolute Percentage Error (MAPE) representing forecasting inaccuracy ratio.",
            "MAPE % = 100/n * ∑|(actual - predicted) / actual|",
            "Forecasting evaluation standards"
        )
        .with_step("MAPE %", "Average relative error percentage", format!("Sample count: {}", input.vector_a.len()), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 20. Bias-Variance Tradeoff (Total Error Decomposition)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BiasVarianceInput {
    pub bias: f64,
    pub variance: f64,
    pub irreducible_noise: f64,
}

pub struct BiasVarianceTradeoffFormula;

impl Formula for BiasVarianceTradeoffFormula {
    type Input = BiasVarianceInput;
    type Output = ValueOutput; // Total expected error

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "bias_variance_tradeoff",
            category: "ai_data_science",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["error", "error", "error"],
            output_unit: "error",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.bias, "bias")?;
        senti_fee_validators::require_non_negative(input.variance, "variance")?;
        senti_fee_validators::require_non_negative(input.irreducible_noise, "irreducible_noise")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // Total Expected Error = Bias^2 + Variance + Irreducible_Noise
        let err = input.bias.powi(2) + input.variance + input.irreducible_noise;
        Ok(ValueOutput { value: round_2(err) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Decomposes expected generalisation error into bias squared, variance, and noise.",
            "Total Expected Error = Bias^2 + Variance + Irreducible Noise",
            "Machine learning theoretical frameworks"
        )
        .with_step("Decomposition", "Bias^2 + Var + Noise", format!("{}^2 + {} + {}", input.bias, input.variance, input.irreducible_noise), format!("{}", output.value))
    }
}
