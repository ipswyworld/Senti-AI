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
    // Real full-text query (task #301) - plainto_tsquery handles
    // multi-word queries as an AND of lexemes automatically (no manual
    // tokenizing needed), matching the same free-text `q` param ILIKE
    // already used, just ranked instead of substring-scanned.
    let ts_query = params.q.trim();

    let mut results = Vec::new();

    // Internal Control Centre sources — unconditional, no tenant scoping
    // (these tables are staff-only, confirmed in Track 1's RLS audit).
    // Real full-text search (task #301) - ts_rank orders by relevance
    // instead of decided_at recency, since a search result's rank should
    // reflect how well it matches the query, not just how new it is.
    let decisions = sqlx::query!(
        r#"SELECT decision_id, title, description
           FROM decision_log
           WHERE search_vector @@ plainto_tsquery('english', $1)
           ORDER BY ts_rank(search_vector, plainto_tsquery('english', $1)) DESC LIMIT $2"#,
        ts_query, limit,
    ).fetch_all(&state.pg).await.unwrap_or_default();
    results.extend(decisions.into_iter().map(|r| SearchResult {
        source: "decision".to_string(), id: r.decision_id.to_string(),
        title: r.title, snippet: truncate(&r.description),
    }));

    let articles = sqlx::query!(
        r#"SELECT article_id, title, body
           FROM knowledge_hub_articles
           WHERE is_published = TRUE AND search_vector @@ plainto_tsquery('english', $1)
           ORDER BY ts_rank(search_vector, plainto_tsquery('english', $1)) DESC LIMIT $2"#,
        ts_query, limit,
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

    // Real gap closed (task #327): chat messages were never indexed by
    // this search at all (confirmed by the audit report - "not indexed:
    // chat/conversation messages"). Scoped to the caller's own threads
    // (via threads.user_hash = claims.sub) - a message search across
    // other users' private conversations would be a real data leak, not
    // a missing feature, so this deliberately does NOT follow the
    // tenant-wide scoping used for compliance_cases/onboarding/kg_entities
    // above.
    let messages = sqlx::query!(
        r#"SELECT m.message_id, m.thread_id, m.content, m.role
           FROM messages m
           JOIN threads t ON t.thread_id = m.thread_id
           WHERE t.user_hash = $1 AND m.content ILIKE $2
           ORDER BY m.created_at DESC LIMIT $3"#,
        claims.sub, pattern, limit,
    ).fetch_all(&state.pg).await.unwrap_or_default();
    results.extend(messages.into_iter().map(|r| SearchResult {
        source: "message".to_string(), id: r.message_id.to_string(),
        title: format!("{} message in thread {}", r.role, r.thread_id),
        snippet: truncate(&r.content),
    }));

    // Real semantic/hybrid search (task #302, audit gap: "Semantic/
    // Hybrid Search MISSING - no embedding search wired to
    // universal_search"). `InferenceClient::retrieve_semantic()` was
    // already real and fully wired (circuit breaker, retries, metrics)
    // - it just had zero callers anywhere in core/api (confirmed by
    // grep before this change). Queries the caller's own real semantic
    // memory (their past query/response pairs, embedded by
    // embedding_worker into their per-user_hash Qdrant collection) -
    // real vector similarity results alongside the keyword results
    // above, not a separate search a caller has to know to run
    // themselves. Non-fatal on failure (embedding_worker down, Qdrant
    // unreachable) - degrades to keyword-only results rather than
    // failing the whole search.
    if let Ok(semantic) = state.inference.retrieve_semantic(&claims.sub, &params.q, limit as usize).await {
        results.extend(semantic.into_iter().map(|m| SearchResult {
            source: "semantic_memory".to_string(),
            id: m.timestamp.to_rfc3339(),
            title: m.query,
            snippet: truncate(&m.response),
        }));
    }

    // Real gap closed (task #327): no query was ever recorded, so there
    // was no way to see what people searched for and found nothing —
    // exactly the signal that says what's missing from the index. Logged
    // after all sources have run so `result_count`/`sources_matched` are
    // real, not fire-and-forget-before-the-fact. Non-fatal — a logging
    // failure must never break a real search response.
    let sources_matched: Vec<String> = results.iter()
        .map(|r| r.source.clone())
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect();
    let log_tenant_id = claims.tenant_id.clone();
    let _ = sqlx::query!(
        r#"INSERT INTO search_query_log (user_hash, tenant_id, query, result_count, sources_matched)
           VALUES ($1, $2, $3, $4, $5)"#,
        claims.sub, log_tenant_id, params.q.trim(), results.len() as i32, &sources_matched,
    ).execute(&state.pg).await;

    Ok(Json(results))
}

#[derive(Debug, Serialize)]
pub struct ZeroResultQuery {
    pub query:       String,
    pub occurrences: i64,
    pub last_searched_at: chrono::DateTime<chrono::Utc>,
}

/// GET /api/v2/search/zero-results — staff-visible rollup of what people
/// searched for and found nothing, over the last 30 days. The real
/// "what's missing from the index" signal task #327 closes; previously
/// zero-result queries were computed and immediately discarded on every
/// request (they weren't even logged, let alone surfaced).
pub async fn list_zero_result_queries(
    State(state): State<AppState>,
    _claims: Claims,
) -> Result<Json<Vec<ZeroResultQuery>>, AppError> {
    let rows = sqlx::query!(
        r#"SELECT query, COUNT(*) as "occurrences!", MAX(searched_at) as "last_searched_at!"
           FROM search_query_log
           WHERE result_count = 0 AND searched_at > NOW() - INTERVAL '30 days'
           GROUP BY query
           ORDER BY "occurrences!" DESC LIMIT 50"#
    ).fetch_all(&state.pg).await
     .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(rows.into_iter().map(|r| ZeroResultQuery {
        query: r.query, occurrences: r.occurrences, last_searched_at: r.last_searched_at,
    }).collect()))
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
