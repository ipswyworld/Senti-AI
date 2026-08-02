// core/api/src/unified_registry.rs
//
// Track 2 [AI/LLM Infrastructure] #8: Model/Prompt/Capability Registry.
// See migrations/20250101000046_unified_registry.sql for the full design
// rationale - this is the catalog layer, not a second source of truth for
// anything a real registry (agents/registry, fee/registry, the in-memory
// Capability Registry, mcp_connections) already owns.

use axum::extract::{State, Path, Query};
use axum::Json;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use crate::{AppState, error::AppError, auth::Claims};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegistryEntry {
    pub entry_id:        Uuid,
    pub kind:             String,
    pub registry_key:      String,
    pub display_name:      String,
    pub source_registry:   String,
    pub tenant_id:        Option<String>,
    pub tags:              Vec<String>,
    pub metadata:          serde_json::Value,
    pub registered_at:     chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Deserialize)]
pub struct RegisterEntryPayload {
    pub kind:            String,
    pub registry_key:     String,
    pub display_name:     String,
    pub source_registry:  String,
    pub tags:             Option<Vec<String>>,
    pub metadata:         Option<serde_json::Value>,
}

/// A real registry calls this once it has something to catalog - e.g.
/// fee::registry::register() could call this HTTP endpoint (or a caller
/// wrapping it) right after registering a new formula, so the catalog
/// stays current without this table needing to poll every real registry
/// on a schedule. Idempotent via the migration's UNIQUE(kind,
/// registry_key, source_registry) - re-registering the same entry updates
/// display_name/tags/metadata rather than erroring or duplicating.
pub async fn register_entry(
    State(state): State<AppState>,
    claims: Claims,
    Json(payload): Json<RegisterEntryPayload>,
) -> Result<Json<RegistryEntry>, AppError> {
    let tenant_id = claims.tenant_id.clone();
    let tags = payload.tags.unwrap_or_default();
    let metadata = payload.metadata.unwrap_or_else(|| serde_json::json!({}));

    let row = sqlx::query!(
        r#"INSERT INTO unified_registry_entries
               (kind, registry_key, display_name, source_registry, tenant_id, tags, metadata)
           VALUES ($1, $2, $3, $4, $5, $6, $7)
           ON CONFLICT (kind, registry_key, source_registry) DO UPDATE SET
               display_name = EXCLUDED.display_name,
               tags         = EXCLUDED.tags,
               metadata     = EXCLUDED.metadata,
               updated_at   = NOW()
           RETURNING entry_id, kind, registry_key, display_name, source_registry, tenant_id,
                     tags, metadata, registered_at"#,
        payload.kind, payload.registry_key, payload.display_name, payload.source_registry,
        tenant_id, &tags, metadata,
    )
    .fetch_one(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(RegistryEntry {
        entry_id: row.entry_id, kind: row.kind, registry_key: row.registry_key,
        display_name: row.display_name, source_registry: row.source_registry,
        tenant_id: row.tenant_id, tags: row.tags,
        metadata: row.metadata, registered_at: row.registered_at,
    }))
}

#[derive(Debug, Deserialize)]
pub struct SearchQuery {
    pub kind: Option<String>,
    pub tag:  Option<String>,
    pub q:    Option<String>, // free-text match against display_name/registry_key
}

/// The actual "what capabilities/tools/agents/connectors exist" query
/// this whole registry exists to answer - one call across every kind of
/// entry, rather than a caller needing to know in advance which
/// underlying registry to ask. Global entries (tenant_id IS NULL, e.g.
/// most formulas/prompts) are always visible; tenant-scoped entries
/// (e.g. a specific MCP connection) only show for the requesting tenant -
/// the same visibility split platform_roles/workspace_templates already
/// use for global-vs-tenant-scoped catalog data elsewhere in this schema.
pub async fn search(
    State(state): State<AppState>,
    claims: Claims,
    Query(q): Query<SearchQuery>,
) -> Result<Json<Vec<RegistryEntry>>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());
    let like_pattern = q.q.as_ref().map(|s| format!("%{}%", s));

    let rows = sqlx::query!(
        r#"SELECT entry_id, kind, registry_key, display_name, source_registry, tenant_id,
                  tags, metadata, registered_at
           FROM unified_registry_entries
           WHERE (tenant_id IS NULL OR tenant_id = $1)
             AND ($2::TEXT IS NULL OR kind = $2)
             AND ($3::TEXT IS NULL OR $3 = ANY(tags))
             AND ($4::TEXT IS NULL OR display_name ILIKE $4 OR registry_key ILIKE $4)
           ORDER BY kind, display_name"#,
        tenant_id, q.kind, q.tag, like_pattern,
    )
    .fetch_all(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(rows.into_iter().map(|r| RegistryEntry {
        entry_id: r.entry_id, kind: r.kind, registry_key: r.registry_key,
        display_name: r.display_name, source_registry: r.source_registry,
        tenant_id: r.tenant_id, tags: r.tags,
        metadata: r.metadata, registered_at: r.registered_at,
    }).collect()))
}

/// One entry point per kind - "everything of kind X" - the common case a
/// caller usually wants (e.g. "every prompt") without constructing a
/// query-string search.
pub async fn list_by_kind(
    State(state): State<AppState>,
    claims: Claims,
    Path(kind): Path<String>,
) -> Result<Json<Vec<RegistryEntry>>, AppError> {
    search(State(state), claims, Query(SearchQuery { kind: Some(kind), tag: None, q: None })).await
}

/// Phase 5 real fix: the 41 Kenya-critical prompts at `registry/prompts/
/// *.md` were read at agent-hydration time (agent_invocation.rs's
/// PROMPT_RESOLVER, via PromptResolver::with_dirs) but never registered
/// into unified_registry_entries - so this catalog (the actual
/// "what prompts exist" query surface) couldn't see them at all, and a
/// caller of search()/list_by_kind("prompt") got zero rows despite 41
/// real files on disk. Called once at boot (same pattern as
/// SentiAgentSystem::boot() in main.rs), same idempotent
/// ON CONFLICT (kind, registry_key, source_registry) upsert
/// register_entry's HTTP path already uses, so re-running on every
/// restart just refreshes rows rather than duplicating them.
///
/// Non-fatal on individual file-read errors (logs and continues) -
/// one malformed prompt file shouldn't block the other 40 from being
/// cataloged, consistent with PromptResolver's own per-file fallback
/// discipline.
pub async fn sync_prompt_registry(pg: &sqlx::PgPool, registry_dir: &std::path::Path) -> usize {
    let prompts_dir = registry_dir.join("prompts");
    let Ok(entries) = std::fs::read_dir(&prompts_dir) else {
        tracing::warn!("sync_prompt_registry: no prompts dir at {}", prompts_dir.display());
        return 0;
    };

    let mut synced = 0usize;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("md") {
            continue;
        }
        let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else { continue };
        let registry_key = stem.to_string();

        // Display name: first '# ' heading if present, else a
        // title-cased version of the filename - honest fallback, not a
        // fabricated title.
        let display_name = std::fs::read_to_string(&path)
            .ok()
            .and_then(|content| {
                content.lines().find_map(|l| l.strip_prefix("# ").map(|h| h.trim().to_string()))
            })
            .unwrap_or_else(|| registry_key.replace('_', " "));

        let result = sqlx::query(
            r#"INSERT INTO unified_registry_entries
                   (kind, registry_key, display_name, source_registry, tenant_id, tags, metadata)
               VALUES ('prompt', $1, $2, 'registry/prompts', NULL, $3, $4)
               ON CONFLICT (kind, registry_key, source_registry) DO UPDATE SET
                   display_name = EXCLUDED.display_name,
                   tags         = EXCLUDED.tags,
                   metadata     = EXCLUDED.metadata,
                   updated_at   = NOW()"#,
        )
        .bind(&registry_key)
        .bind(&display_name)
        .bind(vec!["kenya-critical".to_string()])
        .bind(serde_json::json!({ "file_path": path.display().to_string() }))
        .execute(pg)
        .await;

        match result {
            Ok(_) => synced += 1,
            Err(e) => tracing::warn!("sync_prompt_registry: failed to upsert {}: {}", registry_key, e),
        }
    }

    tracing::info!("sync_prompt_registry: synced {} prompt(s) from {}", synced, prompts_dir.display());
    synced
}
