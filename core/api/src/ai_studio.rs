// core/api/src/ai_studio.rs
// Track 2 Wave 5: AI Studio — no-code agent builder, generalizing Wave
// 3.21's hardcoded Digital Worker persona registry into something a
// caller can create without a code change (studio_agents table).
use axum::extract::{State, Path};
use axum::Json;
use serde::Deserialize;
use uuid::Uuid;
use crate::{AppState, error::AppError, auth::Claims};

#[derive(Debug, Deserialize)]
pub struct CreateStudioAgentPayload {
    pub agent_key:        String,
    pub display_name:      String,
    pub description:       Option<String>,
    pub system_prompt:      Option<String>,
    pub allowed_tools:      Vec<String>,
    pub trigger_keywords:   Vec<String>,
}

pub async fn create_agent(
    State(state): State<AppState>,
    claims: Claims,
    Json(payload): Json<CreateStudioAgentPayload>,
) -> Result<Json<serde_json::Value>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());
    let created_by = claims.sub.clone();
    let agent_id = Uuid::new_v4();

    // Validate every allowed_tool actually exists in the live tool
    // registry — an AI Studio agent granted access to a nonexistent tool
    // name is a silent dead end at execution time otherwise.
    let unknown: Vec<&String> = payload.allowed_tools.iter()
        .filter(|t| senti_core::tools::registry::TOOL_REGISTRY.get(t.as_str()).is_none())
        .collect();
    if !unknown.is_empty() {
        return Err(AppError::Validation(format!("Unknown tool name(s): {:?}", unknown)));
    }

    sqlx::query!(
        r#"INSERT INTO studio_agents (agent_id, tenant_id, agent_key, display_name, description, system_prompt, allowed_tools, trigger_keywords, created_by)
           VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)"#,
        agent_id, tenant_id, payload.agent_key, payload.display_name, payload.description,
        payload.system_prompt, &payload.allowed_tools, &payload.trigger_keywords, created_by,
    )
    .execute(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(serde_json::json!({ "agent_id": agent_id, "status": "created" })))
}

pub async fn list_agents(
    State(state): State<AppState>,
    claims: Claims,
) -> Result<Json<Vec<serde_json::Value>>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());
    let rows = sqlx::query!(
        r#"SELECT agent_id, agent_key, display_name, allowed_tools, is_active
           FROM studio_agents WHERE tenant_id = $1 ORDER BY created_at DESC"#,
        tenant_id,
    )
    .fetch_all(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(rows.into_iter().map(|r| serde_json::json!({
        "agent_id": r.agent_id, "agent_key": r.agent_key, "display_name": r.display_name,
        "allowed_tools": r.allowed_tools, "is_active": r.is_active,
    })).collect()))
}

pub async fn deactivate_agent(
    State(state): State<AppState>,
    _claims: Claims,
    Path(agent_id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, AppError> {
    sqlx::query!("UPDATE studio_agents SET is_active = FALSE WHERE agent_id = $1", agent_id)
        .execute(&state.pg).await.map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;
    Ok(Json(serde_json::json!({ "agent_id": agent_id, "status": "deactivated" })))
}
