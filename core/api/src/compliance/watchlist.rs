use axum::{extract::{State, Query}, Json};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};
use crate::{AppState, error::AppError, auth::Claims};

#[derive(Debug, Serialize)]
pub struct WatchlistHit {
    pub entry_id:    Uuid,
    pub user_hash:   String,
    pub list_type:   String,
    pub match_score: f32,
    pub match_name:  Option<String>,
    pub source:      Option<String>,
    pub status:      String,
    pub created_at:  DateTime<Utc>,
}

/// Screen a user_hash against all active watchlists.
/// Score > 0.85 = auto-flag. Score 0.7-0.85 = manual review.
///
/// Delegates the actual scoring + `watchlist_entries` write to
/// `senti_core::compliance::screen_user` — the same function
/// `compliance.aml_screen` (a callable tool via `core::tools::registry`)
/// uses — so there is exactly one AML scoring implementation, not two that
/// can quietly drift apart between the HTTP-facing path and the tool path.
pub async fn screen_user(
    user_hash: &str,
    name:      &str,
    tenant_id: Option<&str>,
    pg:        &sqlx::PgPool,
) -> Result<Option<WatchlistHit>, crate::error::AppError> {
    // Previously always passed None here regardless of caller context —
    // watchlist_entries.tenant_id ended up NULL for every hit produced via
    // this wrapper. Now threads the real tenant_id through so hits (and
    // the auto-opened compliance case below) are correctly tenant-scoped
    // under RLS instead of invisible to every tenant's own review queue.
    let hit = senti_core::compliance::screen_user(user_hash, name, tenant_id, pg)
        .await
        .map_err(|e| crate::error::AppError::Internal(e.to_string()))?;

    let Some(hit) = hit else { return Ok(None) };

    // Track 1 Phase 5.22: auto-open a compliance case for every hit that
    // reaches at least manual-review threshold — screen_user is the one
    // place every AML screening path (chat tool, HTTP endpoint, CDD/EDD
    // onboarding assessment) converges on, so hooking case-creation here
    // covers all of them rather than duplicating this at each call site.
    // Only attempted when a real tenant_id is available — a case with no
    // tenant scope would be invisible under RLS to everyone but the
    // bypass role, which is worse than not creating one at all.
    let hit_status = hit.get("status").and_then(|v| v.as_str()).unwrap_or("pending_review");
    if let Some(tid) = tenant_id {
        if matches!(hit_status, "auto_blocked" | "pending_review") {
            if let Some(entry_id_str) = hit.get("entry_id").and_then(|v| v.as_str()) {
                match crate::compliance::case_management::create_case_internal(
                    pg, tid, user_hash, "aml", Some(entry_id_str),
                ).await {
                    Ok(case_id) => tracing::info!("Auto-opened compliance case {} for watchlist hit {}", case_id, entry_id_str),
                    Err(e) => tracing::error!("Failed to auto-open compliance case for watchlist hit {}: {}", entry_id_str, e),
                }
            }
        }
    } else {
        tracing::warn!("AML hit for user_hash={} produced no tenant_id — compliance case not auto-opened", user_hash);
    }

    let entry_id: Uuid = hit.get("entry_id")
        .and_then(|v| v.as_str())
        .and_then(|s| Uuid::parse_str(s).ok())
        .ok_or_else(|| crate::error::AppError::Internal("screen_user: missing entry_id in response".to_string()))?;
    let list_type = hit.get("list_type").and_then(|v| v.as_str()).unwrap_or("adverse_media").to_string();
    let match_score = hit.get("match_score").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
    let status = hit.get("status").and_then(|v| v.as_str()).unwrap_or("pending_review").to_string();

    Ok(Some(WatchlistHit {
        entry_id, user_hash: user_hash.to_string(), list_type,
        match_score, match_name: Some(name.to_string()),
        source: Some("internal".to_string()),
        status, created_at: senti_chronos::Chronos.utc_now(),
    }))
}

pub async fn list_watchlist_hits(
    State(state): State<AppState>,
    _claims: Claims,
    Query(params): Query<std::collections::HashMap<String, String>>,
) -> Result<Json<Vec<WatchlistHit>>, AppError> {
    let status = params.get("status").map(|s| s.as_str()).unwrap_or("pending_review");
    let rows = sqlx::query_as!(WatchlistHit,
        r#"SELECT entry_id, user_hash, list_type, match_score, match_name,
                  source, status, created_at
           FROM watchlist_entries WHERE status = $1 ORDER BY match_score DESC LIMIT 100"#,
        status,
    ).fetch_all(&state.pg).await
     .map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(Json(rows))
}

pub async fn resolve_watchlist_hit(
    State(state): State<AppState>,
    claims: Claims,
    axum::extract::Path(entry_id): axum::extract::Path<Uuid>,
    Json(body): Json<serde_json::Value>,
) -> Result<Json<serde_json::Value>, AppError> {
    let action = body["action"].as_str().unwrap_or("clear");
    let new_status = match action { "block" => "blocked", "clear" => "cleared", _ => "escalated" };
    // P0-8: a hit is resolved once. It moves only from an open state (pending_review, auto_blocked, or escalated for
    // a second look), so a later or concurrent call can no longer flip 'blocked' to 'cleared' and overwrite who
    // decided and when. The reviewer is now recorded (it was taken as `_claims` and dropped).
    let done = sqlx::query!(
        "UPDATE watchlist_entries SET status = $1, resolved_at = NOW(), reviewer_id = $3 \
         WHERE entry_id = $2 AND status IN ('pending_review', 'auto_blocked', 'escalated')",
        new_status, entry_id, claims.sub,
    ).execute(&state.pg).await.map_err(|e| AppError::Internal(e.to_string()))?;
    if done.rows_affected() == 0 {
        let exists = sqlx::query_scalar::<_, i32>("SELECT 1 FROM watchlist_entries WHERE entry_id = $1")
            .bind(entry_id)
            .fetch_optional(&state.pg).await.map_err(|e| AppError::Internal(e.to_string()))?;
        return Err(if exists.is_some() {
            AppError::Conflict("Watchlist hit is already resolved".to_string())
        } else {
            AppError::NotFound(format!("watchlist entry {entry_id} not found"))
        });
    }
    Ok(Json(serde_json::json!({"resolved": true, "action": action, "status": new_status})))
}

#[derive(Debug, Deserialize)]
pub struct AddSanctionsEntryPayload {
    pub name:      String,
    pub list_type: Option<String>,
    pub source:    Option<String>,
}

/// Real admin management for sanctions_watchlist (task #316) - the
/// reference list core::compliance::compute_name_risk_score's real
/// fuzzy-match now checks against, replacing the two hardcoded string
/// literals that used to be baked into source code.
pub async fn add_sanctions_entry(
    State(state): State<AppState>,
    claims: Claims,
    Json(payload): Json<AddSanctionsEntryPayload>,
) -> Result<Json<serde_json::Value>, AppError> {
    let entry_id = Uuid::new_v4();
    sqlx::query!(
        r#"INSERT INTO sanctions_watchlist (entry_id, name, list_type, source, added_by)
           VALUES ($1, $2, $3, $4, $5)"#,
        entry_id, payload.name,
        payload.list_type.unwrap_or_else(|| "sanctions".to_string()),
        payload.source.unwrap_or_else(|| "manual".to_string()),
        claims.sub,
    )
    .execute(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(serde_json::json!({ "entry_id": entry_id, "status": "added" })))
}

pub async fn list_sanctions_entries(
    State(state): State<AppState>,
    _claims: Claims,
) -> Result<Json<Vec<serde_json::Value>>, AppError> {
    let rows = sqlx::query!(
        "SELECT entry_id, name, list_type, source, added_at, added_by FROM sanctions_watchlist ORDER BY added_at DESC",
    )
    .fetch_all(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(rows.into_iter().map(|r| serde_json::json!({
        "entry_id": r.entry_id, "name": r.name, "list_type": r.list_type,
        "source": r.source, "added_at": r.added_at, "added_by": r.added_by,
    })).collect()))
}

// Export regulator package (IDS/SASRA/CBK audit export)
pub async fn export_regulator_package(
    State(_state): State<AppState>,
    _claims: Claims,
    Json(body): Json<serde_json::Value>,
) -> Result<Json<serde_json::Value>, AppError> {
    let from = body["from"].as_str().unwrap_or("2025-01-01");
    let to   = body["to"].as_str().unwrap_or("2025-12-31");
    let _regulator = body["regulator"].as_str().unwrap_or("CBK");

    // In production: generate signed ZIP with audit trail, KYC docs, transaction logs
    Ok(Json(serde_json::json!({
        "package_id": Uuid::new_v4(),
        "status": "generating",
        "period": { "from": from, "to": to },
        "download_url": "https://vault.senti.ai/exports/pending",
        "ready_in_minutes": 5,
    })))
}
