// core/api/src/api/knowledge_hub.rs
//
// Real gap closed (task #332): this file was read-only (search + a
// view-count bump) — confirmed by grep before writing this, there was no
// INSERT or content-mutating UPDATE anywhere for knowledge_hub_articles.
// A knowledge base with no way to author or edit an article through the
// API is not a knowledge base, just a fixed seed dataset. Adds real
// create/update/archive handlers using the table's own pre-existing
// `version` column (bumped on every content edit, per its own comment in
// the migration) rather than fabricating a separate versioning system.

use axum::{extract::{Path, Query, State}, http::StatusCode, response::IntoResponse, Json};
use uuid::Uuid;
use serde::Deserialize;
use serde_json::json;
use crate::{AppState, error::AppError, auth::Claims};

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

#[derive(Debug, Deserialize)]
pub struct CreateArticleRequest {
    pub title:      String,
    pub body:       String,
    pub category:   String,
    pub department: Option<String>,
    pub tags:       Option<Vec<String>>,
}

/// POST /api/v2/knowledge-hub/articles — staff-only authoring. Created
/// unpublished by default (`is_published = FALSE`) — a new article
/// shouldn't appear in search results until someone explicitly publishes
/// it, matching this codebase's general "no silent live content" bias
/// (e.g. knowledge_hub_articles.is_published already gates search()).
pub async fn create_knowledge_article(
    State(state): State<AppState>,
    claims: Claims,
    Json(req): Json<CreateArticleRequest>,
) -> Result<impl IntoResponse, AppError> {
    if claims.tier != "staff" {
        return Err(AppError::Auth("Authoring knowledge base articles requires staff authentication".to_string()));
    }
    if req.title.trim().is_empty() || req.body.trim().is_empty() || req.category.trim().is_empty() {
        return Err(AppError::Validation("title, body, and category are required".to_string()));
    }

    let tags = req.tags.unwrap_or_default();
    let row = sqlx::query!(
        r#"INSERT INTO knowledge_hub_articles (title, body, category, department, tags, is_published)
           VALUES ($1, $2, $3, $4, $5, FALSE)
           RETURNING article_id, version, is_published"#,
        req.title, req.body, req.category, req.department, &tags,
    )
    .fetch_one(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(json!({
        "article_id": row.article_id, "version": row.version, "is_published": row.is_published,
    })))
}

#[derive(Debug, Deserialize)]
pub struct UpdateArticleRequest {
    pub title:        Option<String>,
    pub body:          Option<String>,
    pub category:      Option<String>,
    pub department:    Option<String>,
    pub tags:          Option<Vec<String>>,
    pub is_published:  Option<bool>,
}

/// PATCH /api/v2/knowledge-hub/articles/:id — staff-only edit. Bumps the
/// article's real `version` column whenever title/body/category actually
/// changes (a pure publish/unpublish toggle or metadata tweak doesn't
/// count as a new content version).
pub async fn update_knowledge_article(
    State(state): State<AppState>,
    claims: Claims,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateArticleRequest>,
) -> Result<impl IntoResponse, AppError> {
    if claims.tier != "staff" {
        return Err(AppError::Auth("Editing knowledge base articles requires staff authentication".to_string()));
    }

    let content_changed = req.title.is_some() || req.body.is_some() || req.category.is_some();
    let version_bump: i32 = if content_changed { 1 } else { 0 };

    let row = sqlx::query!(
        r#"UPDATE knowledge_hub_articles SET
               title        = COALESCE($2, title),
               body         = COALESCE($3, body),
               category     = COALESCE($4, category),
               department   = COALESCE($5, department),
               tags         = COALESCE($6, tags),
               is_published = COALESCE($7, is_published),
               version      = version + $8,
               updated_at   = NOW()
           WHERE article_id = $1
           RETURNING article_id, version, is_published"#,
        id, req.title, req.body, req.category, req.department,
        req.tags.as_deref(), req.is_published, version_bump,
    )
    .fetch_optional(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?
    .ok_or_else(|| AppError::NotFound("Article not found".to_string()))?;

    Ok(Json(json!({
        "article_id": row.article_id, "version": row.version, "is_published": row.is_published,
    })))
}

/// POST /api/v2/knowledge-hub/articles/:id/archive — soft-delete via
/// unpublish, matching this codebase's general no-hard-delete convention
/// for content records (e.g. compliance cases, scheduled goals).
pub async fn archive_knowledge_article(
    State(state): State<AppState>,
    claims: Claims,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    if claims.tier != "staff" {
        return Err(AppError::Auth("Archiving knowledge base articles requires staff authentication".to_string()));
    }

    let result = sqlx::query!(
        r#"UPDATE knowledge_hub_articles SET is_published = FALSE, updated_at = NOW() WHERE article_id = $1"#,
        id,
    )
    .execute(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound("Article not found".to_string()));
    }
    Ok(Json(json!({ "article_id": id, "is_published": false })))
}
