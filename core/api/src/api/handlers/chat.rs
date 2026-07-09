use axum::{Json, extract::{State, Path}}; // touched to invalidate cache
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};
use crate::{AppState, error::AppError};
use crate::auth::extractor::AuthUser;
use crate::api::ws::hub::{self, WsMessage};

const COMPRESSION_TRIGGER_MSGS: i64 = 20;
const COMPRESSION_TRIGGER_CHARS: usize = 8_000;

// ── TYPES ────────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct CreateThreadRequest {
    pub title:       Option<String>,
    pub thread_type: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ThreadSummary {
    pub thread_id:     Uuid,
    pub title:         Option<String>,
    pub thread_type:   String,
    pub status:        String,
    pub message_count: i64,
    pub last_active_at:DateTime<Utc>,
    pub created_at:    DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct ThreadDetail {
    pub thread_id:       Uuid,
    pub title:           Option<String>,
    pub thread_type:     String,
    pub status:          String,
    pub context_summary: Option<String>,
    pub messages:        Vec<MessageResponse>,
    pub last_active_at:  DateTime<Utc>,
    pub created_at:      DateTime<Utc>,
}

#[derive(Debug, Serialize, Clone)]
pub struct MessageResponse {
    pub message_id:     Uuid,
    pub role:           String,
    pub content:        String,
    pub intent:         Option<String>,
    pub fee_used:       bool,
    pub latency_ms:     Option<i32>,
    pub created_at:     DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct SendMessageRequest {
    pub content:   String,
    pub thread_id: Option<Uuid>,  // if None, create new thread
}

#[derive(Debug, Serialize)]
pub struct SendMessageResponse {
    pub message_id:    Uuid,
    pub thread_id:     Uuid,
    pub response:      String,
    pub fee_used:      bool,
    pub response_type: String,
    pub latency_ms:    u64,
    // Track 2 Wave 3.19: Trust & Explainability Layer first slice.
    pub trust_assessment: senti_core::brain::explainability::TrustAssessment,
}

// ── THREAD ENDPOINTS ─────────────────────────────────────────

pub async fn create_thread(
    State(state): State<AppState>,
    auth:         AuthUser,
    Json(req):    Json<CreateThreadRequest>,
) -> Result<Json<ThreadSummary>, AppError> {
    let thread_type = req.thread_type.as_deref().unwrap_or("chat");
    let title       = req.title.as_deref();

    let row = sqlx::query!(
        r#"INSERT INTO threads (user_hash, tenant_id, thread_type, title)
           VALUES ($1, $2, $3, $4)
           RETURNING thread_id, thread_type, status, title, last_active_at, created_at"#,
        auth.user_hash,
        auth.tenant_id,
        thread_type,
        title,
    )
    .fetch_one(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(Json(ThreadSummary {
        thread_id:     row.thread_id,
        title:         row.title,
        thread_type:   row.thread_type,
        status:        row.status,
        message_count: 0,
        last_active_at:row.last_active_at,
        created_at:    row.created_at,
    }))
}

pub async fn list_threads(
    State(state): State<AppState>,
    auth:         AuthUser,
) -> Result<Json<Vec<ThreadSummary>>, AppError> {
    let rows = sqlx::query!(
        r#"SELECT t.thread_id, t.title, t.thread_type, t.status,
                  t.last_active_at, t.created_at,
                  COUNT(m.message_id) AS message_count
           FROM threads t
           LEFT JOIN messages m ON m.thread_id = t.thread_id
           WHERE t.user_hash = $1 AND t.status = 'active'
           GROUP BY t.thread_id
           ORDER BY t.last_active_at DESC
           LIMIT 50"#,
        auth.user_hash,
    )
    .fetch_all(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    let threads = rows.into_iter().map(|r| ThreadSummary {
        thread_id:      r.thread_id,
        title:          r.title,
        thread_type:    r.thread_type,
        status:         r.status,
        message_count:  r.message_count.unwrap_or(0),
        last_active_at: r.last_active_at,
        created_at:     r.created_at,
    }).collect();

    Ok(Json(threads))
}

pub async fn get_thread(
    State(state): State<AppState>,
    auth:         AuthUser,
    Path(thread_id): Path<Uuid>,
) -> Result<Json<ThreadDetail>, AppError> {
    // Verify ownership
    let thread = sqlx::query!(
        r#"SELECT thread_id, title, thread_type, status, context_summary,
                  last_active_at, created_at
           FROM threads
           WHERE thread_id = $1 AND user_hash = $2"#,
        thread_id,
        auth.user_hash,
    )
    .fetch_optional(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?
    .ok_or_else(|| AppError::NotFound("Thread not found".to_string()))?;

    let messages = sqlx::query!(
        r#"SELECT message_id, role, content, intent,
                  COALESCE((structured_json->>'fee_used')::BOOLEAN, FALSE) AS fee_used,
                  latency_ms, created_at
           FROM messages
           WHERE thread_id = $1
           ORDER BY created_at ASC
           LIMIT 100"#,
        thread_id,
    )
    .fetch_all(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    let msg_list = messages.into_iter().map(|m| MessageResponse {
        message_id: m.message_id,
        role:       m.role,
        content:    m.content,
        intent:     m.intent,
        fee_used:   m.fee_used.unwrap_or(false),
        latency_ms: m.latency_ms,
        created_at: m.created_at,
    }).collect();

    Ok(Json(ThreadDetail {
        thread_id:       thread.thread_id,
        title:           thread.title,
        thread_type:     thread.thread_type,
        status:          thread.status,
        context_summary: thread.context_summary,
        messages:        msg_list,
        last_active_at:  thread.last_active_at,
        created_at:      thread.created_at,
    }))
}

pub async fn archive_thread(
    State(state): State<AppState>,
    auth:         AuthUser,
    Path(thread_id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, AppError> {
    let rows = sqlx::query!(
        "UPDATE threads SET status = 'archived' \
         WHERE thread_id = $1 AND user_hash = $2",
        thread_id,
        auth.user_hash,
    )
    .execute(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    if rows.rows_affected() == 0 {
        return Err(AppError::NotFound("Thread not found".to_string()));
    }

    hub::remove_thread(&thread_id);
    Ok(Json(serde_json::json!({"archived": true})))
}

// ── CHAT MESSAGE (wraps pipeline) ────────────────────────────

pub async fn send_message(
    State(state): State<AppState>,
    auth:         AuthUser,
    Json(req):    Json<SendMessageRequest>,
) -> Result<Json<SendMessageResponse>, AppError> {
    use std::sync::Arc;
    use senti_core::self_model::{meta_state::MetaState, operating_mode::OperatingMode};
    use senti_core::brain::pipeline;
    use crate::adapters::{PostgresRedisMemoryStore, PostgresAuditSink};

    let start = std::time::Instant::now();

    // Get or create thread
    let thread_id = match req.thread_id {
        Some(id) => {
            // Verify ownership
            sqlx::query_scalar!(
                "SELECT thread_id FROM threads WHERE thread_id = $1 AND user_hash = $2",
                id, auth.user_hash,
            )
            .fetch_optional(&state.pg)
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?
            .ok_or_else(|| AppError::NotFound("Thread not found".to_string()))?
        }
        None => {
            // Auto-create thread
            let title = req.content.chars().take(50).collect::<String>();
            sqlx::query_scalar!(
                r#"INSERT INTO threads (user_hash, tenant_id, title)
                   VALUES ($1, $2, $3)
                   RETURNING thread_id"#,
                auth.user_hash, auth.tenant_id, title,
            )
            .fetch_one(&state.pg)
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?
        }
    };

    // Store user message
    let _user_msg_id = sqlx::query_scalar!(
        r#"INSERT INTO messages (thread_id, role, content)
           VALUES ($1, 'user', $2)
           RETURNING message_id"#,
        thread_id, req.content,
    )
    .fetch_one(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    // Determine mode from user tier
    let mode = match auth.tier {
        senti_core::self_model::meta_state::UserTier::Personal      => OperatingMode::Personal,
        senti_core::self_model::meta_state::UserTier::Business      => OperatingMode::Business,
        senti_core::self_model::meta_state::UserTier::Institutional => OperatingMode::Institutional,
    };

    // Load context
    let ctx = crate::context_loader::load_context(
        &auth.user_hash,
        auth.tenant_id.as_deref(),
        Some(thread_id),
        mode,
        &state,
    ).await?;

    let meta    = MetaState::from_context(ctx).map_err(AppError::Core)?;
    let memory  = PostgresRedisMemoryStore {
        pg: state.pg.clone(), redis: Arc::clone(&state.redis)
    };
    let audit   = PostgresAuditSink { pg: state.pg.clone() };

    // Run pipeline
    let request_id = uuid::Uuid::new_v4();
    let result = pipeline::process(
        request_id,
        &auth.user_hash,
        &req.content,
        &meta,
        &memory,
        state.inference.as_ref(),
        &audit,
        &state.pg,
        state.redis.as_ref(),
    ).await.map_err(AppError::Core)?;

    let response_text = result.response.fact_section
        .as_ref().map(|f| f.summary.clone())
        .or(result.response.explanation.clone())
        .unwrap_or_default();

    let fee_used      = result.response.confidence.fee_used;
    let response_type = format!("{:?}", result.response.response_type);
    let intent_used   = result.response.confidence.sources
        .first().cloned().unwrap_or_default();
    let latency_ms    = start.elapsed().as_millis() as u64;

    // Store assistant response
    let asst_msg_id = sqlx::query_scalar!(
        r#"INSERT INTO messages
           (thread_id, role, content, intent, latency_ms, structured_json)
           VALUES ($1, 'assistant', $2, $3, $4, $5)
           RETURNING message_id"#,
        thread_id,
        response_text,
        intent_used,
        latency_ms as i32,
        serde_json::json!({"fee_used": fee_used, "response_type": response_type}),
    )
    .fetch_one(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    // Update thread
    let _ = sqlx::query!(
        "UPDATE threads SET last_active_at = NOW() WHERE thread_id = $1",
        thread_id,
    ).execute(&state.pg).await;

    // Broadcast to WebSocket clients
    hub::publish(thread_id, WsMessage {
        event:     "message".to_string(),
        thread_id,
        payload:   serde_json::json!({
            "message_id":    asst_msg_id,
            "role":          "assistant",
            "content":       response_text.clone(),
            "fee_used":      fee_used,
            "response_type": response_type.clone(),
            "latency_ms":    latency_ms,
        }),
    });

    // Memory write (non-blocking)
    {
        let mem2 = PostgresRedisMemoryStore {
            pg: state.pg.clone(), redis: Arc::clone(&state.redis)
        };
        let uh        = auth.user_hash.clone();
        let q         = req.content.clone();
        let intent    = intent_used.clone();
        let fee_copy  = result.exec_state.fee_result.clone();
        tokio::spawn(async move {
            senti_core::memory::manager::write_after_query(
                &uh, &q, &intent, fee_copy.as_ref(), &mem2
            ).await;
        });
    }

    // Compression trigger (non-blocking)
    maybe_compress_thread(thread_id, &auth.user_hash, state.clone()).await;

    let trust_assessment = senti_core::brain::explainability::assess(&result.response.confidence);

    Ok(Json(SendMessageResponse {
        message_id:    asst_msg_id,
        thread_id,
        response:      response_text,
        fee_used,
        response_type,
        latency_ms,
        trust_assessment,
    }))
}

// ── CONTEXT COMPRESSION ───────────────────────────────────────

async fn maybe_compress_thread(
    thread_id: Uuid,
    user_hash: &str,
    state:     AppState,
) {
    let _uh = user_hash.to_string();
    tokio::spawn(async move {
        // Count messages
        let count: i64 = sqlx::query_scalar!(
            "SELECT COUNT(*) FROM messages WHERE thread_id = $1",
            thread_id,
        )
        .fetch_one(&state.pg)
        .await
        .unwrap_or(Some(0))
        .unwrap_or(0);

        if count < COMPRESSION_TRIGGER_MSGS { return; }

        // Get recent messages for compression
        let msgs = sqlx::query!(
            r#"SELECT role, content FROM messages
               WHERE thread_id = $1
               ORDER BY created_at ASC"#,
            thread_id,
        )
        .fetch_all(&state.pg)
        .await
        .unwrap_or_default();

        let msg_strings: Vec<String> = msgs.iter()
            .map(|m| format!("{}: {}", m.role.to_uppercase(), m.content))
            .collect();

        let total_chars: usize = msg_strings.iter().map(|s| s.len()).sum();
        if total_chars < COMPRESSION_TRIGGER_CHARS { return; }

        // Get existing summary
        let current_summary: String = sqlx::query_scalar!(
            "SELECT COALESCE(context_summary, '') FROM threads WHERE thread_id = $1",
            thread_id,
        )
        .fetch_one(&state.pg)
        .await
        .unwrap_or(Some(String::new()))
        .unwrap_or_default();

        // Call summary worker
        match state.inference.compress_context(&msg_strings, &current_summary).await {
            Ok(summary) => {
                let _ = sqlx::query!(
                    r#"UPDATE threads
                       SET context_summary = $1, summary_version = summary_version + 1
                       WHERE thread_id = $2"#,
                    summary.summary,
                    thread_id,
                )
                .execute(&state.pg)
                .await;

                tracing::info!(
                    thread = %thread_id,
                    "Thread context compressed ({} messages)",
                    count
                );
            }
            Err(e) => {
                tracing::warn!(thread = %thread_id, "Compression failed: {}", e);
            }
        }
    });
}
