use axum::{Json, extract::State};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use std::sync::Arc;
use senti_core::self_model::{
    meta_state::{MetaState, ExecutionContext},
    operating_mode::OperatingMode,
};
use senti_core::brain::pipeline;
use crate::{AppState, error::AppError};
use crate::auth::extractor::AuthUser;
use crate::auth::mode_guard;
use crate::adapters::{
    PostgresRedisMemoryStore,
    PostgresAuditSink,
};

#[derive(Debug, Deserialize)]
pub struct QueryRequest {
    pub query:     String,
    pub thread_id: Option<Uuid>,  // user_hash now from JWT, not request body
}

#[derive(Debug, Serialize)]
pub struct QueryResponse {
    pub request_id:    Uuid,
    pub response:      String,
    pub response_type: String,
    pub fee_used:      bool,
    pub language:      String,
    pub latency_ms:    u64,
}

pub async fn process_personal(
    State(state): State<AppState>,
    auth:         AuthUser,             // ← from JWT, not request body
    Json(req):    Json<QueryRequest>,
) -> Result<Json<QueryResponse>, AppError> {
    // Mode guard: anyone can use personal endpoints
    mode_guard::check_mode_access(&auth.tier, "personal")?;
    run_pipeline(state, req, auth, OperatingMode::Personal).await
}

pub async fn process_business(
    State(state): State<AppState>,
    auth:         AuthUser,
    Json(req):    Json<QueryRequest>,
) -> Result<Json<QueryResponse>, AppError> {
    // Mode guard: business + institutional only
    mode_guard::check_mode_access(&auth.tier, "business")?;
    run_pipeline(state, req, auth, OperatingMode::Business).await
}

pub async fn process_institutional(
    State(state): State<AppState>,
    auth:         AuthUser,
    Json(req):    Json<QueryRequest>,
) -> Result<Json<QueryResponse>, AppError> {
    // Mode guard: institutional only
    mode_guard::check_mode_access(&auth.tier, "institutional")?;
    run_pipeline(state, req, auth, OperatingMode::Institutional).await
}

async fn run_pipeline(
    state: AppState,
    req:   QueryRequest,
    auth:  AuthUser,
    mode:  OperatingMode,
) -> Result<Json<QueryResponse>, AppError> {
    let request_id = Uuid::new_v4();
    let start      = std::time::Instant::now();
    let user_hash  = auth.user_hash.clone();   // from verified JWT

    tracing::info!(
        request_id = %request_id,
        user       = %format!("{}...", &user_hash[..8]),
        mode       = mode.as_str(),
        "Query received"
    );

    // Build context (backend I/O)
    let ctx = crate::context_loader::load_context(
        &user_hash,
        auth.tenant_id.as_deref(),
        req.thread_id,
        mode.clone(),
        &state,
    ).await?;

    // Build MetaState (core — pure computation)
    let meta = MetaState::from_context(ctx)
        .map_err(AppError::Core)?;

    // Instantiate adapters
    let memory = PostgresRedisMemoryStore {
        pg:    state.pg.clone(),
        redis: Arc::clone(&state.redis),
    };
    let audit     = PostgresAuditSink { pg: state.pg.clone() };
    let inference = state.inference.as_ref();

    // Run pipeline
    let result = pipeline::process(
        request_id,
        &user_hash,
        &req.query,
        &meta,
        &memory,
        inference,
        &audit,
        &state.pg,
        state.redis.as_ref(),
    ).await.map_err(AppError::Core)?;

    // Async memory write (non-blocking)
    {
        let mem_write = PostgresRedisMemoryStore {
            pg:    state.pg.clone(),
            redis: Arc::clone(&state.redis),
        };
        let uh       = user_hash.clone();
        let q        = req.query.clone();
        let intent   = result.response.confidence.sources
            .first().cloned().unwrap_or_default();
        let fee_copy = result.exec_state.fee_result.clone();

        tokio::spawn(async move {
            senti_core::memory::manager::write_after_query(
                &uh, &q, &intent, fee_copy.as_ref(), &mem_write
            ).await;
        });
    }

    let response_text = result.response.fact_section
        .as_ref()
        .map(|f| f.summary.clone())
        .or(result.response.explanation.clone())
        .unwrap_or_default();

    let fee_used      = result.response.confidence.fee_used;
    let response_type = format!("{:?}", result.response.response_type);
    let latency_ms    = start.elapsed().as_millis() as u64;

    // Publish query event to Kafka (non-blocking)
    {
        use crate::kafka::publishers;
        let kafka     = Arc::clone(&state.kafka);
        let uid       = user_hash.clone();
        let rid       = request_id;
        let m         = mode.as_str().to_string();
        let q         = req.query.clone();
        let i         = result.response.confidence.sources.first().cloned().unwrap_or_default();
        let fee_flag  = fee_used;
        let formula   = result.exec_state.fee_result
            .as_ref().map(|f| f.formula_used.clone());
        let lat       = latency_ms;
        let rt        = response_type.clone();
        let tid       = auth.tenant_id.clone();

        tokio::spawn(async move {
            publishers::publish_query(
                &kafka, rid, &uid,
                tid.as_deref(), &m, &q, &i,
                "en", fee_flag,
                formula.as_deref(), lat, &rt,
            ).await;
        });
    }

    tracing::info!(
        request_id = %request_id,
        latency_ms, fee_used,
        "Response sent"
    );

    Ok(Json(QueryResponse {
        request_id,
        response:      response_text,
        response_type,
        fee_used,
        language:      "en".to_string(),  // from intent classifier in Phase 6
        latency_ms,
    }))
}

#[derive(Deserialize)]
pub struct FeedbackRequest {
    pub request_id:  Uuid,
    pub score:       i8,       // -1, 0, +1
    pub correction:  Option<String>,
    pub domain:      Option<String>,
}

pub async fn submit_feedback(
    State(state): State<AppState>,
    auth:         AuthUser,
    Json(req):    Json<FeedbackRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    use crate::kafka::{publishers, events::FeedbackType};

    let ft = match req.score {
        1    => FeedbackType::ThumbsUp,
        -1   => FeedbackType::ThumbsDown,
        _    => FeedbackType::Correction,
    };

    publishers::publish_feedback(
        &state.kafka,
        req.request_id,
        &auth.user_hash,
        ft,
        "unknown",
        req.score,
        req.correction.as_deref(),
        req.domain.as_deref().unwrap_or("general"),
    ).await;

    Ok(Json(serde_json::json!({"received": true})))
}