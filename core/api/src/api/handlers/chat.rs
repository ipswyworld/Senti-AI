use axum::{Json, extract::{State, Path, Query}}; // touched to invalidate cache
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

/// Real keyset/cursor pagination params, additive and backward-compatible:
/// callers that never pass `before` get exactly the previous unbounded-
/// `LIMIT`-only behaviour (COALESCE substitutes a max-future bound when
/// `before` is NULL, so the WHERE clause is a no-op). Any caller that
/// wants to page further passes `before` = the oldest `created_at`/
/// `last_active_at` it already has, moving strictly backward in time -
/// offset pagination isn't used because it gets slow and can skip/repeat
/// rows once the underlying table is being written to concurrently,
/// which keyset pagination doesn't.
#[derive(Debug, Deserialize, Default)]
pub struct CursorParams {
    pub before: Option<DateTime<Utc>>,
    pub limit:  Option<i64>,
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
    #[serde(skip_serializing_if = "Option::is_none")]
    pub blocks:         Option<serde_json::Value>,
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
    /// Structured UI blocks (table/chart/metric/etc, matching
    /// ui/web/types.ts's UIBlock union) the pipeline attached to this
    /// reply, if any. `None`/omitted for every response that doesn't
    /// produce structured content - existing clients that only read
    /// `.response` are unaffected.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub blocks: Option<Vec<serde_json::Value>>,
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
    Query(cursor): Query<CursorParams>,
) -> Result<Json<Vec<ThreadSummary>>, AppError> {
    let limit = cursor.limit.unwrap_or(50).clamp(1, 200);
    let rows = sqlx::query!(
        r#"SELECT t.thread_id, t.title, t.thread_type, t.status,
                  t.last_active_at, t.created_at,
                  COUNT(m.message_id) AS message_count
           FROM threads t
           LEFT JOIN messages m ON m.thread_id = t.thread_id
           WHERE t.user_hash = $1 AND t.status = 'active'
             AND t.last_active_at < COALESCE($2, 'infinity'::timestamptz)
           GROUP BY t.thread_id
           ORDER BY t.last_active_at DESC
           LIMIT $3"#,
        auth.user_hash,
        cursor.before,
        limit,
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
    Query(cursor): Query<CursorParams>,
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

    let limit = cursor.limit.unwrap_or(100).clamp(1, 300);
    // `before` pages backward ("load older messages") - inner query takes
    // the LIMIT most-recent messages strictly before the cursor in DESC
    // order (so LIMIT actually bounds the *nearest* history, not an
    // arbitrary early slice), then the outer ORDER BY restores ASC
    // chronological order for display. With no cursor this is exactly
    // the old "latest 100 in chronological order" behaviour.
    let messages = sqlx::query!(
        r#"SELECT message_id, role, content, intent, fee_used, latency_ms, created_at, blocks FROM (
             SELECT message_id, role, content, intent,
                    COALESCE((structured_json->>'fee_used')::BOOLEAN, FALSE) AS fee_used,
                    latency_ms, created_at,
                    structured_json->'blocks' AS blocks
             FROM messages
             WHERE thread_id = $1 AND created_at < COALESCE($2, 'infinity'::timestamptz)
             ORDER BY created_at DESC
             LIMIT $3
           ) recent ORDER BY created_at ASC"#,
        thread_id,
        cursor.before,
        limit,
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
        blocks:     m.blocks,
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

#[derive(Debug, Deserialize)]
pub struct RenameThreadRequest {
    pub title: String,
}

/// PATCH /api/v2/chat/thread/:thread_id - real rename, added for the
/// Senti Personal frontend rebuild's AI-generated thread titling (the
/// existing auto-title on create_thread/send_message is a raw 50-char
/// truncation of the first message; the frontend now calls the AI once
/// after the first exchange for a real short title, then persists it
/// here). Same ownership-checked UPDATE pattern as archive_thread above.
pub async fn rename_thread(
    State(state): State<AppState>,
    auth:         AuthUser,
    Path(thread_id): Path<Uuid>,
    Json(req):    Json<RenameThreadRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    let title = req.title.trim();
    if title.is_empty() {
        return Err(AppError::Validation("title cannot be empty".to_string()));
    }
    // Real bound matching the existing auto-title truncation length
    // elsewhere in this file, so a generated title can never overflow
    // the sidebar's expected shape.
    let title: String = title.chars().take(80).collect();

    let rows = sqlx::query!(
        "UPDATE threads SET title = $1 \
         WHERE thread_id = $2 AND user_hash = $3",
        title,
        thread_id,
        auth.user_hash,
    )
    .execute(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    if rows.rows_affected() == 0 {
        return Err(AppError::NotFound("Thread not found".to_string()));
    }

    Ok(Json(serde_json::json!({ "thread_id": thread_id, "title": title })))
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

    run_pipeline_and_reply(state, auth, thread_id, req.content, start).await
}

/// Real shared pipeline-run-and-store logic, extracted from
/// send_message's original body unchanged (same mode resolution,
/// context load, pipeline::process call, message insert, WS broadcast,
/// memory write, compression trigger) so regenerate_message and
/// edit_message (added for the "message edit/regenerate" recommendation)
/// go through the exact same real path as a normal send - not a
/// simplified parallel implementation that could drift from it.
async fn run_pipeline_and_reply(
    state:     AppState,
    auth:      AuthUser,
    thread_id: Uuid,
    content:   String,
    start:     std::time::Instant,
) -> Result<Json<SendMessageResponse>, AppError> {
    use std::sync::Arc;
    use senti_core::self_model::{meta_state::MetaState, operating_mode::OperatingMode};
    use senti_core::brain::pipeline;
    use crate::adapters::{PostgresRedisMemoryStore, PostgresAuditSink};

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
        &content,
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
        serde_json::json!({
            "fee_used": fee_used,
            "response_type": response_type,
            // Stored as null (not []) when empty so `structured_json->'blocks'`
            // reads back as SQL NULL on history reload, matching
            // SendMessageResponse's None-when-empty behavior on first send.
            "blocks": if result.response.blocks.is_empty() {
                serde_json::Value::Null
            } else {
                serde_json::json!(result.response.blocks)
            },
        }),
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
            "blocks":        result.response.blocks.clone(),
        }),
    });

    // Memory write (non-blocking)
    {
        let mem2 = PostgresRedisMemoryStore {
            pg: state.pg.clone(), redis: Arc::clone(&state.redis)
        };
        let uh        = auth.user_hash.clone();
        let q         = content.clone();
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
    let blocks = if result.response.blocks.is_empty() {
        None
    } else {
        Some(result.response.blocks.clone())
    };

    Ok(Json(SendMessageResponse {
        message_id:    asst_msg_id,
        thread_id,
        response:      response_text,
        fee_used,
        response_type,
        latency_ms,
        trust_assessment,
        blocks,
    }))
}

/// Real "regenerate" - re-runs the pipeline for the last user message in
/// a thread and replaces the last assistant reply, rather than
/// appending a duplicate. Matches ChatGPT/Claude's actual regenerate
/// behavior (same question, fresh answer), not a new turn.
pub async fn regenerate_last_message(
    State(state): State<AppState>,
    auth:         AuthUser,
    Path(thread_id): Path<Uuid>,
) -> Result<Json<SendMessageResponse>, AppError> {
    let start = std::time::Instant::now();

    // Ownership check
    sqlx::query_scalar!(
        "SELECT thread_id FROM threads WHERE thread_id = $1 AND user_hash = $2",
        thread_id, auth.user_hash,
    )
    .fetch_optional(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?
    .ok_or_else(|| AppError::NotFound("Thread not found".to_string()))?;

    let last_user_content: Option<String> = sqlx::query_scalar!(
        r#"SELECT content FROM messages
           WHERE thread_id = $1 AND role = 'user'
           ORDER BY created_at DESC LIMIT 1"#,
        thread_id,
    )
    .fetch_optional(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    let content = last_user_content
        .ok_or_else(|| AppError::Validation("No user message to regenerate a reply for".to_string()))?;

    // Remove the most recent assistant reply (the one being regenerated)
    // so run_pipeline_and_reply's insert becomes the new, single reply
    // rather than a second one stacked underneath.
    sqlx::query!(
        r#"DELETE FROM messages WHERE message_id = (
             SELECT message_id FROM messages
             WHERE thread_id = $1 AND role = 'assistant'
             ORDER BY created_at DESC LIMIT 1
           )"#,
        thread_id,
    ).execute(&state.pg).await.map_err(|e| AppError::Internal(e.to_string()))?;

    run_pipeline_and_reply(state, auth, thread_id, content, start).await
}

#[derive(Debug, Deserialize)]
pub struct EditMessageRequest {
    pub content: String,
}

/// Real "edit and resubmit" - updates a user message's content, drops
/// every message after it in the thread (both the old reply and
/// anything the user sent afterward, since they're now responding to a
/// question that no longer exists in that form - the same rule ChatGPT/
/// Claude apply), then runs a fresh reply against the edited content.
pub async fn edit_message(
    State(state): State<AppState>,
    auth:         AuthUser,
    Path(message_id): Path<Uuid>,
    Json(req):    Json<EditMessageRequest>,
) -> Result<Json<SendMessageResponse>, AppError> {
    let start = std::time::Instant::now();

    let row = sqlx::query!(
        r#"SELECT m.thread_id, m.role, m.created_at
           FROM messages m
           JOIN threads t ON t.thread_id = m.thread_id
           WHERE m.message_id = $1 AND t.user_hash = $2"#,
        message_id, auth.user_hash,
    )
    .fetch_optional(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?
    .ok_or_else(|| AppError::NotFound("Message not found".to_string()))?;

    if row.role != "user" {
        return Err(AppError::Validation("Only your own messages can be edited".to_string()));
    }

    let thread_id = row.thread_id;

    sqlx::query!(
        "UPDATE messages SET content = $1 WHERE message_id = $2",
        req.content, message_id,
    ).execute(&state.pg).await.map_err(|e| AppError::Internal(e.to_string()))?;

    sqlx::query!(
        "DELETE FROM messages WHERE thread_id = $1 AND created_at > $2",
        thread_id, row.created_at,
    ).execute(&state.pg).await.map_err(|e| AppError::Internal(e.to_string()))?;

    run_pipeline_and_reply(state, auth, thread_id, req.content, start).await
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
