use async_trait::async_trait;
use senti_core::ports::inference_client::{
    InferenceClient, IntentProposal, DomainScore, AnalysisDraft, Narration, ContextSummary
};
use senti_core::ports::memory_store::SemanticMemory;
use senti_core::self_model::self_description::SelfDescription;
use senti_core::fee::types::FeeResult;
use senti_core::error::InferenceError;

pub struct StubInferenceClient;

#[async_trait]
impl InferenceClient for StubInferenceClient {
    async fn propose_intent(
        &self,
        _query: &str,
        _ctx:   &SelfDescription,
    ) -> Result<IntentProposal, InferenceError> {
        Ok(IntentProposal {
            proposed_intent: "GeneralQuery".to_string(),
            confidence: 1.0,
            alternatives: vec![],
        })
    }

    async fn classify_domains(
        &self,
        _query: &str,
    ) -> Result<Vec<DomainScore>, InferenceError> {
        Ok(vec![])
    }

    async fn draft_analysis(
        &self,
        _query:      &str,
        _fee_result: Option<&FeeResult>,
        _ctx:        &SelfDescription,
    ) -> Result<AnalysisDraft, InferenceError> {
        Ok(AnalysisDraft {
            decision_draft: "Draft".to_string(),
            justification: "Stub justification".to_string(),
            confidence: 1.0,
            evidence: vec![],
            model_version: "stub-v1".to_string(),
        })
    }

    async fn narrate(
        &self,
        _query:       &str,
        _fee_result:  Option<&FeeResult>,
        _analysis:    Option<&AnalysisDraft>,
        _ctx:         &SelfDescription,
    ) -> Result<Narration, InferenceError> {
        Ok(Narration {
            text: "Stub narration".to_string(),
            model_version: "stub-v1".to_string(),
            tokens_used: 10,
            challenge: None,
        })
    }

    async fn compress_context(
        &self,
        _messages:        &[String],
        _current_summary: &str,
    ) -> Result<ContextSummary, InferenceError> {
        Ok(ContextSummary {
            summary: "Stub summary".to_string(),
            key_facts: vec![],
        })
    }

    async fn store_semantic(
        &self,
        _user_hash: &str,
        _query:     &str,
        _response:  &str,
        _intent:    &str,
    ) -> Result<(), InferenceError> {
        Ok(())
    }

    async fn retrieve_semantic(
        &self,
        _user_hash: &str,
        _query:     &str,
        _top_k:     usize,
    ) -> Result<Vec<SemanticMemory>, InferenceError> {
        Ok(vec![])
    }

    async fn complete(
        &self,
        _system_prompt: &str,
        _user_message:  &str,
    ) -> Result<String, InferenceError> {
        Ok("Stub completion".to_string())
    }
}
