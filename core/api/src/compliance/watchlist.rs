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
pub async fn screen_user(
    user_hash: &str,
    name:      &str,
    pg:        &sqlx::PgPool,
) -> Result<Option<WatchlistHit>, crate::error::AppError> {
    // Simplified: in production, call CBK FIUL API, UN sanctions list, PEP database
    let score = compute_name_risk_score(name);

    if score >= 0.70 {
        let list_type = if score >= 0.90 { "sanctions" } else { "adverse_media" };
        let entry_id: Uuid = sqlx::query_scalar!(
            r#"INSERT INTO watchlist_entries (user_hash, list_type, match_score, match_name, status)
               VALUES ($1, $2, $3, $4, $5) RETURNING entry_id"#,
            user_hash, list_type, score as f32, name,
            if score >= 0.90 { "auto_blocked" } else { "pending_review" },
        ).fetch_one(pg).await
         .map_err(|e| crate::error::AppError::Internal(e.to_string()))?;

        return Ok(Some(WatchlistHit {
            entry_id, user_hash: user_hash.to_string(), list_type: list_type.to_string(),
            match_score: score as f32, match_name: Some(name.to_string()),
            source: Some("internal".to_string()),
            status: "pending_review".to_string(), created_at: senti_chronos::Chronos.utc_now(),
        }));
    }
    Ok(None)
}

fn compute_name_risk_score(name: &str) -> f64 {
    // In production: fuzzy match against sanctions + PEP databases via CBK FIUL
    // Placeholder: returns 0.0 for all non-flagged
    let name_lower = name.to_lowercase();
    let flagged_patterns = ["test sanctions", "blocked entity"];
    if flagged_patterns.iter().any(|p| name_lower.contains(p)) { 0.95 } else { 0.0 }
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
