// core/api/src/universal_search.rs
//
// Track 2 Wave 2.16: Universal Search — first slice. Extends the existing
// Command Palette (`command_palette.rs`, already does real cross-entity
// fuzzy search over decision_log/agent_registry_cache) into a genuinely
// cross-source index: decision_log, knowledge_hub_articles, work_tasks
// (internal Control Centre sources, unconditional), plus
// compliance_cases, customer_onboarding, kg_entities (tenant-scoped
// business data from Track 1/Track 2 Wave 1.7, filtered by the caller's
// tenant). ILIKE-based matching, not a dedicated search engine — a real
// first slice, not the full "semantic/vector search aggregation across
// chat/email/invoices/ERP/spreadsheets" the backlog eventually wants
// (that needs the knowledge ingestion pipelines from Track 2 Data/
// Analytics #3, which don't exist yet either).

use axum::extract::{State, Query};
use axum::Json;
use serde::{Deserialize, Serialize};
use crate::{AppState, error::AppError, auth::Claims};

#[derive(Debug, Serialize)]
pub struct SearchResult {
    pub source:   String, // decision|knowledge_article|task|compliance_case|onboarding|kg_entity
    pub id:        String,
    pub title:     String,
    pub snippet:   String,
}

#[derive(Debug, Deserialize)]
pub struct SearchQuery {
    pub q:     String,
    pub limit: Option<i64>,
}

pub async fn search(
    State(state): State<AppState>,
    claims: Claims,
    Query(params): Query<SearchQuery>,
) -> Result<Json<Vec<SearchResult>>, AppError> {
    if params.q.trim().len() < 2 {
        return Ok(Json(vec![]));
    }
    let pattern = format!("%{}%", params.q.trim());
    let limit = params.limit.unwrap_or(10).clamp(1, 50);
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());

    let mut results = Vec::new();

    // Internal Control Centre sources — unconditional, no tenant scoping
    // (these tables are staff-only, confirmed in Track 1's RLS audit).
    let decisions = sqlx::query!(
        r#"SELECT decision_id, title, description FROM decision_log
           WHERE title ILIKE $1 OR description ILIKE $1
           ORDER BY decided_at DESC LIMIT $2"#,
        pattern, limit,
    ).fetch_all(&state.pg).await.unwrap_or_default();
    results.extend(decisions.into_iter().map(|r| SearchResult {
        source: "decision".to_string(), id: r.decision_id.to_string(),
        title: r.title, snippet: truncate(&r.description),
    }));

    let articles = sqlx::query!(
        r#"SELECT article_id, title, body FROM knowledge_hub_articles
           WHERE is_published = TRUE AND (title ILIKE $1 OR body ILIKE $1)
           ORDER BY view_count DESC LIMIT $2"#,
        pattern, limit,
    ).fetch_all(&state.pg).await.unwrap_or_default();
    results.extend(articles.into_iter().map(|r| SearchResult {
        source: "knowledge_article".to_string(), id: r.article_id.to_string(),
        title: r.title, snippet: truncate(&r.body),
    }));

    let tasks = sqlx::query!(
        r#"SELECT task_id, title, description FROM work_tasks
           WHERE title ILIKE $1 OR description ILIKE $1
           ORDER BY due_at ASC NULLS LAST LIMIT $2"#,
        pattern, limit,
    ).fetch_all(&state.pg).await.unwrap_or_default();
    results.extend(tasks.into_iter().map(|r| SearchResult {
        source: "task".to_string(), id: r.task_id.to_string(),
        title: r.title, snippet: truncate(&r.description.unwrap_or_default()),
    }));

    // Tenant-scoped business sources.
    let cases = sqlx::query!(
        r#"SELECT case_id, subject_ref, case_type, status FROM compliance_cases
           WHERE tenant_id = $1 AND (subject_ref ILIKE $2 OR case_type ILIKE $2)
           ORDER BY opened_at DESC LIMIT $3"#,
        tenant_id, pattern, limit,
    ).fetch_all(&state.pg).await.unwrap_or_default();
    results.extend(cases.into_iter().map(|r| SearchResult {
        source: "compliance_case".to_string(), id: r.case_id.to_string(),
        title: format!("{} case: {}", r.case_type, r.subject_ref),
        snippet: format!("status: {}", r.status),
    }));

    let onboardings = sqlx::query!(
        r#"SELECT onboarding_id, customer_ref, full_name, status FROM customer_onboarding
           WHERE tenant_id = $1 AND (customer_ref ILIKE $2 OR full_name ILIKE $2)
           ORDER BY created_at DESC LIMIT $3"#,
        tenant_id, pattern, limit,
    ).fetch_all(&state.pg).await.unwrap_or_default();
    results.extend(onboardings.into_iter().map(|r| SearchResult {
        source: "onboarding".to_string(), id: r.onboarding_id.to_string(),
        title: format!("Onboarding: {}", r.full_name),
        snippet: format!("status: {}", r.status),
    }));

    let entities = sqlx::query!(
        r#"SELECT entity_id, entity_type, name FROM kg_entities
           WHERE tenant_id = $1 AND name ILIKE $2
           ORDER BY updated_at DESC LIMIT $3"#,
        tenant_id, pattern, limit,
    ).fetch_all(&state.pg).await.unwrap_or_default();
    results.extend(entities.into_iter().map(|r| SearchResult {
        source: "kg_entity".to_string(), id: r.entity_id.to_string(),
        title: r.name, snippet: format!("type: {}", r.entity_type),
    }));

    Ok(Json(results))
}

fn truncate(s: &str) -> String {
    // char_indices-based truncation, not a raw byte-index slice — a raw
    // `&s[..160]` would panic if byte 160 lands mid multi-byte UTF-8
    // character, a real risk given this platform's Swahili/Sheng content.
    match s.char_indices().nth(160) {
        Some((byte_idx, _)) => format!("{}...", &s[..byte_idx]),
        None => s.to_string(),
    }
}
