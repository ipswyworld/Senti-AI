use async_trait::async_trait;
use reqwest::Client;
use std::time::Duration;
use senti_core::ports::inference_client::{
    InferenceClient, IntentProposal, DomainScore,
    AnalysisDraft, Narration, ContextSummary, IntentAlternative,
};
use senti_core::ports::memory_store::SemanticMemory;
use senti_core::error::InferenceError;
use senti_core::self_model::self_description::SelfDescription;
use senti_core::fee::types::FeeResult;
use serde::{Deserialize, Serialize};
use crate::fault_tolerance::circuit_breaker::CircuitBreaker;
use crate::fault_tolerance::retry;

/// Timeouts per worker
const LLM_TIMEOUT_SECS:      u64 = 30;
const EMBEDDING_TIMEOUT_SECS:u64 = 5;
const RLM_TIMEOUT_SECS:      u64 = 30;
const INTENT_TIMEOUT_SECS:   u64 = 8;
const SUMMARY_TIMEOUT_SECS:  u64 = 15;
const SUPERPACK_TIMEOUT_SECS:u64 = 3;

pub struct HttpInferenceClient {
    pub llm_url:       String,
    pub embedding_url: String,
    pub rlm_url:       String,
    pub intent_url:    String,
    pub summary_url:   String,
    pub superpacks_url:String,
    client:            Client,
    // Track 1 Phase 2.12: these breakers/retry helper
    // (core/api/src/fault_tolerance/{circuit_breaker,retry}.rs) existed
    // fully implemented but were never called from anywhere in the
    // codebase — confirmed via a repo-wide search before this change.
    // Wired in here as Rust-side defense-in-depth alongside llm_worker.py's
    // own Python-side breaker (Phase 2.11): if the Python breaker's state
    // and this one ever disagree (e.g. network partition hides Ollama's
    // real state from one side), we still fail fast on the Rust side
    // rather than piling up timeouts against a worker we already know is
    // unhealthy.
    llm_breaker:       CircuitBreaker,
    embedding_breaker: CircuitBreaker,
    rlm_breaker:       CircuitBreaker,
}

impl HttpInferenceClient {
    pub fn new(
        llm_url:       &str,
        embedding_url: &str,
        rlm_url:       &str,
        intent_url:    &str,
        summary_url:   &str,
        superpacks_url:&str,
    ) -> Self {
        let client = Client::builder()
            .pool_max_idle_per_host(10)
            .build()
            .expect("Failed to build HTTP client");

        Self {
            llm_url:        llm_url.to_string(),
            embedding_url:  embedding_url.to_string(),
            rlm_url:        rlm_url.to_string(),
            intent_url:     intent_url.to_string(),
            summary_url:    summary_url.to_string(),
            superpacks_url: superpacks_url.to_string(),
            client,
            llm_breaker:       CircuitBreaker::llm_worker(),
            embedding_breaker: CircuitBreaker::embedding_worker(),
            rlm_breaker:       CircuitBreaker::rlm_worker(),
        }
    }

    pub fn from_env() -> Self {
        Self::new(
            &std::env::var("LLM_WORKER_URL")
                .unwrap_or_else(|_| "http://localhost:8100".to_string()),
            &std::env::var("EMBEDDING_WORKER_URL")
                .unwrap_or_else(|_| "http://localhost:8101".to_string()),
            &std::env::var("RLM_WORKER_URL")
                .unwrap_or_else(|_| "http://localhost:8102".to_string()),
            &std::env::var("INTENT_WORKER_URL")
                .unwrap_or_else(|_| "http://localhost:8103".to_string()),
            &std::env::var("SUMMARY_WORKER_URL")
                .unwrap_or_else(|_| "http://localhost:8104".to_string()),
            &std::env::var("SUPERPACKS_URL")
                .unwrap_or_else(|_| "http://localhost:8200".to_string()),
        )
    }

    async fn post_with_timeout<Req, Resp>(
        &self,
        url:     &str,
        payload: &Req,
        timeout: Duration,
    ) -> Result<Resp, InferenceError>
    where
        Req:  Serialize,
        Resp: for<'de> Deserialize<'de>,
    {
        let response = self.client
            .post(url)
            .json(payload)
            .timeout(timeout)
            .send()
            .await
            .map_err(|e: reqwest::Error| {
                if e.is_timeout() {
                    InferenceError::Timeout { ms: timeout.as_millis() as u64 }
                } else {
                    InferenceError::WorkerUnavailable { worker: url.to_string() }
                }
            })?;

        if !response.status().is_success() {
            let status = response.status().as_u16();
            let body   = response.text().await.unwrap_or_else(|_| String::new());
            return Err(InferenceError::InvalidResponse(
                format!("HTTP {} from {}: {}", status, url, &body[..body.len().min(200)])
            ));
        }

        response.json::<Resp>().await.map_err(|e: reqwest::Error| {
            InferenceError::SchemaValidation {
                field:  "response".to_string(),
                reason: e.to_string(),
            }
        })
    }
}

// ── Request types (mirroring Python contracts) ─────────────────

#[derive(Serialize)]
struct LlmRequest<'a> {
    query:            &'a str,
    context:          &'a str,
    fee_results:      Option<String>,
    self_description: Option<String>,
    max_tokens:       u32,
}

#[derive(Deserialize)]
struct LlmResponse {
    narration:     String,
    model_version: String,
    tokens_used:   u32,
}

// Layer 10: mirrors llm_worker.py's new CompletionRequest/CompletionResponse
// (contracts.py) — the generic agent-execution completion pair, sibling to
// LlmRequest/LlmResponse's narration-only pair above.
#[derive(Serialize)]
struct CompletionRequestBody<'a> {
    system_prompt: &'a str,
    user_message:  &'a str,
    max_tokens:    u32,
    temperature:   f32,
}

#[derive(Deserialize)]
struct CompletionResponseBody {
    text:          String,
    #[allow(dead_code)]
    model_version: String,
    #[allow(dead_code)]
    tokens_used:   u32,
}

#[derive(Serialize)]
struct EmbeddingRequest<'a> {
    text:      &'a str,
    operation: &'a str,
    user_hash: &'a str,
    intent:    Option<&'a str>,
    response:  Option<&'a str>,
    top_k:     usize,
}

#[derive(Deserialize)]
struct EmbeddingStoreResponse {
    stored: bool,
}

#[derive(Deserialize)]
struct EmbeddingSearchResponse {
    results: Vec<SemanticResultRaw>,
}

#[derive(Deserialize)]
struct SemanticResultRaw {
    query:     String,
    response:  String,
    intent:    String,
    score:     f32,
    timestamp: String,
}

#[derive(Serialize)]
struct RlmRequest<'a> {
    query:   &'a str,
    domain:  &'a str,
    context: &'a str,
}

#[derive(Deserialize)]
struct RlmResponse {
    decision_draft: String,
    justification:  String,
    confidence:     f32,
    evidence:       Vec<String>,
    model_version:  String,
}

#[derive(Serialize)]
struct IntentRequest<'a> {
    query:        &'a str,
    context_hint: &'a str,
}

#[derive(Deserialize)]
struct IntentResponse {
    proposed_intent: String,
    confidence:      f32,
    alternatives:    Vec<IntentAlt>,
}

#[derive(Deserialize)]
struct IntentAlt {
    intent:     String,
    confidence: f32,
}

#[derive(Serialize)]
struct SummaryRequest<'a> {
    messages:        &'a [String],
    current_summary: &'a str,
}

#[derive(Deserialize)]
struct SummaryResponse {
    updated_summary: String,
    key_facts:       Vec<String>,
}

#[derive(Serialize)]
struct SuperpackRequest<'a> {
    query:  &'a str,
    domain: &'a str,
}

#[derive(Deserialize)]
struct SuperpackResponse {
    domain:     String,
    score:      f32,
    confidence: f32,
}

// ── InferenceClient implementation ─────────────────────────────

#[async_trait]
impl InferenceClient for HttpInferenceClient {

    async fn propose_intent(
        &self,
        query: &str,
        ctx:   &SelfDescription,
    ) -> Result<IntentProposal, InferenceError> {
        let req = IntentRequest {
            query,
            context_hint: &ctx.mode,
        };

        let resp: IntentResponse = self.post_with_timeout(
            &format!("{}/classify", self.intent_url),
            &req,
            Duration::from_secs(INTENT_TIMEOUT_SECS),
        ).await?;

        // Clamp confidence
        let confidence = resp.confidence.clamp(0.0, 1.0);

        let alternatives = resp.alternatives.into_iter()
            .map(|a| IntentAlternative {
                intent:     a.intent,
                confidence: a.confidence.clamp(0.0, 1.0),
            })
            .collect();

        Ok(IntentProposal {
            proposed_intent: resp.proposed_intent,
            confidence,
            alternatives,
        })
    }

    async fn classify_domains(
        &self,
        query: &str,
    ) -> Result<Vec<DomainScore>, InferenceError> {
        let domains = [
            "tax", "credit", "risk", "law", "markets",
            "planning", "banking", "accounting",
        ];

        let mut scores = Vec::new();
        for domain in &domains {
            let req = SuperpackRequest { query, domain };

            match self.post_with_timeout::<_, SuperpackResponse>(
                &format!("{}/classify", self.superpacks_url),
                &req,
                Duration::from_secs(SUPERPACK_TIMEOUT_SECS),
            ).await {
                Ok(resp) => scores.push(DomainScore {
                    domain:     resp.domain,
                    score:      resp.score.clamp(0.0, 1.0),
                    confidence: resp.confidence.clamp(0.0, 1.0),
                }),
                Err(e) => {
                    tracing::warn!("Domain {} classification failed: {}", domain, e);
                    // Skip failed domains — not fatal
                }
            }
        }

        // Sort by score descending. Scores are clamped into [0,1] above so
        // NaN shouldn't occur, but fall back to `Equal` rather than panic
        // if a worker ever returns a malformed value.
        scores.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap_or(std::cmp::Ordering::Equal));
        Ok(scores)
    }

    async fn draft_analysis(
        &self,
        query:      &str,
        fee_result: Option<&FeeResult>,
        ctx:        &SelfDescription,
    ) -> Result<AnalysisDraft, InferenceError> {
        let domain = ctx.enabled_domains.first()
            .map(|s| s.as_str())
            .unwrap_or("planning");

        let fee_context = fee_result
            .and_then(|f| f.answer.as_ref())
            .map(|a| a.as_str())
            .unwrap_or("");

        let req = RlmRequest {
            query,
            domain,
            context: fee_context,
        };

        if self.rlm_breaker.is_open().await {
            return Err(InferenceError::WorkerUnavailable { worker: self.rlm_url.clone() });
        }

        let url = format!("{}/analyze", self.rlm_url);
        let result = retry::with_backoff(
            || self.post_with_timeout::<_, RlmResponse>(&url, &req, Duration::from_secs(RLM_TIMEOUT_SECS)),
            3,
            Duration::from_millis(300),
        ).await;

        match &result {
            Ok(_)  => self.rlm_breaker.record_success().await,
            Err(_) => self.rlm_breaker.record_failure().await,
        }

        let resp = result?;

        // Schema validation — Rust enforces what Python contracts declared
        if resp.decision_draft.trim().is_empty() {
            return Err(InferenceError::SchemaValidation {
                field:  "decision_draft".to_string(),
                reason: "Empty from RLM worker".to_string(),
            });
        }
        if resp.confidence < 0.0 || resp.confidence > 1.0 {
            return Err(InferenceError::SchemaValidation {
                field:  "confidence".to_string(),
                reason: format!("{} out of [0,1]", resp.confidence),
            });
        }

        Ok(AnalysisDraft {
            decision_draft: resp.decision_draft,
            justification:  resp.justification,
            confidence:     resp.confidence.clamp(0.0, 1.0),
            evidence:       resp.evidence.into_iter().take(5).collect(),
            model_version:  resp.model_version,
        })
    }

    async fn narrate(
        &self,
        query:     &str,
        fee_result:Option<&FeeResult>,
        analysis:  Option<&AnalysisDraft>,
        ctx:       &SelfDescription,
    ) -> Result<Narration, InferenceError> {
        // FEE results injected as pre-computed truth
        let fee_text = fee_result.and_then(|f| f.answer.as_ref())
            .map(|a| a.clone());

        // Include analysis if available
        let full_context = match analysis {
            Some(a) => format!(
                "{}\n\nAnalysis: {}",
                ctx.to_prompt_context(),
                a.decision_draft
            ),
            None => ctx.to_prompt_context(),
        };

        let req = LlmRequest {
            query,
            context:          &full_context,
            fee_results:      fee_text,
            self_description: Some(ctx.to_prompt_context()),
            max_tokens:       512,
        };

        if self.llm_breaker.is_open().await {
            return Err(InferenceError::WorkerUnavailable { worker: self.llm_url.clone() });
        }

        let url = format!("{}/narrate", self.llm_url);
        let result = retry::with_backoff(
            || self.post_with_timeout::<_, LlmResponse>(&url, &req, Duration::from_secs(LLM_TIMEOUT_SECS)),
            3,
            Duration::from_millis(300),
        ).await;

        match &result {
            Ok(_)  => self.llm_breaker.record_success().await,
            Err(_) => self.llm_breaker.record_failure().await,
        }

        let resp = result?;

        Ok(Narration {
            text:          resp.narration,
            model_version: resp.model_version,
            tokens_used:   resp.tokens_used,
        })
    }

    async fn compress_context(
        &self,
        messages:        &[String],
        current_summary: &str,
    ) -> Result<ContextSummary, InferenceError> {
        let req = SummaryRequest {
            messages,
            current_summary,
        };

        let resp: SummaryResponse = self.post_with_timeout(
            &format!("{}/compress", self.summary_url),
            &req,
            Duration::from_secs(SUMMARY_TIMEOUT_SECS),
        ).await?;

        Ok(ContextSummary {
            summary:   resp.updated_summary,
            key_facts: resp.key_facts,
        })
    }

    async fn store_semantic(
        &self,
        user_hash: &str,
        query:     &str,
        response:  &str,
        intent:    &str,
    ) -> Result<(), InferenceError> {
        let req = EmbeddingRequest {
            text:      query,
            operation: "store",
            user_hash,
            intent:    Some(intent),
            response:  Some(response),
            top_k:     3,
        };

        if self.embedding_breaker.is_open().await {
            return Err(InferenceError::WorkerUnavailable { worker: self.embedding_url.clone() });
        }

        let url = format!("{}/embed", self.embedding_url);
        let result = retry::with_backoff(
            || self.post_with_timeout::<_, EmbeddingStoreResponse>(&url, &req, Duration::from_secs(EMBEDDING_TIMEOUT_SECS)),
            3,
            Duration::from_millis(300),
        ).await;

        match &result {
            Ok(_)  => self.embedding_breaker.record_success().await,
            Err(_) => self.embedding_breaker.record_failure().await,
        }
        result?;

        Ok(())
    }

    async fn retrieve_semantic(
        &self,
        user_hash: &str,
        query:     &str,
        top_k:     usize,
    ) -> Result<Vec<SemanticMemory>, InferenceError> {
        let req = EmbeddingRequest {
            text:      query,
            operation: "search",
            user_hash,
            intent:    None,
            response:  None,
            top_k,
        };

        if self.embedding_breaker.is_open().await {
            return Err(InferenceError::WorkerUnavailable { worker: self.embedding_url.clone() });
        }

        let url = format!("{}/embed", self.embedding_url);
        let result = retry::with_backoff(
            || self.post_with_timeout::<_, EmbeddingSearchResponse>(&url, &req, Duration::from_secs(EMBEDDING_TIMEOUT_SECS)),
            3,
            Duration::from_millis(300),
        ).await;

        match &result {
            Ok(_)  => self.embedding_breaker.record_success().await,
            Err(_) => self.embedding_breaker.record_failure().await,
        }
        let resp = result?;

        let results = resp.results.into_iter()
            .map(|r| {
                let parsed_time = chrono::DateTime::parse_from_rfc3339(&r.timestamp)
                    .map(|dt| dt.with_timezone(&chrono::Utc))
                    .unwrap_or_else(|_| senti_chronos::Chronos.utc_now());

                SemanticMemory {
                    query:     r.query,
                    response:  r.response,
                    intent:    r.intent,
                    score:     r.score,
                    timestamp: parsed_time,
                }
            })
            .collect();

        Ok(results)
    }

    /// Layer 10: real agent execution completion — same
    /// llm_breaker/retry infra `narrate` already uses (same real
    /// backend behind both), just a caller-supplied system prompt
    /// instead of the hardcoded narration persona, and hitting
    /// llm_worker's new /complete endpoint instead of /narrate.
    async fn complete(
        &self,
        system_prompt: &str,
        user_message:  &str,
    ) -> Result<String, InferenceError> {
        let req = CompletionRequestBody {
            system_prompt,
            user_message,
            max_tokens:  1024,
            temperature: 0.2,
        };

        if self.llm_breaker.is_open().await {
            return Err(InferenceError::WorkerUnavailable { worker: self.llm_url.clone() });
        }

        let url = format!("{}/complete", self.llm_url);
        let result = retry::with_backoff(
            || self.post_with_timeout::<_, CompletionResponseBody>(&url, &req, Duration::from_secs(LLM_TIMEOUT_SECS)),
            3,
            Duration::from_millis(300),
        ).await;

        match &result {
            Ok(_)  => self.llm_breaker.record_success().await,
            Err(_) => self.llm_breaker.record_failure().await,
        }

        let resp = result?;
        Ok(resp.text)
    }
}
