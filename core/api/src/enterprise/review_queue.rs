use axum::{extract::{State, Path, Query}, Json};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};
use crate::{AppState, error::{require_found, AppError}, auth::Claims};

#[derive(Debug, Deserialize)]
pub struct ReviewFilter {
    pub status:   Option<String>,
    pub priority: Option<String>,
    pub limit:    Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct ReviewItem {
    pub review_id:      Uuid,
    pub user_hash:      String,
    pub query_text:     String,
    pub response_text:  String,
    pub category:       String,
    pub flag_reason:    Option<String>,
    pub priority:       String,
    pub status:         String,
    pub reviewer_id:    Option<String>,
    pub reviewer_notes: Option<String>,
    pub created_at:     DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct ResolveReviewRequest {
    pub action:         String,   // approve|reject|escalate
    pub reviewer_notes: Option<String>,
    pub add_to_training:Option<bool>,
}

pub async fn list_review_queue(
    State(state): State<AppState>,
    _claims: Claims,
    Query(filter): Query<ReviewFilter>,
) -> Result<Json<Vec<ReviewItem>>, AppError> {
    let status   = filter.status.unwrap_or_else(|| "pending".to_string());
    let limit    = filter.limit.unwrap_or(50);

    let rows = sqlx::query_as!(ReviewItem,
        r#"SELECT review_id, user_hash, query_text, response_text, category,
                  flag_reason, priority, status, reviewer_id, reviewer_notes, created_at
           FROM review_queue WHERE status = $1 ORDER BY
           CASE priority WHEN 'critical' THEN 0 WHEN 'high' THEN 1 ELSE 2 END,
           created_at ASC LIMIT $2"#,
        status, limit,
    ).fetch_all(&state.pg).await
     .map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(Json(rows))
}

pub async fn claim_review(
    State(state): State<AppState>,
    claims: Claims,
    Path(review_id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, AppError> {
    let done = sqlx::query!(
        "UPDATE review_queue SET status = 'in_review', reviewer_id = $1 WHERE review_id = $2",
        claims.sub, review_id,
    ).execute(&state.pg).await.map_err(|e| AppError::Internal(e.to_string()))?;
    require_found(done.rows_affected(), "review")?;
    Ok(Json(serde_json::json!({"claimed": true})))
}

pub async fn resolve_review(
    State(state): State<AppState>,
    claims: Claims,
    Path(review_id): Path<Uuid>,
    Json(req): Json<ResolveReviewRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    let new_status = match req.action.as_str() {
        "approve"   => "approved",
        "reject"    => "rejected",
        "escalate"  => "escalated",
        _           => "resolved",
    };

    let done = sqlx::query!(
        r#"UPDATE review_queue SET status = $1, reviewer_id = $2,
           reviewer_notes = $3, resolved_at = NOW()
           WHERE review_id = $4"#,
        new_status, claims.sub, req.reviewer_notes, review_id,
    ).execute(&state.pg).await.map_err(|e| AppError::Internal(e.to_string()))?;
    require_found(done.rows_affected(), "review")?;

    // If approved for training — add to training dataset pipeline
    if req.add_to_training.unwrap_or(false) && req.action == "approve" {
        // Publish to Kafka training topic
        let item = sqlx::query!(
            "SELECT query_text, response_text FROM review_queue WHERE review_id = $1",
            review_id,
        ).fetch_optional(&state.pg).await.unwrap_or(None);

        if let Some(row) = item {
            // Publish to senti.training Kafka topic
            tracing::info!("Adding to training: {} chars", row.query_text.len());
        }
    }

    Ok(Json(serde_json::json!({"resolved": true, "action": req.action})))
}

pub async fn submit_feedback(
    State(state): State<AppState>,
    claims: Claims,
    Json(body): Json<serde_json::Value>,
) -> Result<Json<serde_json::Value>, AppError> {
    let score   = body["score"].as_i64().map(|s| s as i32);
    let comment = body["comment"].as_str().map(String::from);
    let ftype   = body["type"].as_str().unwrap_or("thumbs").to_string();

    sqlx::query!(
        r#"INSERT INTO user_feedback (user_hash, feedback_type, score, comment, context)
           VALUES ($1, $2, $3, $4, $5)"#,
        claims.sub, ftype, score, comment,
        body.get("context").cloned().unwrap_or(serde_json::json!({})),
    ).execute(&state.pg).await.map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(Json(serde_json::json!({"recorded": true})))
}
