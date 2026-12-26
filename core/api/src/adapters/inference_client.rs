use async_trait::async_trait;
use reqwest::Client;
use std::time::Duration;
use senti_core::ports::inference_client::{
    InferenceClient, IntentProposal, DomainScore,
    AnalysisDraft, Narration, ContextSummary, IntentAlternative, ChallengeVerdict,
};
use senti_core::ports::memory_store::SemanticMemory;
use senti_core::error::InferenceError;
use senti_core::self_model::self_description::SelfDescription;
use senti_core::fee::types::FeeResult;
use serde::{Deserialize, Serialize};
use crate::fault_tolerance::circuit_breaker::CircuitBreaker;
use crate::fault_tolerance::retry;
use crate::observability::metrics::{ML_CALLS, ML_DURATION, AI_TOKENS_TOTAL};

/// Timeouts per worker
const EMBEDDING_TIMEOUT_SECS:u64 = 5;
const INTENT_TIMEOUT_SECS:   u64 = 8;
const SUMMARY_TIMEOUT_SECS:  u64 = 15;
const SUPERPACK_TIMEOUT_SECS:u64 = 3;

/// Real fix: the backend->llm_worker HTTP timeouts for the generative
/// paths (LLM chat/completion and the RLM domain models) were hardcoded
/// at 30s. That's the right ceiling for GPU inference, but on a CPU-only
/// dev box a 7B model generating a full answer routinely runs past 30s,
/// so every real agent call timed out here (three retries, then a 500) -
/// even though the llm_worker itself completed the generation and
/// returned 200. Now env-configurable: default stays 30 for GPU/prod,
/// raise via LLM_HTTP_TIMEOUT_SECS / RLM_HTTP_TIMEOUT_SECS for CPU dev.
/// Non-generative workers (embedding/intent/summary/superpack) keep
/// their tight fixed timeouts - they don't run open-ended generation.
fn llm_timeout_secs() -> u64 {
    std::env::var("LLM_HTTP_TIMEOUT_SECS").ok().and_then(|v| v.parse().ok()).unwrap_or(30)
}
fn rlm_timeout_secs() -> u64 {
    std::env::var("RLM_HTTP_TIMEOUT_SECS").ok().and_then(|v| v.parse().ok()).unwrap_or(30)
}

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
    // Real AI Audit Trail (task #307) - durable, queryable per-call log,
    // distinct from decision_log.rs (governance decisions) and the
    // Prometheus counters above (aggregate-only, no per-call row).
    // Optional: `None` when constructed without a pool (e.g. a unit
    // test building this client in isolation) - logging degrades to a
    // no-op rather than requiring every caller to provide a pool.
    pg: Option<sqlx::PgPool>,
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
        Self::new_with_pool(llm_url, embedding_url, rlm_url, intent_url, summary_url, superpacks_url, None)
    }

    pub fn new_with_pool(
        llm_url:       &str,
        embedding_url: &str,
        rlm_url:       &str,
        intent_url:    &str,
        summary_url:   &str,
        superpacks_url:&str,
        pg:            Option<sqlx::PgPool>,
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
            pg,
        }
    }

    pub fn from_env() -> Self {
        Self::from_env_with_pool(None)
    }

    pub fn from_env_with_pool(pg: Option<sqlx::PgPool>) -> Self {
        Self::new_with_pool(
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
            pg,
        )
    }

    /// Real, fire-and-forget durable audit write - never blocks or fails
    /// the inference call itself over an audit-log write failing.
    /// `latency_ms` (real gap closed alongside drift detection) was
    /// computed at every call site already (ML_DURATION's `started.elapsed()`)
    /// but never persisted per-row - only ever available in Prometheus's
    /// aggregate histogram, not queryable per-call.
    fn log_inference(&self, worker: &'static str, model_version: &str, tokens_used: i64, status: &'static str, latency_ms: i64) {
        let Some(pg) = self.pg.clone() else { return };
        let model_version = model_version.to_string();
        tokio::spawn(async move {
            let _ = sqlx::query(
                "INSERT INTO ai_inference_log (worker, model_version, tokens_used, status, latency_ms) VALUES ($1, $2, $3, $4, $5)",
            )
            .bind(worker)
            .bind(&model_version)
            .bind(tokens_used as i32)
            .bind(status)
            .bind(latency_ms as i32)
            .execute(&pg)
            .await;
        });
    }

    /// Real shadow-deployment call (MLOps audit gap closed): when
    /// SHADOW_LLM_WORKER_URL is set, fires the SAME request at a
    /// candidate backend asynchronously, after the real response has
    /// already been returned to the caller - never blocks, never affects
    /// what the user sees, best-effort (a shadow-call failure is itself
    /// a real, logged data point, not swallowed silently). Lets a
    /// candidate checkpoint (e.g. a new Shujaa SFT/DPO stage served on a
    /// second llm_worker instance) be evaluated against real production
    /// traffic before ever being promoted.
    fn shadow_evaluate(&self, worker: &'static str, primary_model_version: &str, primary_tokens_used: i64, primary_latency_ms: i64, system_prompt: String, user_message: String) {
        let Some(pg) = self.pg.clone() else { return };
        let Ok(shadow_url) = std::env::var("SHADOW_LLM_WORKER_URL") else { return };
        let client = self.client.clone();
        let primary_model_version = primary_model_version.to_string();

        tokio::spawn(async move {
            use sha2::{Sha256, Digest};
            let mut hasher = Sha256::new();
            hasher.update(system_prompt.as_bytes());
            hasher.update(user_message.as_bytes());
            let prompt_hash = format!("{:x}", hasher.finalize());

            let req = CompletionRequestBody {
                system_prompt: &system_prompt,
                user_message:  &user_message,
                max_tokens:    1024,
                temperature:   0.2,
            };

            let started = std::time::Instant::now();
            let result = client
                .post(format!("{}/complete", shadow_url))
                .json(&req)
                .timeout(Duration::from_secs(llm_timeout_secs()))
                .send()
                .await;
            let shadow_latency_ms = started.elapsed().as_millis() as i32;

            let (shadow_model_version, shadow_tokens_used, shadow_status) = match result {
                Ok(resp) if resp.status().is_success() => {
                    match resp.json::<CompletionResponseBody>().await {
                        Ok(body) => (Some(body.model_version), Some(body.tokens_used as i32), "ok"),
                        Err(_) => (None, None, "error"),
                    }
                }
                Ok(_) => (None, None, "error"),
                Err(e) if e.is_timeout() => (None, None, "timeout"),
                Err(_) => (None, None, "error"),
            };

            let _ = sqlx::query(
                "INSERT INTO shadow_evaluations
                     (worker, primary_model_version, shadow_model_version, primary_latency_ms, shadow_latency_ms,
                      primary_tokens_used, shadow_tokens_used, prompt_hash, shadow_status)
                 VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
            )
            .bind(worker)
            .bind(&primary_model_version)
            .bind(&shadow_model_version)
            .bind(primary_latency_ms as i32)
            .bind(shadow_latency_ms)
            .bind(primary_tokens_used as i32)
            .bind(shadow_tokens_used)
            .bind(&prompt_hash)
            .bind(shadow_status)
            .execute(&pg)
            .await;
        });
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
    /// Fact-Handle Protocol: the FEE figures as handles bound to the rule version that produced them. When present,
    /// llm_worker shows the model only each handle's id/label/rule (never the value), asks it for a template that cites
    /// <fN>, and fills the values in with the deterministic renderer.
    #[serde(skip_serializing_if = "Option::is_none")]
    fhp:              Option<FhpFacts>,
}

#[derive(Deserialize)]
struct LlmResponse {
    narration:     String,
    model_version: String,
    tokens_used:   u32,
    /// "rendered" / "fallback:<why>" / "refused:<code>" when the fact-handle path ran; absent otherwise.
    #[serde(default)]
    fhp_status:    Option<String>,
    /// R-5 Agent Challenge Loop verdict (llm_worker challenge_bridge.py); absent from older workers.
    #[serde(default)]
    challenge:     Option<ChallengeVerdict>,
}

/// One FEE figure as a fact handle (the worker builds the full FactHandle from the shared rule files).
#[derive(Serialize, Clone)]
struct FhpHandleIn {
    id:        String,
    label:     String,
    unit:      String,
    value:     f64,
    mandatory: bool,
}

/// What llm_worker needs to bind, check and render a FEE result's figures.
#[derive(Serialize, Clone)]
struct FhpFacts {
    handles:       Vec<FhpHandleIn>,
    rule_version:  String,
    question_date: String,
    jurisdiction:  String,
    formula_id:    String,
    lang:          String,
    #[serde(skip_serializing_if = "Option::is_none")]
    channel:       Option<String>,
}

#[derive(Serialize)]
struct FhpRenderRequest<'a> {
    query: &'a str,
    fhp:   FhpFacts,
}

#[derive(Deserialize)]
struct FhpRenderResponse {
    text:   String,
    status: String,
}

/// The figures an answer to this intent is not complete without (rendered even if the model leaves them out, and the
/// only ones an SMS carries). Labels are the ones fee::engine gives its calculation rows.
fn headline_labels(intent: &str) -> &'static [&'static str] {
    match intent {
        "CheckTaxPaye"        => &["PAYE", "Take-home pay"],
        "CheckTaxTot"         => &["TOT"],
        "CheckTaxVat"         => &["VAT"],
        "CheckTaxNssf"        => &["Employee NSSF"],
        "CheckTaxSha"         => &["SHIF"],
        "CheckTaxHousingLevy" => &["Housing Levy"],
        "CalculateLoanEmi"    => &["Monthly EMI"],
        "BuildBudget"         => &["Remaining"],
        "CalculatePar"        => &["PAR"],
        "CashRunway"          => &["P50 runway"],
        _                     => &[],
    }
}

/// The FEE result as fact handles, or None when it cannot be bound (incomplete, no rule version, no figures).
fn fhp_facts(fee: &FeeResult, query: &str, channel: Option<&str>) -> Option<FhpFacts> {
    if !fee.is_complete || fee.calculations.is_empty() {
        return None;
    }
    let rule_version = fee.rule_version.clone()?;
    let question_date = fee.as_of.clone()?;
    let heads = headline_labels(&fee.intent);
    let mut handles: Vec<FhpHandleIn> = fee.calculations.iter().enumerate().map(|(i, c)| FhpHandleIn {
        id:        format!("f{}", i + 1),
        label:     c.label.clone(),
        unit:      c.unit.clone(),
        value:     c.value,
        mandatory: heads.contains(&c.label.as_str()),
    }).collect();
    if !handles.iter().any(|h| h.mandatory) {
        handles[0].mandatory = true;
    }
    Some(FhpFacts {
        handles,
        rule_version,
        question_date,
        jurisdiction: "kenya".to_string(),
        formula_id:   fee.formula_used.clone(),
        lang:         senti_core::brain::intent::language::detect(query),
        channel:      channel.map(str::to_string),
    })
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
    model_version: String,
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

        // senti_ml_duration_ms's buckets are milliseconds (100.0, 500.0, ...) - measured
        // manually rather than via Histogram::start_timer(), which records seconds and would
        // silently mismatch the metric's declared unit.
        let started = std::time::Instant::now();
        let result = self.post_with_timeout::<_, IntentResponse>(
            &format!("{}/classify", self.intent_url),
            &req,
            Duration::from_secs(INTENT_TIMEOUT_SECS),
        ).await;
        ML_DURATION.with_label_values(&["intent_worker"]).observe(started.elapsed().as_millis() as f64);
        ML_CALLS.with_label_values(&["intent_worker", if result.is_ok() { "ok" } else { "error" }]).inc();
        let resp = result?;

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

            let started = std::time::Instant::now();
            let call_result = self.post_with_timeout::<_, SuperpackResponse>(
                &format!("{}/classify", self.superpacks_url),
                &req,
                Duration::from_secs(SUPERPACK_TIMEOUT_SECS),
            ).await;
            ML_DURATION.with_label_values(&["superpacks"]).observe(started.elapsed().as_millis() as f64);
            ML_CALLS.with_label_values(&["superpacks", if call_result.is_ok() { "ok" } else { "error" }]).inc();

            match call_result {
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
        let started = std::time::Instant::now();
        let result = retry::with_backoff(
            || self.post_with_timeout::<_, RlmResponse>(&url, &req, Duration::from_secs(rlm_timeout_secs())),
            3,
            Duration::from_millis(300),
        ).await;
        ML_DURATION.with_label_values(&["rlm_worker"]).observe(started.elapsed().as_millis() as f64);
        ML_CALLS.with_label_values(&["rlm_worker", if result.is_ok() { "ok" } else { "error" }]).inc();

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
            fhp:              fee_result.and_then(|f| fhp_facts(f, query, None)),
        };

        if self.llm_breaker.is_open().await {
            return Err(InferenceError::WorkerUnavailable { worker: self.llm_url.clone() });
        }

        let url = format!("{}/narrate", self.llm_url);
        let started = std::time::Instant::now();
        let result = retry::with_backoff(
            || self.post_with_timeout::<_, LlmResponse>(&url, &req, Duration::from_secs(llm_timeout_secs())),
            3,
            Duration::from_millis(300),
        ).await;
        ML_DURATION.with_label_values(&["llm_worker"]).observe(started.elapsed().as_millis() as f64);
        ML_CALLS.with_label_values(&["llm_worker", if result.is_ok() { "ok" } else { "error" }]).inc();

        match &result {
            Ok(_)  => self.llm_breaker.record_success().await,
            Err(_) => self.llm_breaker.record_failure().await,
        }

        let resp = result?;

        // Real AI Cost Tracker (Phase 2, infra roadmap) - see metrics.rs's AI_TOKENS_TOTAL
        // doc comment for why this tracks token volume, not a fabricated $ figure.
        AI_TOKENS_TOTAL.with_label_values(&[&resp.model_version]).inc_by(resp.tokens_used as f64);
        // Real AI Audit Trail (task #307) - durable per-call row alongside the aggregate counter above.
        self.log_inference("llm_worker", &resp.model_version, resp.tokens_used as i64, "ok", started.elapsed().as_millis() as i64);
        if let Some(status) = &resp.fhp_status {
            tracing::info!(fhp_status = %status, "narration went through the fact-handle renderer");
        }
        if let Some(v) = &resp.challenge {
            tracing::info!(challenge_status = %v.status, challenge_run = ?v.run_id, "agent challenge verdict");
        }

        Ok(Narration {
            text:          resp.narration,
            model_version: resp.model_version,
            tokens_used:   resp.tokens_used,
            challenge:     resp.challenge,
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

        let started = std::time::Instant::now();
        let result = self.post_with_timeout::<_, SummaryResponse>(
            &format!("{}/compress", self.summary_url),
            &req,
            Duration::from_secs(SUMMARY_TIMEOUT_SECS),
        ).await;
        ML_DURATION.with_label_values(&["summary_worker"]).observe(started.elapsed().as_millis() as f64);
        ML_CALLS.with_label_values(&["summary_worker", if result.is_ok() { "ok" } else { "error" }]).inc();
        let resp = result?;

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
        let started = std::time::Instant::now();
        let result = retry::with_backoff(
            || self.post_with_timeout::<_, EmbeddingStoreResponse>(&url, &req, Duration::from_secs(EMBEDDING_TIMEOUT_SECS)),
            3,
            Duration::from_millis(300),
        ).await;
        ML_DURATION.with_label_values(&["embedding_worker"]).observe(started.elapsed().as_millis() as f64);
        ML_CALLS.with_label_values(&["embedding_worker", if result.is_ok() { "ok" } else { "error" }]).inc();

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
        let started = std::time::Instant::now();
        let result = retry::with_backoff(
            || self.post_with_timeout::<_, EmbeddingSearchResponse>(&url, &req, Duration::from_secs(EMBEDDING_TIMEOUT_SECS)),
            3,
            Duration::from_millis(300),
        ).await;
        ML_DURATION.with_label_values(&["embedding_worker"]).observe(started.elapsed().as_millis() as f64);
        ML_CALLS.with_label_values(&["embedding_worker", if result.is_ok() { "ok" } else { "error" }]).inc();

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
    async fn render_facts(
        &self,
        query:      &str,
        fee_result: &FeeResult,
        channel:    &str,
    ) -> Result<String, InferenceError> {
        let fhp = fhp_facts(fee_result, query, Some(channel)).ok_or_else(|| InferenceError::InvalidResponse(
            "FEE result has no figures bound to a rule version".to_string()))?;
        if self.llm_breaker.is_open().await {
            return Err(InferenceError::WorkerUnavailable { worker: self.llm_url.clone() });
        }
        // No language model on this path: a fixed template per language, filled by the renderer.
        let url = format!("{}/fhp/render", self.llm_url);
        let resp: FhpRenderResponse = self
            .post_with_timeout(&url, &FhpRenderRequest { query, fhp }, Duration::from_secs(10))
            .await?;
        if resp.status != "rendered" {
            return Err(InferenceError::InvalidResponse(format!("fact-handle render {}: {}", resp.status, resp.text)));
        }
        Ok(resp.text)
    }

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
        let started = std::time::Instant::now();
        let result = retry::with_backoff(
            || self.post_with_timeout::<_, CompletionResponseBody>(&url, &req, Duration::from_secs(llm_timeout_secs())),
            3,
            Duration::from_millis(300),
        ).await;
        ML_DURATION.with_label_values(&["llm_worker"]).observe(started.elapsed().as_millis() as f64);
        ML_CALLS.with_label_values(&["llm_worker", if result.is_ok() { "ok" } else { "error" }]).inc();

        match &result {
            Ok(_)  => self.llm_breaker.record_success().await,
            Err(_) => self.llm_breaker.record_failure().await,
        }

        let resp = result?;
        // Real gap fixed alongside the cost tracker: model_version/tokens_used were
        // previously fetched from the worker response and silently discarded
        // (#[allow(dead_code)] on both fields) - now actually used.
        AI_TOKENS_TOTAL.with_label_values(&[&resp.model_version]).inc_by(resp.tokens_used as f64);
        let latency_ms = started.elapsed().as_millis() as i64;
        self.log_inference("llm_worker", &resp.model_version, resp.tokens_used as i64, "ok", latency_ms);
        self.shadow_evaluate("llm_worker", &resp.model_version, resp.tokens_used as i64, latency_ms, system_prompt.to_string(), user_message.to_string());
        Ok(resp.text)
    }
}
