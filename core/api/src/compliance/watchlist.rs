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
    pg:        &sqlx::PgPool,
) -> Result<Option<WatchlistHit>, crate::error::AppError> {
    let hit = senti_core::compliance::screen_user(user_hash, name, None, pg)
        .await
        .map_err(|e| crate::error::AppError::Internal(e.to_string()))?;

    let Some(hit) = hit else { return Ok(None) };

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
    _claims: Claims,
    axum::extract::Path(entry_id): axum::extract::Path<Uuid>,
    Json(body): Json<serde_json::Value>,
) -> Result<Json<serde_json::Value>, AppError> {
    let action = body["action"].as_str().unwrap_or("clear");
    let new_status = match action { "block" => "blocked", "clear" => "cleared", _ => "escalated" };
    sqlx::query!(
        "UPDATE watchlist_entries SET status = $1, resolved_at = NOW() WHERE entry_id = $2",
        new_status, entry_id,
    ).execute(&state.pg).await.map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(Json(serde_json::json!({"resolved": true, "action": action})))
}

// Export regulator package (IDS/SASRA/CBK audit export)
pub async fn export_regulator_package(
    State(state): State<AppState>,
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
