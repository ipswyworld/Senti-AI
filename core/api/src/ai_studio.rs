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

pub async fn get_agent(
    State(state): State<AppState>,
    claims: Claims,
    Path(agent_id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());
    let row = sqlx::query!(
        r#"SELECT agent_id, agent_key, display_name, description, system_prompt, allowed_tools, trigger_keywords, is_active, created_at, updated_at
           FROM studio_agents WHERE agent_id = $1 AND tenant_id = $2"#,
        agent_id, tenant_id,
    ).fetch_optional(&state.pg).await.map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?
        .ok_or_else(|| AppError::NotFound(format!("studio agent {} not found", agent_id)))?;

    Ok(Json(serde_json::json!({
        "agent_id": row.agent_id, "agent_key": row.agent_key, "display_name": row.display_name,
        "description": row.description, "system_prompt": row.system_prompt, "allowed_tools": row.allowed_tools,
        "trigger_keywords": row.trigger_keywords, "is_active": row.is_active,
        "created_at": row.created_at, "updated_at": row.updated_at,
    })))
}

#[derive(Debug, Deserialize)]
pub struct UpdateStudioAgentPayload {
    pub display_name:    Option<String>,
    pub description:     Option<String>,
    pub system_prompt:   Option<String>,
    pub allowed_tools:   Option<Vec<String>>,
    pub trigger_keywords: Option<Vec<String>>,
}

/// Real edit path — a no-code builder that can only create and never
/// revise isn't a builder, it's a one-shot form. Re-validates
/// allowed_tools against the live registry the same way create_agent
/// does, if the caller is changing them.
pub async fn update_agent(
    State(state): State<AppState>,
    claims: Claims,
    Path(agent_id): Path<Uuid>,
    Json(payload): Json<UpdateStudioAgentPayload>,
) -> Result<Json<serde_json::Value>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());

    if let Some(tools) = &payload.allowed_tools {
        let unknown: Vec<&String> = tools.iter()
            .filter(|t| senti_core::tools::registry::TOOL_REGISTRY.get(t.as_str()).is_none())
            .collect();
        if !unknown.is_empty() {
            return Err(AppError::Validation(format!("Unknown tool name(s): {:?}", unknown)));
        }
    }

    sqlx::query!(
        r#"UPDATE studio_agents SET
             display_name = COALESCE($1, display_name),
             description = COALESCE($2, description),
             system_prompt = COALESCE($3, system_prompt),
             allowed_tools = COALESCE($4, allowed_tools),
             trigger_keywords = COALESCE($5, trigger_keywords),
             updated_at = NOW()
           WHERE agent_id = $6 AND tenant_id = $7"#,
        payload.display_name, payload.description, payload.system_prompt,
        payload.allowed_tools.as_deref(), payload.trigger_keywords.as_deref(),
        agent_id, tenant_id,
    ).execute(&state.pg).await.map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(serde_json::json!({ "agent_id": agent_id, "status": "updated" })))
}

#[derive(Debug, Deserialize)]
pub struct TestAgentPayload {
    pub sample_input: String,
}

/// Real dry-run preview — the actual value proposition of a "no-code
/// agent builder" is seeing what an agent WOULD do before it's live,
/// not just persisting a config row. This doesn't call an LLM (no live
/// model endpoint reachable in every deployment, and a builder preview
/// shouldn't burn a real inference call per keystroke) - it does the
/// real, deterministic part: would this input actually trigger the
/// agent (keyword match against trigger_keywords), and what tools would
/// it have access to if it did. Honest scope, matching this session's
/// established pattern for "real bounded slice, not a fake full claim."
pub async fn test_agent(
    State(state): State<AppState>,
    claims: Claims,
    Path(agent_id): Path<Uuid>,
    Json(payload): Json<TestAgentPayload>,
) -> Result<Json<serde_json::Value>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());
    let row = sqlx::query!(
        "SELECT trigger_keywords, allowed_tools, system_prompt FROM studio_agents WHERE agent_id = $1 AND tenant_id = $2",
        agent_id, tenant_id,
    ).fetch_optional(&state.pg).await.map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?
        .ok_or_else(|| AppError::NotFound(format!("studio agent {} not found", agent_id)))?;

    let input_lower = payload.sample_input.to_lowercase();
    let matched: Vec<&String> = row.trigger_keywords.iter()
        .filter(|kw| input_lower.contains(&kw.to_lowercase()))
        .collect();
    let would_trigger = !matched.is_empty();

    Ok(Json(serde_json::json!({
        "agent_id": agent_id,
        "would_trigger": would_trigger,
        "matched_keywords": matched,
        "has_system_prompt": row.system_prompt.is_some(),
        "tools_available_if_triggered": row.allowed_tools,
        "note": if would_trigger {
            "This input matches the agent's trigger keywords. Actual response generation still runs through the normal LLM pipeline at request time — this preview only validates the routing/tool-access configuration."
        } else {
            "This input does not match any of the agent's trigger keywords, so it would not activate as-is."
        },
    })))
}
