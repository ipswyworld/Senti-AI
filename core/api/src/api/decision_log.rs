// core/api/src/api/decision_log.rs

use axum::{extract::{Path, Query, State}, http::StatusCode, response::IntoResponse, Json};
use serde_json::{json, Value};
use uuid::Uuid;
use crate::AppState;

pub async fn list_decisions(
    State(state): State<AppState>,
    Query(params): Query<std::collections::HashMap<String,String>>,
) -> impl IntoResponse {
    let db = &state.pg;
    let category = params.get("category");
    let rows = sqlx::query!(
        r#"SELECT decision_id, title, category, rationale, decided_at, related_tickets, tags FROM decision_log WHERE ($1::TEXT IS NULL OR category = $1)
           ORDER BY decided_at DESC LIMIT 50"#,
        category,
    ).fetch_all(db).await.unwrap_or_default();

    (StatusCode::OK, Json(json!({
        "decisions": rows.iter().map(|d| json!({
            "decision_id": d.decision_id, "title": d.title, "category": d.category,
            "rationale": d.rationale, "decided_at": d.decided_at,
            "related_tickets": d.related_tickets, "tags": d.tags,
        })).collect::<Vec<_>>()
    }))).into_response()
}

pub async fn create_decision(
    State(state): State<AppState>,
    Json(body): Json<Value>,
) -> impl IntoResponse {
    let db = &state.pg;
    let id = Uuid::new_v4();
    sqlx::query!(
        r#"INSERT INTO decision_log
           (decision_id, title, description, category, rationale, alternatives_considered, tags)
           VALUES ($1,$2,$3,$4,$5,$6,$7)"#,
        id,
        body["title"].as_str().unwrap_or(""),
        body["description"].as_str().unwrap_or(""),
        body["category"].as_str().unwrap_or("policy"),
        body["rationale"].as_str(),
        body["alternatives_considered"].as_str(),
        &body["tags"].as_array().map(|a| a.iter().filter_map(|v| v.as_str().map(String::from)).collect::<Vec<_>>()).unwrap_or_default(),
    ).execute(db).await.ok();

    (StatusCode::CREATED, Json(json!({"decision_id": id}))).into_response()
}
