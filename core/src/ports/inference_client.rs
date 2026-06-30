use async_trait::async_trait;
use crate::error::InferenceError;
use crate::self_model::self_description::SelfDescription;
use crate::fee::types::FeeResult;

/// Intent proposal from Python worker
#[derive(Debug, Clone, serde::Deserialize)]
pub struct IntentProposal {
    pub proposed_intent: String,
    pub confidence:      f32,
    pub alternatives:    Vec<IntentAlternative>,
}

#[derive(Debug, Clone, serde::Deserialize)]
pub struct IntentAlternative {
    pub intent:     String,
    pub confidence: f32,
}

/// Domain classification from superpack host
#[derive(Debug, Clone, serde::Deserialize)]
pub struct DomainScore {
    pub domain:     String,
    pub score:      f32,
    pub confidence: f32,
}

/// Structured analysis from RLM worker
/// All fields schema-validated before Ok() is returned
#[derive(Debug, Clone, serde::Deserialize)]
pub struct AnalysisDraft {
    pub decision_draft: String,
    pub justification:  String,
    pub confidence:     f32,      // clamped to [0.0, 1.0]
    pub evidence:       Vec<String>,
    pub model_version:  String,
}

/// LLM narration (text only — never numbers)
#[derive(Debug, Clone, serde::Deserialize)]
pub struct Narration {
    pub text:          String,
    pub model_version: String,
    pub tokens_used:   u32,
}

/// Context summary for thread compression
#[derive(Debug, Clone, serde::Deserialize)]
pub struct ContextSummary {
    pub summary:   String,
    pub key_facts: Vec<String>,
}

#[async_trait]
pub trait InferenceClient: Send + Sync {
    /// Propose intent for ambiguous queries
    /// Rust gate makes the final call — this is advisory
    async fn propose_intent(
        &self,
        query: &str,
        ctx:   &SelfDescription,
    ) -> Result<IntentProposal, InferenceError>;

    /// Classify which domains are relevant
    async fn classify_domains(
        &self,
        query: &str,
    ) -> Result<Vec<DomainScore>, InferenceError>;

    /// Draft structured analysis (schema-validated output)
    async fn draft_analysis(
        &self,
        query:      &str,
        fee_result: Option<&FeeResult>,
        ctx:        &SelfDescription,
    ) -> Result<AnalysisDraft, InferenceError>;

    /// Generate narration (advisory only, FEE numbers pre-injected)
    async fn narrate(
        &self,
        query:       &str,
        fee_result:  Option<&FeeResult>,
        analysis:    Option<&AnalysisDraft>,
        ctx:         &SelfDescription,
    ) -> Result<Narration, InferenceError>;

    /// Compress thread context
    async fn compress_context(
        &self,
        messages:        &[String],
        current_summary: &str,
    ) -> Result<ContextSummary, InferenceError>;

    /// Store and retrieve semantic memories via Qdrant
    async fn store_semantic(
        &self,
        user_hash: &str,
        query:     &str,
        response:  &str,
        intent:    &str,
    ) -> Result<(), InferenceError>;

    async fn retrieve_semantic(
        &self,
        user_hash: &str,
        query:     &str,
        top_k:     usize,
    ) -> Result<Vec<crate::ports::memory_store::SemanticMemory>, InferenceError>;
}
