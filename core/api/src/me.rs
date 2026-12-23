// core/api/src/me.rs
//
// Real, personal-tier self-service endpoints for the Settings surface
// (Profile/Personalization/Memory/Security/Notifications) requested for
// the apps/web/personal redesign. Every endpoint here wraps already-real
// backend infrastructure that had no HTTP surface yet - no new tables,
// no fabricated data:
//   - Memory:    senti_core::ports::memory_store::MemoryStore trait,
//                PostgresRedisMemoryStore (adapters/memory_store.rs),
//                real user_memory.core_facts, already used internally by
//                chat.rs/query.rs's pipeline but never exposed to the
//                user themselves.
//   - Sessions:  real user_sessions table (already used by admin::
//                list_sessions/force_logout) - this is the same table,
//                scoped to the caller's own user_hash instead of admin-wide.
//   - Notifications: real notification_prefs table (channel_type +
//                event_type + enabled), already read by
//                notification_center.rs's dispatch logic, never had a
//                user-facing get/set endpoint before.

use axum::{Json, extract::{State, Path}, http::HeaderMap};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::Row;
use std::collections::HashMap;
use crate::{AppState, error::AppError};
use crate::auth::extractor::AuthUser;
use crate::adapters::PostgresRedisMemoryStore;
use senti_core::ports::memory_store::{MemoryStore, ValidatedFacts, WriteSource};

// ── MEMORY ───────────────────────────────────────────────────────────

#[derive(Debug, Serialize)]
pub struct MemoryResponse {
    pub monthly_income_kes:  Option<f64>,
    pub employment_type:     Option<String>,
    pub language_preference: Option<String>,
    pub risk_tolerance:      Option<String>,
    pub primary_goal:        Option<String>,
    pub domain_facts:        HashMap<String, serde_json::Value>,
    pub updated_at:          Option<chrono::DateTime<chrono::Utc>>,
}

pub async fn get_memory(
    State(state): State<AppState>,
    auth:         AuthUser,
) -> Result<Json<MemoryResponse>, AppError> {
    let store = PostgresRedisMemoryStore { pg: state.pg.clone(), redis: state.redis.clone() };
    let profile = store.read_profile(&auth.user_hash).await
        .map_err(|e| AppError::Internal(e.to_string()))?
        .unwrap_or_default();

    Ok(Json(MemoryResponse {
        monthly_income_kes:  profile.monthly_income_kes,
        employment_type:     profile.employment_type,
        language_preference: profile.language_preference,
        risk_tolerance:      profile.risk_tolerance,
        primary_goal:        profile.primary_goal,
        domain_facts:        profile.domain_facts,
        updated_at:          profile.updated_at,
    }))
}

#[derive(Debug, Deserialize)]
pub struct UpdateMemoryRequest {
    pub monthly_income_kes:  Option<f64>,
    pub employment_type:     Option<String>,
    pub language_preference: Option<String>,
    pub risk_tolerance:      Option<String>,
    pub primary_goal:        Option<String>,
}

/// Real, user-initiated edit of their own personalization fields - the
/// "Personalization" section of Settings. Uses WriteSource::Whitelisted
/// since this is an explicit, known-safe write path (the user editing
/// their own profile through the real UI), matching how that enum
/// variant is meant to be used elsewhere in this codebase.
pub async fn update_memory(
    State(state): State<AppState>,
    auth:         AuthUser,
    Json(req):    Json<UpdateMemoryRequest>,
) -> Result<Json<MemoryResponse>, AppError> {
    let store = PostgresRedisMemoryStore { pg: state.pg.clone(), redis: state.redis.clone() };

    let mut facts = HashMap::new();
    if let Some(v) = req.monthly_income_kes  { facts.insert("monthly_income_kes".to_string(), json!(v)); }
    if let Some(v) = req.employment_type     { facts.insert("employment_type".to_string(), json!(v)); }
    if let Some(v) = req.language_preference { facts.insert("language_preference".to_string(), json!(v)); }
    if let Some(v) = req.risk_tolerance      { facts.insert("risk_tolerance".to_string(), json!(v)); }
    if let Some(v) = req.primary_goal        { facts.insert("primary_goal".to_string(), json!(v)); }

    store.write_profile(&auth.user_hash, &ValidatedFacts {
        source: WriteSource::Whitelisted { pattern_id: "user_self_edit".to_string() },
        facts,
        confidence: 1.0,
    }).await.map_err(|e| AppError::Internal(e.to_string()))?;

    get_memory(State(state), auth).await
}

/// Real "Clear memory" action (ChatGPT/Claude both have this exact
/// affordance) - resets core_facts to an empty object rather than
/// deleting the row, matching write_profile's own upsert shape.
pub async fn clear_memory(
    State(state): State<AppState>,
    auth:         AuthUser,
) -> Result<Json<serde_json::Value>, AppError> {
    sqlx::query(
        "INSERT INTO user_memory (user_hash, core_facts, updated_at) \
         VALUES ($1, '{}'::jsonb, NOW()) \
         ON CONFLICT (user_hash) DO UPDATE SET core_facts = '{}'::jsonb, updated_at = NOW()"
    )
    .bind(&auth.user_hash)
    .execute(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(Json(json!({ "cleared": true })))
}

// ── SESSIONS ─────────────────────────────────────────────────────────

#[derive(Debug, Serialize)]
pub struct SessionSummary {
    pub session_id:     uuid::Uuid,
    pub login_method:   Option<String>,
    pub login_ip:       Option<String>,
    pub login_user_agent: Option<String>,
    pub created_at:     chrono::DateTime<chrono::Utc>,
    pub last_active_at: Option<chrono::DateTime<chrono::Utc>>,
    pub is_current:     bool,
}

/// Real list of the caller's own active sessions (user_sessions table,
/// scoped by user_hash - the same table admin::list_sessions reads,
/// just filtered to "me" instead of admin-wide). Honest about what it
/// doesn't have: login_ip is the raw stored IP, not resolved to a city/
/// region - no geolocation service is wired here, so this doesn't
/// fabricate a "Nairobi, Kenya" label the way some apps do.
pub async fn list_my_sessions(
    State(state): State<AppState>,
    auth:         AuthUser,
) -> Result<Json<Vec<SessionSummary>>, AppError> {
    let current_jti = auth.claims.jti.clone();

    let rows = sqlx::query(
        "SELECT session_id, token_jti, login_method, login_ip::text as login_ip, \
                login_user_agent, created_at, last_active_at \
         FROM user_sessions \
         WHERE user_id = $1 AND logout_at IS NULL AND expires_at > NOW() \
         ORDER BY COALESCE(last_active_at, created_at) DESC"
    )
    .bind(&auth.user_hash)
    .fetch_all(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    let sessions = rows.into_iter().map(|r| {
        let token_jti: Option<String> = r.try_get("token_jti").ok();
        SessionSummary {
            session_id:       r.try_get("session_id").unwrap_or_default(),
            login_method:     r.try_get("login_method").ok(),
            login_ip:         r.try_get("login_ip").ok(),
            login_user_agent: r.try_get("login_user_agent").ok(),
            created_at:       r.try_get("created_at").unwrap_or_default(),
            last_active_at:   r.try_get("last_active_at").ok(),
            is_current:       token_jti.as_deref() == Some(current_jti.as_str()),
        }
    }).collect();

    Ok(Json(sessions))
}

/// Real session revocation - scoped so a user can only revoke their own
/// sessions (checks user_id = auth.user_hash in the WHERE clause, not
/// just session_id, so this can't be used to log out someone else).
pub async fn revoke_my_session(
    State(state): State<AppState>,
    auth:         AuthUser,
    Path(session_id): Path<uuid::Uuid>,
) -> Result<Json<serde_json::Value>, AppError> {
    let result = sqlx::query(
        "UPDATE user_sessions SET logout_at = NOW(), logout_reason = 'user_revoked' \
         WHERE session_id = $1 AND user_id = $2 AND logout_at IS NULL"
    )
    .bind(session_id)
    .bind(&auth.user_hash)
    .execute(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound("Session not found".to_string()));
    }
    Ok(Json(json!({ "revoked": true })))
}

// ── PASSKEYS ─────────────────────────────────────────────────────────

#[derive(Debug, Serialize)]
pub struct PasskeySummary {
    pub credential_id: String,
    pub device_name:   Option<String>,
    pub created_at:    chrono::DateTime<chrono::Utc>,
    pub last_used_at:  Option<chrono::DateTime<chrono::Utc>>,
}

/// Real list of the caller's own registered passkeys (passkey_credentials
/// table, scoped by user_hash). credential_id is truncated for display -
/// it's a public key handle, not a secret, but there's no reason to show
/// the full opaque string in a settings UI.
pub async fn list_my_passkeys(
    State(state): State<AppState>,
    auth:         AuthUser,
) -> Result<Json<Vec<PasskeySummary>>, AppError> {
    let rows = sqlx::query(
        "SELECT credential_id, device_name, created_at, last_used_at \
         FROM passkey_credentials WHERE user_hash = $1 ORDER BY created_at DESC"
    )
    .bind(&auth.user_hash)
    .fetch_all(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    let passkeys = rows.into_iter().map(|r| {
        let credential_id: String = r.try_get("credential_id").unwrap_or_default();
        PasskeySummary {
            credential_id: credential_id.chars().take(16).collect::<String>() + "…",
            device_name:   r.try_get("device_name").ok(),
            created_at:    r.try_get("created_at").unwrap_or_default(),
            last_used_at:  r.try_get("last_used_at").ok(),
        }
    }).collect();

    Ok(Json(passkeys))
}

/// Real passkey removal - scoped to the caller's own user_hash, keyed by
/// the credential's created_at as a stable-enough handle since the
/// truncated ID returned to the client isn't the real primary key.
/// Simpler and safer: delete by position isn't reliable across
/// re-fetches, so this deletes by exact created_at timestamp instead,
/// which the client echoes back from the list response.
pub async fn delete_my_passkey(
    State(state): State<AppState>,
    auth:         AuthUser,
    Path(created_at): Path<chrono::DateTime<chrono::Utc>>,
) -> Result<Json<serde_json::Value>, AppError> {
    let result = sqlx::query(
        "DELETE FROM passkey_credentials WHERE user_hash = $1 AND created_at = $2"
    )
    .bind(&auth.user_hash)
    .bind(created_at)
    .execute(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound("Passkey not found".to_string()));
    }
    Ok(Json(json!({ "deleted": true })))
}

// ── NOTIFICATION PREFERENCES ────────────────────────────────────────

#[derive(Debug, Serialize)]
pub struct NotificationPref {
    pub channel_type: String,
    pub event_type:   String,
    pub enabled:      bool,
}

/// Real notification_prefs read. If the user has never set any
/// preference, this returns real defaults (all enabled) rather than an
/// empty list, since notification_prefs has no rows until a user
/// explicitly changes something away from the implicit default.
pub async fn get_notification_prefs(
    State(state): State<AppState>,
    auth:         AuthUser,
) -> Result<Json<Vec<NotificationPref>>, AppError> {
    const EVENTS: &[(&str, &str)] = &[
        ("push",  "budget_alert"),
        ("push",  "goal_milestone"),
        ("push",  "security_alert"),
        ("email", "weekly_summary"),
        ("email", "security_alert"),
    ];

    let rows = sqlx::query(
        "SELECT channel_type, event_type, enabled FROM notification_prefs WHERE user_hash = $1"
    )
    .bind(&auth.user_hash)
    .fetch_all(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    let mut set: HashMap<(String, String), bool> = HashMap::new();
    for r in rows {
        let channel: String = r.try_get("channel_type").unwrap_or_default();
        let event:   String = r.try_get("event_type").unwrap_or_default();
        let enabled: bool   = r.try_get("enabled").unwrap_or(true);
        set.insert((channel, event), enabled);
    }

    let prefs = EVENTS.iter().map(|(channel, event)| {
        let enabled = set.get(&(channel.to_string(), event.to_string())).copied().unwrap_or(true);
        NotificationPref { channel_type: channel.to_string(), event_type: event.to_string(), enabled }
    }).collect();

    Ok(Json(prefs))
}

#[derive(Debug, Deserialize)]
pub struct SetNotificationPrefRequest {
    pub channel_type: String,
    pub event_type:   String,
    pub enabled:      bool,
}

pub async fn set_notification_pref(
    State(state): State<AppState>,
    auth:         AuthUser,
    Json(req):    Json<SetNotificationPrefRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    sqlx::query(
        "INSERT INTO notification_prefs (user_hash, channel_type, event_type, enabled, updated_at) \
         VALUES ($1, $2, $3, $4, NOW()) \
         ON CONFLICT (user_hash, channel_type, event_type) \
         DO UPDATE SET enabled = $4, updated_at = NOW()"
    )
    .bind(&auth.user_hash)
    .bind(&req.channel_type)
    .bind(&req.event_type)
    .bind(req.enabled)
    .execute(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(Json(json!({ "saved": true })))
}

// ── PERSONAL TRANSACTIONS (real v1 ledger) ─────────────────────────
//
// migrations/20250101000060_personal_transactions.sql. Manual entry +
// a real destination for OCR-scanned receipts - not a bank/M-Pesa
// statement importer, which stays a named, separate, larger project.

#[derive(Debug, Serialize, Deserialize)]
pub struct TransactionResponse {
    pub transaction_id: uuid::Uuid,
    pub amount_kes:      f64,
    pub direction:       String,
    pub category:        String,
    pub description:     String,
    pub source:          String,
    pub occurred_at:     chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Deserialize)]
pub struct CreateTransactionRequest {
    pub amount_kes:  f64,
    pub direction:   Option<String>, // 'expense' | 'income', default 'expense'
    pub category:    Option<String>,
    pub description: Option<String>,
    pub occurred_at: Option<chrono::DateTime<chrono::Utc>>,
}

const CREATE_TRANSACTION: &str = "POST /api/v2/me/transactions";

/// Keys are stored per endpoint, so they are scoped to the caller: one person's key can never return another's row.
fn transaction_key(user_hash: &str, headers: &HeaderMap) -> Result<Option<String>, AppError> {
    let Ok(key) = crate::idempotency::extract_key(headers) else { return Ok(None) };
    if key.len() > 200 {
        return Err(AppError::Validation("Idempotency-Key can have up to 200 characters.".to_string()));
    }
    Ok(Some(format!("{user_hash}:{key}")))
}

/// Records one transaction. With an `Idempotency-Key` header (the mobile offline queue sends one) a repeat returns
/// the first response instead of adding a second row. The key and the row are written in one database transaction, so
/// a crash leaves neither, and a simultaneous repeat waits for the first to finish.
pub async fn create_transaction(
    State(state): State<AppState>,
    auth:         AuthUser,
    headers:      HeaderMap,
    Json(req):    Json<CreateTransactionRequest>,
) -> Result<Json<TransactionResponse>, AppError> {
    let db = |e: sqlx::Error| AppError::Internal(e.to_string());
    if !(req.amount_kes.is_finite()) || req.amount_kes <= 0.0 {
        return Err(AppError::Validation("amount_kes must be a positive number".to_string()));
    }
    let direction = req.direction.unwrap_or_else(|| "expense".to_string());
    if direction != "expense" && direction != "income" {
        return Err(AppError::Validation("direction must be 'expense' or 'income'".to_string()));
    }
    let key = transaction_key(&auth.user_hash, &headers)?;

    let mut tx = state.pg.begin().await.map_err(db)?;
    if let Some(key) = &key {
        let first = sqlx::query(
            "INSERT INTO idempotency_keys (endpoint, key, status) VALUES ($1, $2, 'in_progress') \
             ON CONFLICT (endpoint, key) DO NOTHING",
        )
        .bind(CREATE_TRANSACTION)
        .bind(key)
        .execute(&mut *tx)
        .await
        .map_err(db)?
        .rows_affected() == 1;
        if !first {
            let stored: Option<serde_json::Value> = sqlx::query_scalar(
                "SELECT response_body FROM idempotency_keys WHERE endpoint = $1 AND key = $2",
            )
            .bind(CREATE_TRANSACTION)
            .bind(key)
            .fetch_one(&mut *tx)
            .await
            .map_err(db)?;
            return serde_json::from_value(stored.unwrap_or_default())
                .map(Json)
                .map_err(|e| AppError::Internal(format!("stored transaction response is unreadable: {e}")));
        }
    }

    let row = sqlx::query(
        r#"INSERT INTO personal_transactions
             (user_hash, amount_kes, direction, category, description, occurred_at)
           VALUES ($1, $2, $3, $4, $5, COALESCE($6, NOW()))
           RETURNING transaction_id, amount_kes, direction, category, description, source, occurred_at"#
    )
    .bind(&auth.user_hash)
    .bind(req.amount_kes)
    .bind(&direction)
    .bind(req.category.unwrap_or_else(|| "other".to_string()))
    .bind(req.description.unwrap_or_default())
    .bind(req.occurred_at)
    .fetch_one(&mut *tx)
    .await
    .map_err(db)?;

    let amount: sqlx::types::BigDecimal = row.try_get("amount_kes").map_err(|e| AppError::Internal(e.to_string()))?;
    let created = TransactionResponse {
        transaction_id: row.try_get("transaction_id").map_err(|e| AppError::Internal(e.to_string()))?,
        amount_kes:      amount.to_string().parse().unwrap_or(0.0),
        direction:       row.try_get("direction").map_err(|e| AppError::Internal(e.to_string()))?,
        category:        row.try_get("category").map_err(|e| AppError::Internal(e.to_string()))?,
        description:     row.try_get("description").map_err(|e| AppError::Internal(e.to_string()))?,
        source:          row.try_get("source").map_err(|e| AppError::Internal(e.to_string()))?,
        occurred_at:     row.try_get("occurred_at").map_err(|e| AppError::Internal(e.to_string()))?,
    };
    if let Some(key) = &key {
        sqlx::query(
            "UPDATE idempotency_keys SET status = 'completed', response_status = 200, response_body = $3, \
                    completed_at = NOW() WHERE endpoint = $1 AND key = $2",
        )
        .bind(CREATE_TRANSACTION)
        .bind(key)
        .bind(json!(created))
        .execute(&mut *tx)
        .await
        .map_err(db)?;
    }
    tx.commit().await.map_err(db)?;
    Ok(Json(created))
}

pub async fn list_transactions(
    State(state): State<AppState>,
    auth:         AuthUser,
    axum::extract::Query(params): axum::extract::Query<HashMap<String, String>>,
) -> Result<Json<Vec<TransactionResponse>>, AppError> {
    // Real keyset pagination - a user with more than 100 logged
    // transactions previously had no way to see anything before the
    // most recent 100. `before` is the oldest `occurred_at` already
    // fetched; pass it back to page further into history.
    let before: Option<chrono::DateTime<chrono::Utc>> = params.get("before").and_then(|s| s.parse().ok());
    let limit: i64 = params.get("limit").and_then(|s| s.parse().ok()).unwrap_or(100);
    let limit = limit.clamp(1, 500);

    let rows = sqlx::query(
        r#"SELECT transaction_id, amount_kes, direction, category, description, source, occurred_at
           FROM personal_transactions WHERE user_hash = $1
             AND occurred_at < COALESCE($2, 'infinity'::timestamptz)
           ORDER BY occurred_at DESC LIMIT $3"#
    )
    .bind(&auth.user_hash)
    .bind(before)
    .bind(limit)
    .fetch_all(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    let out = rows.into_iter().map(|row| {
        let amount: sqlx::types::BigDecimal = row.try_get("amount_kes").unwrap_or_default();
        TransactionResponse {
            transaction_id: row.try_get("transaction_id").unwrap_or_default(),
            amount_kes:      amount.to_string().parse().unwrap_or(0.0),
            direction:       row.try_get("direction").unwrap_or_default(),
            category:        row.try_get("category").unwrap_or_default(),
            description:     row.try_get("description").unwrap_or_default(),
            source:          row.try_get("source").unwrap_or_default(),
            occurred_at:     row.try_get("occurred_at").unwrap_or_default(),
        }
    }).collect();

    Ok(Json(out))
}

#[derive(Debug, Serialize)]
pub struct CategoryTotal {
    pub category: String,
    pub total_kes: f64,
}

#[derive(Debug, Serialize)]
pub struct TransactionSummary {
    pub month_total_expense_kes: f64,
    pub month_total_income_kes:  f64,
    pub by_category:             Vec<CategoryTotal>,
}

/// Real aggregation over the caller's own transactions this calendar
/// month - what actually powers the Dashboard's replacement for the
/// "spending overview isn't connected yet" honest-gap card.
pub async fn transaction_summary(
    State(state): State<AppState>,
    auth:         AuthUser,
) -> Result<Json<TransactionSummary>, AppError> {
    let totals = sqlx::query(
        r#"SELECT direction, COALESCE(SUM(amount_kes), 0)::float8 as total
           FROM personal_transactions
           WHERE user_hash = $1 AND occurred_at >= date_trunc('month', NOW())
           GROUP BY direction"#
    )
    .bind(&auth.user_hash)
    .fetch_all(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    let mut expense = 0.0;
    let mut income = 0.0;
    for row in totals {
        let direction: String = row.try_get("direction").unwrap_or_default();
        let total: f64 = row.try_get("total").unwrap_or(0.0);
        if direction == "income" { income = total; } else { expense = total; }
    }

    let cats = sqlx::query(
        r#"SELECT category, COALESCE(SUM(amount_kes), 0)::float8 as total
           FROM personal_transactions
           WHERE user_hash = $1 AND direction = 'expense'
             AND occurred_at >= date_trunc('month', NOW())
           GROUP BY category ORDER BY total DESC LIMIT 10"#
    )
    .bind(&auth.user_hash)
    .fetch_all(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    let by_category = cats.into_iter().map(|row| CategoryTotal {
        category:  row.try_get("category").unwrap_or_default(),
        total_kes: row.try_get("total").unwrap_or(0.0),
    }).collect();

    Ok(Json(TransactionSummary {
        month_total_expense_kes: expense,
        month_total_income_kes:  income,
        by_category,
    }))
}

// ── CHAT SEARCH ──────────────────────────────────────────────────────
//
// Real search over the caller's own chat history. Deliberately separate
// from universal_search.rs, which was verified to be Control-Centre-only
// scope (decision_log/knowledge_hub_articles/work_tasks/compliance_cases/
// kg_entities) and never touches personal threads/messages at all.

#[derive(Debug, Serialize)]
pub struct ChatSearchHit {
    pub thread_id: uuid::Uuid,
    pub title:     Option<String>,
    pub snippet:   String,
    pub matched_in: String, // "title" | "message"
}

#[derive(Debug, Deserialize)]
pub struct ChatSearchQuery {
    pub q: String,
}

pub async fn search_chat(
    State(state): State<AppState>,
    auth:         AuthUser,
    axum::extract::Query(params): axum::extract::Query<ChatSearchQuery>,
) -> Result<Json<Vec<ChatSearchHit>>, AppError> {
    let q = params.q.trim();
    if q.len() < 2 {
        return Ok(Json(vec![]));
    }
    let pattern = format!("%{}%", q);

    let title_hits = sqlx::query(
        r#"SELECT thread_id, title FROM threads
           WHERE user_hash = $1 AND status != 'archived' AND title ILIKE $2
           ORDER BY last_active_at DESC LIMIT 10"#
    )
    .bind(&auth.user_hash)
    .bind(&pattern)
    .fetch_all(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    let mut results: Vec<ChatSearchHit> = title_hits.into_iter().map(|row| {
        let title: Option<String> = row.try_get("title").ok().flatten();
        ChatSearchHit {
            thread_id: row.try_get("thread_id").unwrap_or_default(),
            title: title.clone(),
            snippet: title.unwrap_or_else(|| "New chat".to_string()),
            matched_in: "title".to_string(),
        }
    }).collect();

    let message_hits = sqlx::query(
        r#"SELECT DISTINCT ON (t.thread_id) t.thread_id, t.title, m.content
           FROM messages m
           JOIN threads t ON t.thread_id = m.thread_id
           WHERE t.user_hash = $1 AND t.status != 'archived' AND m.content ILIKE $2
           ORDER BY t.thread_id, m.created_at DESC
           LIMIT 10"#
    )
    .bind(&auth.user_hash)
    .bind(&pattern)
    .fetch_all(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    let seen: std::collections::HashSet<uuid::Uuid> = results.iter().map(|r| r.thread_id).collect();
    for row in message_hits {
        let thread_id: uuid::Uuid = row.try_get("thread_id").unwrap_or_default();
        if seen.contains(&thread_id) { continue; }
        let content: String = row.try_get("content").unwrap_or_default();
        let snippet: String = content.chars().take(140).collect();
        results.push(ChatSearchHit {
            thread_id,
            title: row.try_get("title").ok().flatten(),
            snippet,
            matched_in: "message".to_string(),
        });
    }

    Ok(Json(results))
}

// ── PRIVACY: JURISDICTION-AWARE DSR LOGGING (task #358) ───────────────
//
// Real gap closed: jurisdiction_rules (governance.rs) and
// policy_pack.jurisdiction already determine which FINANCIAL policy
// applies to a caller, but a data-subject request (export/delete) never
// recorded which PRIVACY regime applies or whether it was answered
// within that regime's real response deadline. Reuses the exact same
// jurisdiction resolution path (`load_tenant_policy`) governance.rs's
// check_policy already uses - not a second jurisdiction concept.
struct DsrContext {
    jurisdiction_code: String,
    due_by: Option<chrono::DateTime<chrono::Utc>>,
}

async fn log_dsr_request(
    pg: &sqlx::PgPool,
    user_hash: &str,
    tenant_id: Option<&str>,
    request_type: &str,
) -> DsrContext {
    let policy_pack = crate::policy::store::load_tenant_policy(
        tenant_id.unwrap_or("default_personal"), pg,
    ).await;
    let jurisdiction_code = policy_pack.jurisdiction.first().cloned().unwrap_or_else(|| "KE".to_string());

    let rule = sqlx::query!(
        "SELECT dsr_response_days FROM privacy_jurisdiction_rules WHERE jurisdiction_code = $1",
        jurisdiction_code,
    )
    .fetch_optional(pg)
    .await
    .ok()
    .flatten();

    let due_by = rule.and_then(|r| r.dsr_response_days)
        .map(|days| chrono::Utc::now() + chrono::Duration::days(days as i64));

    let _ = sqlx::query!(
        "INSERT INTO privacy_dsr_requests (user_hash, tenant_id, request_type, jurisdiction_code, due_by) \
         VALUES ($1, $2, $3, $4, $5)",
        user_hash, tenant_id, request_type, jurisdiction_code, due_by,
    )
    .execute(pg)
    .await;

    DsrContext { jurisdiction_code, due_by }
}

// ── DATA EXPORT ──────────────────────────────────────────────────────
//
// Real "download my data" - the caller's own profile, chat threads +
// messages, active sessions, and personal_transactions, as one JSON
// document. Confirmed no export endpoint existed anywhere in compliance/
// or elsewhere before this.

/// Tables holding the caller's own content, keyed by `user_hash`, included in the data export. This list is an
/// ALLOWLIST and the names are interpolated into SQL, so it must only ever contain literals (never request data).
///
/// Deliberately NOT here: credentials and secrets (`passkey_credentials`, `passkey_challenges`, `api_keys`,
/// `webhook_endpoints`, `user_security_attributes`, `stepup_events`), and `canonical_customers` (a business's own
/// customer records, not the account holder's data). Partitioned tables are read through their parent, which
/// covers every partition. `scripts/ci/check_dsr_coverage.py` fails CI when a new `user_hash` table is in neither
/// this list nor its documented exclusions, so a new table cannot silently fall out of "download my data".
const EXPORT_USER_TABLES: &[&str] = &[
    "user_profiles", "user_time_profiles", "user_memory", "user_feedback", "issue_reports",
    "tasks", "reminders", "notification_log", "notification_prefs",
    "market_portfolios", "market_watchlists", "market_alerts", "market_strategies", "trade_journal", "watchlist_entries",
    "documents", "evidence_vault", "business_unit_members", "user_roles", "user_portal_assignments", "tenant_members",
    "subscriptions", "senti_subscriptions", "item_activations", "item_reviews", "item_usage_events",
    "decision_records", "fee_calculation_log", "ai_tool_calls", "search_query_log", "api_usage_log", "ab_results",
    "backtests", "omni_events", "channel_identities", "mcp_connections", "artifact_edit_log", "sandbox_sessions",
    "privacy_dsr_requests", "audit_log", "session_audit", "review_queue", "agent_memory", "agent_schedules",
    "agent_missions", "account_trust_scores", "ai_usage_daily", "support_tickets",
];

/// `user_hash` tables the generic export intentionally does NOT include, each with the reason. `users`, `threads`
/// (and their messages) and `personal_transactions` are exported by the hand-written sections above. The
/// coverage test below requires every `user_hash` table to appear in exactly one of these three places.
const EXPORT_HANDLED_ELSEWHERE: &[&str] = &["users", "threads", "personal_transactions"];
const EXPORT_EXCLUDED: &[(&str, &str)] = &[
    ("api_keys", "credential material (hashed keys); the user can list keys through the API"),
    ("passkey_credentials", "credential material"),
    ("passkey_challenges", "ephemeral authentication state"),
    ("user_security_attributes", "security controls; disclosing them would weaken them"),
    ("stepup_events", "authentication telemetry, overlaps session_audit"),
    ("webhook_endpoints", "contains signing secrets"),
    ("canonical_customers", "a business's own customer records, not the account holder's personal data"),
    ("artifact_presence", "ephemeral presence state, not retained"),
    ("account_trust_events", "abuse signals; disclosing them would show how to avoid them"),
    ("signup_devices", "abuse signals; disclosing them would show how to avoid them"),
];

/// Rows per table included in the export; a table that hits it is flagged `truncated` rather than silently cut.
const EXPORT_ROWS_PER_TABLE: i64 = 5000;

// ---- Account erasure policy (A-62). Every table with a `user_hash` column is in exactly one of these lists; the
// database-backed test `every_user_hash_table_has_an_erasure_rule` fails when a new one is in none. Policy: erase
// personal data; keep records of money, security and business decisions but unlink them from the person.

/// Tables the handler deletes from with its own statements (kept explicit for the ones with side effects or order).
const ERASE_EXPLICIT: &[&str] = &[
    "threads", "user_memory", "agent_memory", "agent_schedules", "personal_transactions", "passkey_credentials",
    "notification_prefs", "api_keys", "webhook_endpoints", "tenant_members",
];

/// Personal content and per-user settings: the rows are deleted.
const ERASE_DELETE: &[&str] = &[
    "user_profiles", "user_time_profiles", "user_feedback", "issue_reports", "tasks", "reminders", "notification_log",
    "market_portfolios", "market_watchlists", "market_alerts", "market_strategies", "trade_journal", "watchlist_entries",
    "business_unit_members", "user_roles", "user_portal_assignments", "item_activations", "item_reviews",
    "item_usage_events", "channel_identities", "mcp_connections", "artifact_edit_log", "artifact_presence",
    "sandbox_sessions", "passkey_challenges", "user_security_attributes", "stepup_events", "backtests", "omni_events",
    "search_query_log", "ab_results", "documents", "review_queue",
    // W24: a user's agent missions (goal text, agent answers); tasks and checkpoints cascade with them
    "agent_missions",
    "account_trust_scores", "account_trust_events", "ai_usage_daily", "support_tickets",
];

/// Records the business or the law needs to keep (money, security audit, decisions, evidence): the rows stay but
/// `user_hash` is replaced by a single per-account tombstone, so they no longer point at the person.
/// Limit: free text inside a kept row (for example a tool-call argument) is not scrubbed.
const ERASE_ANONYMISE: &[&str] = &[
    "audit_log", "session_audit", "fee_calculation_log", "ai_tool_calls", "decision_records", "api_usage_log",
    "evidence_vault", "subscriptions", "senti_subscriptions",
    // the per-device sign-up count must survive, or deleting an account would reset the sign-up limit
    "signup_devices",
];

/// Kept business records that name the person in a column other than `user_hash` (who drafted an invoice, who
/// recorded a payment): the column is set to the same tombstone, so the record stays but no longer points at them.
const ERASE_ANONYMISE_COLUMNS: &[(&str, &str)] = &[
    ("sales_invoices", "created_by"),
    ("sales_invoice_payments", "recorded_by"),
    ("records", "owner_hash"),
    ("records", "approved_by"),
    ("record_versions", "uploaded_by"),
    ("record_events", "actor"),
    ("countercheck_findings", "status_changed_by"),
    ("mcp_data_contracts", "accepted_by"),
];

/// Kept as is, each with the stated reason.
const ERASE_RETAIN: &[(&str, &str)] = &[
    ("users", "the identity anchor is soft-deleted (is_active = false), not removed, so retained records stay consistent"),
    ("privacy_dsr_requests", "the record that this erasure was requested is itself a compliance artefact and must outlive the account"),
    ("canonical_customers", "a business's own customer records, not the account holder's personal data"),
];

/// Reads the caller's rows from every allowlisted table. Each table is read independently: a table that does not
/// exist in this deployment, or that errors, is reported under `errors` and never fails or silently shrinks the rest.
async fn export_user_tables(pg: &sqlx::PgPool, user_hash: &str) -> serde_json::Value {
    let mut data = serde_json::Map::new();
    let mut errors = serde_json::Map::new();
    let mut seen = std::collections::HashSet::new();
    for table in EXPORT_USER_TABLES {
        if !seen.insert(*table) {
            continue;
        }
        let sql = format!("SELECT to_jsonb(t) AS row FROM {table} t WHERE t.user_hash = $1 LIMIT {}", EXPORT_ROWS_PER_TABLE + 1);
        match sqlx::query(&sql).bind(user_hash).fetch_all(pg).await {
            Ok(rows) => {
                let truncated = rows.len() as i64 > EXPORT_ROWS_PER_TABLE;
                let items: Vec<serde_json::Value> = rows.into_iter().take(EXPORT_ROWS_PER_TABLE as usize)
                    .filter_map(|r| r.try_get::<serde_json::Value, _>("row").ok()).collect();
                if !items.is_empty() || truncated {
                    data.insert((*table).to_string(), json!({ "rows": items, "truncated": truncated }));
                }
            }
            Err(e) => {
                tracing::warn!(table = *table, error = %e, "data export: table could not be read");
                errors.insert((*table).to_string(), json!("could not be read"));
            }
        }
    }
    json!({ "tables": data, "errors": errors })
}

pub async fn export_my_data(
    State(state): State<AppState>,
    auth:         AuthUser,
) -> Result<Json<serde_json::Value>, AppError> {
    let store = PostgresRedisMemoryStore { pg: state.pg.clone(), redis: state.redis.clone() };
    let profile = store.read_profile(&auth.user_hash).await
        .map_err(|e| AppError::Internal(e.to_string()))?;

    let threads = sqlx::query(
        "SELECT thread_id, title, status, created_at, last_active_at FROM threads WHERE user_hash = $1 ORDER BY created_at"
    )
    .bind(&auth.user_hash)
    .fetch_all(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    let mut thread_exports = Vec::new();
    for t in threads {
        let thread_id: uuid::Uuid = t.try_get("thread_id").unwrap_or_default();
        let messages = sqlx::query(
            "SELECT role, content, created_at FROM messages WHERE thread_id = $1 ORDER BY created_at"
        )
        .bind(thread_id)
        .fetch_all(&state.pg)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;

        let messages_json: Vec<_> = messages.into_iter().map(|m| json!({
            "role": m.try_get::<String, _>("role").unwrap_or_default(),
            "content": m.try_get::<String, _>("content").unwrap_or_default(),
            "created_at": m.try_get::<chrono::DateTime<chrono::Utc>, _>("created_at").ok(),
        })).collect();

        thread_exports.push(json!({
            "thread_id": thread_id,
            "title": t.try_get::<Option<String>, _>("title").ok().flatten(),
            "status": t.try_get::<String, _>("status").unwrap_or_default(),
            "created_at": t.try_get::<chrono::DateTime<chrono::Utc>, _>("created_at").ok(),
            "messages": messages_json,
        }));
    }

    let sessions = list_my_sessions(State(state.clone()), auth.clone()).await?;

    // Real gap closed: this used to call list_transactions() with empty
    // params, which silently caps at the most recent 100 rows (its own
    // keyset-pagination default) - a real GDPR/Kenya DPA data-portability
    // gap, since "download my data" quietly dropped everything before
    // row 100 with no indication anything was missing. Pages through the
    // caller's FULL transaction history via the same real keyset cursor
    // list_transactions already uses (`before` = oldest occurred_at seen
    // so far), at the max page size, until a page comes back short of
    // full - a real, complete export, not a bigger arbitrary cap.
    let mut all_transactions: Vec<serde_json::Value> = Vec::new();
    let mut before: Option<chrono::DateTime<chrono::Utc>> = None;
    loop {
        let mut params = HashMap::new();
        params.insert("limit".to_string(), "500".to_string());
        if let Some(b) = before {
            params.insert("before".to_string(), b.to_rfc3339());
        }
        let page = list_transactions(
            State(state.clone()), auth.clone(), axum::extract::Query(params),
        ).await?.0;

        let page_len = page.len();
        let oldest = page.last().map(|t| t.occurred_at);
        all_transactions.extend(page.into_iter().map(|t| json!(t)));

        if page_len < 500 {
            break;
        }
        before = oldest;
    }

    let transaction_count = all_transactions.len();
    let other_data = export_user_tables(&state.pg_owner, &auth.user_hash).await;
    let dsr = log_dsr_request(&state.pg, &auth.user_hash, auth.tenant_id.as_deref(), "export").await;

    Ok(Json(json!({
        "exported_at": chrono::Utc::now(),
        "profile": profile,
        "chat_threads": thread_exports,
        "sessions": sessions.0,
        "transactions": all_transactions,
        "transaction_count": transaction_count,
        "other_data": other_data,
        "privacy_jurisdiction": dsr.jurisdiction_code,
        "response_due_by": dsr.due_by,
    })))
}

// ── ACCOUNT DELETION (real gap: no delete-account endpoint anywhere) ──
//
// GDPR Art. 17 / Kenya Data Protection Act right-to-erasure, real
// self-service flow — confirmed by grep before writing this that no
// `delete_account`/`DELETE FROM users` code path existed anywhere in
// core/api/src. Deletes the caller's real personal content (chat
// threads+messages via the existing threads->messages CASCADE, memory,
// personal ledger, passkeys, notification prefs, API keys, webhooks,
// sessions), cancels any active subscription, and drops business/
// institutional tenant membership so a deleted account can no longer log
// into that workspace either.
//
// Deliberately does NOT delete `billing_history` or ledger/GL rows:
// financial record-keeping is a real legal obligation (Kenya tax law,
// KRA record retention, this codebase's own multi-year retention_days
// defaults for confidential financial data - see
// data_governance_defaults) that erasure rights don't override - the
// same GDPR Art. 17(3)(b) exemption this platform's compliance posture
// already relies on elsewhere. `user_hash` itself is a one-way hash, not
// raw PII, so leaving it as a foreign key on preserved financial records
// doesn't defeat the erasure - there's nothing reversible left to erase
// from it.

#[derive(Debug, Deserialize)]
pub struct DeleteAccountRequest {
    /// Explicit typed confirmation, not just a bare POST - the same
    /// friction this codebase already requires for other irreversible
    /// actions (e.g. approval_token gating on maker-checker routes),
    /// scaled down to a single-user self-service action.
    pub confirm: String,
}

#[derive(Debug, Serialize)]
pub struct DeleteAccountResponse {
    pub deleted:       bool,
    pub user_hash:     String,
    pub deleted_at:    chrono::DateTime<chrono::Utc>,
}

pub async fn delete_my_account(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(req): Json<DeleteAccountRequest>,
) -> Result<Json<DeleteAccountResponse>, AppError> {
    if req.confirm != "DELETE" {
        return Err(AppError::Validation(
            "Account deletion requires the literal confirmation string \"DELETE\" in the request body".to_string(),
        ));
    }
    if auth.claims.tier == "staff" {
        return Err(AppError::Validation(
            "Staff accounts are deprovisioned by an administrator, not through self-service deletion".to_string(),
        ));
    }

    let user_hash = auth.user_hash.clone();
    let now = senti_chronos::Chronos.utc_now();

    // Real DSR log (task #358) - recorded before the deletion executes so
    // the request itself is on record even though the row it references
    // is about to be removed (privacy_dsr_requests.user_hash has no FK to
    // users, deliberately - the request record is a real compliance
    // artifact that must outlive the account it was about).
    log_dsr_request(&state.pg, &user_hash, auth.tenant_id.as_deref(), "delete").await;

    // The owner pool: some of these tables (trust, sign-up devices, other workspaces' records) are hidden from the
    // customer's own connection, where a DELETE would remove nothing and report success. Every statement below is
    // limited to the caller's own hash.
    let mut tx = state.pg_owner.begin().await
        .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    // threads -> messages cascades via the real FK
    // (messages.thread_id REFERENCES threads(thread_id) ON DELETE CASCADE,
    // migrations/20250100000001_init.sql) - no separate messages delete needed.
    sqlx::query("DELETE FROM threads WHERE user_hash = $1")
        .bind(&user_hash).execute(&mut *tx).await
        .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    sqlx::query("DELETE FROM user_memory WHERE user_hash = $1")
        .bind(&user_hash).execute(&mut *tx).await
        .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    // What customer agents remembered about this user (W11): personal data, erased with the account.
    sqlx::query("DELETE FROM agent_memory WHERE user_hash = $1")
        .bind(&user_hash).execute(&mut *tx).await
        .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    // Schedules that would keep running agents as this user after the account is gone.
    sqlx::query("DELETE FROM agent_schedules WHERE user_hash = $1")
        .bind(&user_hash).execute(&mut *tx).await
        .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    sqlx::query("DELETE FROM personal_transactions WHERE user_hash = $1")
        .bind(&user_hash).execute(&mut *tx).await
        .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    sqlx::query("DELETE FROM passkey_credentials WHERE user_hash = $1")
        .bind(&user_hash).execute(&mut *tx).await
        .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    sqlx::query("DELETE FROM notification_prefs WHERE user_hash = $1")
        .bind(&user_hash).execute(&mut *tx).await
        .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    sqlx::query("DELETE FROM api_keys WHERE user_hash = $1")
        .bind(&user_hash).execute(&mut *tx).await
        .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    sqlx::query("DELETE FROM webhook_endpoints WHERE user_hash = $1")
        .bind(&user_hash).execute(&mut *tx).await
        .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    sqlx::query("DELETE FROM user_sessions WHERE user_hash = $1")
        .bind(&user_hash).execute(&mut *tx).await
        .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    // Real gap this same change closes: business_login only ever checked
    // `tenant_members` existed for the caller, never `users.is_active` -
    // deactivating the users row alone would NOT have blocked a deleted
    // business user from logging back in. Dropping tenant membership
    // closes that path too.
    sqlx::query("DELETE FROM tenant_members WHERE user_hash = $1")
        .bind(&user_hash).execute(&mut *tx).await
        .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    // Preserve, not delete: financial record-keeping obligation (see
    // module doc comment above).
    sqlx::query(
        "UPDATE senti_subscriptions SET status = 'cancelled', cancelled_at = NOW(), \
         cancel_reason = 'account_deleted', updated_at = NOW() \
         WHERE user_hash = $1 AND status != 'cancelled'"
    )
        .bind(&user_hash).execute(&mut *tx).await
        .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    // A-62: the rest of the personal data. Table names come from the constants above, never from input.
    for table in ERASE_DELETE {
        sqlx::query(&format!("DELETE FROM {table} WHERE user_hash = $1"))
            .bind(&user_hash).execute(&mut *tx).await
            .map_err(|e: sqlx::Error| AppError::Internal(format!("erasure of {table} failed: {e}")))?;
    }
    // Stored replies of this person's idempotent requests hold their amounts and descriptions.
    sqlx::query("DELETE FROM idempotency_keys WHERE endpoint = $1 AND starts_with(key, $2)")
        .bind(CREATE_TRANSACTION).bind(format!("{user_hash}:")).execute(&mut *tx).await
        .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;
    // A record they were editing is released, not left locked by an account that no longer exists.
    sqlx::query("UPDATE records SET checked_out_by = NULL, checked_out_at = NULL WHERE checked_out_by = $1")
        .bind(&user_hash).execute(&mut *tx).await
        .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;
    // Kept records are unlinked from the person, after the subscription cancellation above has been written.
    let tombstone = format!("erased:{}", uuid::Uuid::new_v4());
    for table in ERASE_ANONYMISE {
        sqlx::query(&format!("UPDATE {table} SET user_hash = $2 WHERE user_hash = $1"))
            .bind(&user_hash).bind(&tombstone).execute(&mut *tx).await
            .map_err(|e: sqlx::Error| AppError::Internal(format!("anonymising {table} failed: {e}")))?;
    }
    for (table, column) in ERASE_ANONYMISE_COLUMNS {
        sqlx::query(&format!("UPDATE {table} SET {column} = $2 WHERE {column} = $1"))
            .bind(&user_hash).bind(&tombstone).execute(&mut *tx).await
            .map_err(|e: sqlx::Error| AppError::Internal(format!("anonymising {table}.{column} failed: {e}")))?;
    }

    // Soft-delete the identity anchor itself, real and effective for
    // personal-tier re-login (auth::handlers::auth::personal_login checks
    // is_active and rejects with "Account is disabled"). user_hash stays
    // as a dangling but harmless one-way hash on any preserved financial
    // record.
    let updated = sqlx::query("UPDATE users SET is_active = FALSE WHERE user_hash = $1")
        .bind(&user_hash).execute(&mut *tx).await
        .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    if updated.rows_affected() == 0 {
        tx.rollback().await.ok();
        return Err(AppError::NotFound("Account not found".to_string()));
    }

    tx.commit().await
        .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(DeleteAccountResponse { deleted: true, user_hash, deleted_at: now }))
}

#[cfg(test)]
mod transaction_key_tests {
    use super::{transaction_key, HeaderMap};
    use axum::http::HeaderValue;

    #[test]
    fn keys_are_optional_scoped_to_the_caller_and_bounded() {
        let mut h = HeaderMap::new();
        assert!(matches!(transaction_key("me", &h), Ok(None)));
        h.insert("idempotency-key", HeaderValue::from_static("mob-1"));
        assert!(matches!(transaction_key("me", &h), Ok(Some(k)) if k == "me:mob-1"));
        assert!(matches!(transaction_key("you", &h), Ok(Some(k)) if k == "you:mob-1"));
        if let Ok(long) = HeaderValue::from_str(&"x".repeat(201)) {
            h.insert("idempotency-key", long);
        }
        assert!(transaction_key("me", &h).is_err());
    }
}

#[cfg(test)]
mod dsr_coverage_tests {
    #![allow(clippy::unwrap_used)]
    use super::*;
    use sqlx::Row;

    /// Every table with a `user_hash` column must be accounted for by the data export: exported by a hand-written
    /// section, in the generic allowlist, or explicitly excluded with a reason. A new table that is in none of them
    /// fails this test, so "download my data" cannot silently stop being complete. Reads the real catalog; skipped
    /// when no database is reachable.
    #[tokio::test]
    async fn every_user_hash_table_is_exported_or_explicitly_excluded() {
        let Ok(url) = std::env::var("DATABASE_URL") else { return };
        let Ok(pg) = sqlx::PgPool::connect(&url).await else { return };
        let rows = sqlx::query(
            "SELECT DISTINCT c.table_name FROM information_schema.columns c \
             JOIN pg_class k ON k.relname = c.table_name AND k.relnamespace = 'public'::regnamespace \
             WHERE c.column_name = 'user_hash' AND c.table_schema = 'public' \
               AND k.relkind IN ('r', 'p') AND NOT k.relispartition AND c.table_name NOT LIKE '%pre_partition_backup'",
        )
        .fetch_all(&pg)
        .await
        .unwrap();
        let accounted: std::collections::HashSet<&str> = EXPORT_USER_TABLES.iter().copied()
            .chain(EXPORT_HANDLED_ELSEWHERE.iter().copied())
            .chain(EXPORT_EXCLUDED.iter().map(|(t, _)| *t))
            .collect();
        let missing: Vec<String> = rows.iter().map(|r| r.get::<String, _>("table_name"))
            .filter(|t| !accounted.contains(t.as_str())).collect();
        assert!(missing.is_empty(), "user_hash tables missing from the data export (add to EXPORT_USER_TABLES or EXPORT_EXCLUDED with a reason): {missing:?}");
    }

    /// Every table with a `user_hash` column must have an erasure rule (explicit delete, delete, anonymise, or retain
    /// with a reason), so deleting an account can never silently skip a new table. Skipped when no DB is reachable.
    #[tokio::test]
    async fn every_user_hash_table_has_an_erasure_rule() {
        let Ok(url) = std::env::var("DATABASE_URL") else { return };
        let Ok(pg) = sqlx::PgPool::connect(&url).await else { return };
        let rows = sqlx::query(
            "SELECT DISTINCT c.table_name FROM information_schema.columns c \
             JOIN pg_class k ON k.relname = c.table_name AND k.relnamespace = 'public'::regnamespace \
             WHERE c.column_name = 'user_hash' AND c.table_schema = 'public' \
               AND k.relkind IN ('r', 'p') AND NOT k.relispartition AND c.table_name NOT LIKE '%pre_partition_backup'",
        )
        .fetch_all(&pg)
        .await
        .unwrap();
        let ruled: std::collections::HashSet<&str> = ERASE_EXPLICIT.iter().copied()
            .chain(ERASE_DELETE.iter().copied())
            .chain(ERASE_ANONYMISE.iter().copied())
            .chain(ERASE_RETAIN.iter().map(|(t, _)| *t))
            .collect();
        let missing: Vec<String> = rows.iter().map(|r| r.get::<String, _>("table_name"))
            .filter(|t| !ruled.contains(t.as_str())).collect();
        assert!(missing.is_empty(), "user_hash tables with no erasure rule (add to ERASE_* in me.rs): {missing:?}");
    }

    #[test]
    fn erasure_lists_are_disjoint_and_safe_identifiers() {
        let mut seen = std::collections::HashSet::new();
        for t in ERASE_EXPLICIT.iter().chain(ERASE_DELETE).chain(ERASE_ANONYMISE).copied()
            .chain(ERASE_RETAIN.iter().map(|(t, _)| *t))
        {
            assert!(seen.insert(t), "{t} appears in more than one erasure list");
            assert!(t.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_'), "unsafe table name {t}");
        }
        for (t, why) in ERASE_RETAIN { assert!(!why.is_empty(), "{t} needs a reason"); }
        for (t, c) in ERASE_ANONYMISE_COLUMNS {
            for ident in [t, c] {
                assert!(ident.chars().all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '_'), "unsafe identifier {ident}");
            }
        }
    }

    /// Each column-level anonymise rule names a real column, so a rename cannot silently stop the unlinking.
    /// Skipped when no DB is reachable.
    #[tokio::test]
    async fn anonymised_person_columns_exist() {
        let Ok(url) = std::env::var("DATABASE_URL") else { return };
        let Ok(pg) = sqlx::PgPool::connect(&url).await else { return };
        for (table, column) in ERASE_ANONYMISE_COLUMNS {
            let found: Option<i32> = sqlx::query_scalar(
                "SELECT 1 FROM information_schema.columns WHERE table_schema = 'public' AND table_name = $1 AND column_name = $2",
            )
            .bind(table).bind(column).fetch_optional(&pg).await.unwrap();
            assert!(found.is_some(), "{table}.{column} does not exist");
        }
    }

    #[test]
    fn exclusions_carry_a_reason_and_do_not_overlap_the_export() {
        for (t, why) in EXPORT_EXCLUDED {
            assert!(!why.is_empty(), "{t} needs a reason");
            assert!(!EXPORT_USER_TABLES.contains(t), "{t} is both exported and excluded");
        }
        // names are interpolated into SQL: they must be plain identifiers
        for t in EXPORT_USER_TABLES {
            assert!(t.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_'), "unsafe table name {t}");
        }
    }
}
