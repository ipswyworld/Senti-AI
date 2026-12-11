use async_trait::async_trait;
use crate::error::InferenceError;
use crate::self_model::self_description::SelfDescription;
use fee::types::FeeResult;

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
    /// R-5 Agent Challenge Loop verdict on the FEE figures, when the worker ran it (llm_worker challenge_bridge.py).
    #[serde(default)]
    pub challenge:     Option<ChallengeVerdict>,
}

/// What the specialist agents concluded about a FEE result. Agents never change a figure: they either let it
/// stand (possibly with caveats) or, with a confident dispute, make the answer a refusal.
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct ChallengeVerdict {
    /// "agreed" | "caveats" | "challenged" | "shadow" | "not_applicable" | "skipped:<why>" | "error"
    #[serde(default)]
    pub status:  String,
    /// Claim-log run id (replays read the recorded claims under it).
    #[serde(default)]
    pub run_id:  Option<String>,
    /// "<agent>: <reason>" for each confident dispute (only when challenged). Figure-free text.
    #[serde(default)]
    pub reasons: Vec<String>,
    /// "<agent>: <caveat>" for each advisory caveat. Figure-free text.
    #[serde(default)]
    pub caveats: Vec<String>,
}

impl ChallengeVerdict {
    /// True when the figures must not be shown.
    pub fn is_challenged(&self) -> bool {
        self.status == "challenged"
    }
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

    /// Fact-Handle Protocol: render a FEE result's headline figures for a channel ("sms", "ussd") with a fixed
    /// template and the deterministic renderer, with no language model in between. The text fits the channel's
    /// limit or this returns an error; callers must not fall back to truncating figures. Implementors without a
    /// renderer keep the default, which reports it as unavailable.
    async fn render_facts(
        &self,
        _query:      &str,
        _fee_result: &FeeResult,
        _channel:    &str,
    ) -> Result<String, InferenceError> {
        Err(InferenceError::WorkerUnavailable { worker: "fact-handle renderer".to_string() })
    }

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

    /// Layer 10: generic completion for real agent execution. Every
    /// other method on this trait is scoped to one fixed purpose
    /// (narration wraps pre-computed FEE numbers, intent/domain
    /// classification are advisory-only) - none of them let a caller
    /// supply an arbitrary system prompt, which is exactly what running
    /// one of the 404 real agent definitions needs (each carries its
    /// own real, agent-specific system prompt, resolved by
    /// senti_agent_registry::PromptResolver). Added here rather than as
    /// a parallel trait so both the real backend
    /// (HttpInferenceClient -> llm_worker's new /complete endpoint) and
    /// the offline stub (StubInferenceClient) stay the two, and only
    /// two, real implementors of "how Senti talks to an LLM."
    async fn complete(
        &self,
        system_prompt: &str,
        user_message:  &str,
    ) -> Result<String, InferenceError>;
}
