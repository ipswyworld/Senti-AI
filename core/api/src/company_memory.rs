// core/api/src/company_memory.rs
//
// Track 2 Wave 3.22: Company Memory — organizational knowledge graph
// first slice, built on Wave 1.7's kg_entities/kg_relationships (same
// substrate as World Model, not a separate store). `decision_log` and
// `knowledge_hub_articles` (Control Centre, already real/DB-backed) are
// the source data; this module's job is linking them into the graph so
// relationships between decisions/articles/departments become queryable
// (via `knowledge_graph::get_neighbors`/`find_path`), not re-storing the
// content itself.
//
// Unblocks the Wave 0.2-deferred `company_memory` nav-section fix in
// WorkstationLayout.tsx — that fix was held back specifically because
// Company Memory didn't exist yet; now it does (this first slice).

use axum::extract::{State, Path};
use axum::Json;
use uuid::Uuid;
use crate::{AppState, error::AppError, auth::Claims};

/// Link a decision_log entry into the org knowledge graph as a
/// `kg_entities` row (entity_type='decision'), tagged by its category —
/// idempotent via kg_entities' canonical_key dedup (Wave 1.7), so
/// re-linking an already-linked decision is a safe no-op.
pub async fn link_decision(
    State(state): State<AppState>,
    claims: Claims,
    Path(decision_id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "org".to_string());

    let decision = sqlx::query!(
        "SELECT title, category, tags FROM decision_log WHERE decision_id = $1",
        decision_id,
    )
    .fetch_optional(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?
    .ok_or_else(|| AppError::NotFound(format!("Decision {} not found", decision_id)))?;

    let canonical_key = format!("decision:{}", decision_id);
    let existing = sqlx::query!(
        r#"SELECT entity_id FROM kg_entities WHERE tenant_id = $1 AND entity_type = 'decision' AND canonical_key = $2"#,
        tenant_id, canonical_key,
    ).fetch_optional(&state.pg).await.map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    let entity_id = if let Some(row) = existing {
        row.entity_id
    } else {
        let entity_id = Uuid::new_v4();
        let properties = serde_json::json!({ "category": decision.category, "tags": decision.tags, "decision_id": decision_id });
        sqlx::query!(
            r#"INSERT INTO kg_entities (entity_id, tenant_id, entity_type, name, canonical_key, properties, source)
               VALUES ($1, $2, 'decision', $3, $4, $5, 'decision_log')"#,
            entity_id, tenant_id, decision.title, canonical_key, properties,
        ).execute(&state.pg).await.map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;
        entity_id
    };

    Ok(Json(serde_json::json!({ "entity_id": entity_id, "decision_id": decision_id, "linked": true })))
}

/// Same pattern for a knowledge_hub_articles entry.
pub async fn link_knowledge_article(
    State(state): State<AppState>,
    claims: Claims,
    Path(article_id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "org".to_string());

    let article = sqlx::query!(
        "SELECT title, category, department FROM knowledge_hub_articles WHERE article_id = $1",
        article_id,
    )
    .fetch_optional(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?
    .ok_or_else(|| AppError::NotFound(format!("Article {} not found", article_id)))?;

    let canonical_key = format!("article:{}", article_id);
    let existing = sqlx::query!(
        r#"SELECT entity_id FROM kg_entities WHERE tenant_id = $1 AND entity_type = 'knowledge_article' AND canonical_key = $2"#,
        tenant_id, canonical_key,
    ).fetch_optional(&state.pg).await.map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    let entity_id = if let Some(row) = existing {
        row.entity_id
    } else {
        let entity_id = Uuid::new_v4();
        let properties = serde_json::json!({ "category": article.category, "department": article.department, "article_id": article_id });
        sqlx::query!(
            r#"INSERT INTO kg_entities (entity_id, tenant_id, entity_type, name, canonical_key, properties, source)
               VALUES ($1, $2, 'knowledge_article', $3, $4, $5, 'knowledge_hub_articles')"#,
            entity_id, tenant_id, article.title, canonical_key, properties,
        ).execute(&state.pg).await.map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;
        entity_id
    };

    Ok(Json(serde_json::json!({ "entity_id": entity_id, "article_id": article_id, "linked": true })))
}

/// Every organizational-memory entity (decisions + knowledge articles)
/// linked into the graph so far — the "browse company memory" view.
pub async fn list_memory_entities(
    State(state): State<AppState>,
    claims: Claims,
) -> Result<Json<Vec<crate::knowledge_graph::Entity>>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "org".to_string());

    let rows = sqlx::query_as!(crate::knowledge_graph::Entity,
        r#"SELECT entity_id, tenant_id, entity_type, name, canonical_key, properties, source,
                  confidence as "confidence: f32"
           FROM kg_entities
           WHERE tenant_id = $1 AND entity_type IN ('decision', 'knowledge_article')
           ORDER BY updated_at DESC LIMIT 100"#,
        tenant_id,
    )
    .fetch_all(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(rows))
}
