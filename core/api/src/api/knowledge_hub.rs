// core/api/src/api/knowledge_hub.rs

use axum::{extract::{Path, Query, State}, http::StatusCode, response::IntoResponse, Json};
use uuid::Uuid;
use serde_json::json;
use crate::AppState;

pub async fn search_knowledge_hub(
    State(state): State<AppState>,
    Query(params): Query<std::collections::HashMap<String,String>>,
) -> impl IntoResponse {
    let db = &state.pg;
    let q = params.get("q").cloned().unwrap_or_default();
    let rows = sqlx::query!(
        r#"SELECT article_id, title, category, department, tags FROM knowledge_hub_articles
           WHERE is_published = TRUE AND (title ILIKE $1 OR body ILIKE $1)
           ORDER BY view_count DESC LIMIT 20"#,
        format!("%{}%", q),
    ).fetch_all(db).await.unwrap_or_default();

    (StatusCode::OK, Json(json!({
        "articles": rows.iter().map(|a| json!({
            "article_id": a.article_id, "title": a.title, "category": a.category,
            "department": a.department, "tags": a.tags,
        })).collect::<Vec<_>>()
    }))).into_response()
}

pub async fn get_knowledge_article(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> impl IntoResponse {
    let db = &state.pg;
    sqlx::query!("UPDATE knowledge_hub_articles SET view_count = view_count + 1 WHERE article_id = $1", id)
        .execute(db).await.ok();

    match sqlx::query!("SELECT article_id, title, body, category, tags, updated_at FROM knowledge_hub_articles WHERE article_id = $1", id)
        .fetch_optional(db).await {
        Ok(Some(a)) => (StatusCode::OK, Json(json!({
            "article_id": a.article_id, "title": a.title, "body": a.body,
            "category": a.category, "tags": a.tags, "updated_at": a.updated_at,
        }))).into_response(),
        _ => (StatusCode::NOT_FOUND, Json(json!({"error":"not_found"}))).into_response(),
    }
}
