// core/api/src/ai_studio.rs
// Track 2 Wave 5: AI Studio — no-code agent builder, generalizing Wave
// 3.21's hardcoded Digital Worker persona registry into something a
// caller can create without a code change (studio_agents table).
use axum::extract::{State, Path};
use axum::Json;
use serde::Deserialize;
use uuid::Uuid;
use crate::{AppState, error::AppError, auth::Claims};

/// Studio agents belong to a workspace. Tenant-less (personal) callers used to fall back to the shared literal
/// "personal", so every personal user could list, read, edit and test every other personal user's agents (A-63).
/// Invoking already required a workspace; now every studio route does.
fn studio_tenant(claims: &Claims) -> Result<String, AppError> {
    claims.tenant_id.clone().filter(|t| !t.is_empty())
        .ok_or_else(|| AppError::Forbidden("Studio agents need a business or institutional workspace".to_string()))
}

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
    let tenant_id = studio_tenant(&claims)?;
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
    if let Some(problem) = payload.allowed_tools.iter().find_map(|t| crate::agent_governance::studio_tool_problem(t, &claims.tier)) {
        return Err(AppError::Forbidden(problem));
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
    let tenant_id = studio_tenant(&claims)?;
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
    claims: Claims,
    Path(agent_id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, AppError> {
    // Scoped to the caller's workspace: this used to deactivate any workspace's agent given its id.
    let tenant_id = studio_tenant(&claims)?;
    let done = sqlx::query!("UPDATE studio_agents SET is_active = FALSE WHERE agent_id = $1 AND tenant_id = $2", agent_id, tenant_id)
        .execute(&state.pg).await.map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;
    if done.rows_affected() == 0 {
        return Err(AppError::NotFound(format!("studio agent {} not found", agent_id)));
    }
    Ok(Json(serde_json::json!({ "agent_id": agent_id, "status": "deactivated" })))
}

pub async fn get_agent(
    State(state): State<AppState>,
    claims: Claims,
    Path(agent_id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, AppError> {
    let tenant_id = studio_tenant(&claims)?;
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
    let tenant_id = studio_tenant(&claims)?;

    if let Some(tools) = &payload.allowed_tools {
        let unknown: Vec<&String> = tools.iter()
            .filter(|t| senti_core::tools::registry::TOOL_REGISTRY.get(t.as_str()).is_none())
            .collect();
        if !unknown.is_empty() {
            return Err(AppError::Validation(format!("Unknown tool name(s): {:?}", unknown)));
        }
        if let Some(problem) = tools.iter().find_map(|t| crate::agent_governance::studio_tool_problem(t, &claims.tier)) {
            return Err(AppError::Forbidden(problem));
        }
    }

    let result = sqlx::query!(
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

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound(format!("studio agent {} not found", agent_id)));
    }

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
    let tenant_id = studio_tenant(&claims)?;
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

#[derive(Debug, Deserialize)]
pub struct InvokeStudioAgentPayload {
    pub input: String,
}

/// POST /api/v2/studio/agents/:id/invoke: run a tenant-authored agent (they were previously reachable only for a
/// keyword preview). It goes through the SAME governed loop as platform agents: daily token budget, bounded steps,
/// approval gate (money tools are always held), audit trail. Needs a real workspace; tools are re-checked against the
/// CALLER's tier at invocation, because the agent may have been authored by someone with a higher one.
pub async fn invoke_studio_agent(
    State(state): State<AppState>,
    claims: Claims,
    Path(agent_id): Path<Uuid>,
    Json(payload): Json<InvokeStudioAgentPayload>,
) -> Result<(axum::http::StatusCode, Json<serde_json::Value>), AppError> {
    use senti_agent_base::execution::{run_agent_turn, AgentTask};
    let tenant_id = studio_tenant(&claims)?;
    if payload.input.trim().is_empty() {
        return Err(AppError::Validation("input is required".to_string()));
    }

    let row = sqlx::query!(
        "SELECT agent_key, display_name, description, system_prompt, allowed_tools FROM studio_agents WHERE agent_id = $1 AND tenant_id = $2 AND is_active = TRUE",
        agent_id, tenant_id,
    )
    .fetch_optional(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?
    .ok_or_else(|| AppError::NotFound(format!("active studio agent {} not found", agent_id)))?;

    let (bound, withheld): (Vec<String>, Vec<String>) = row.allowed_tools.iter().cloned()
        .partition(|t| crate::agent_governance::studio_tool_problem(t, &claims.tier).is_none());

    let mut prompt = row.system_prompt.clone().unwrap_or_else(|| format!(
        "You are {}, an assistant created by this workspace.{}",
        row.display_name, row.description.as_deref().map(|d| format!(" {d}")).unwrap_or_default()
    ));
    if bound.is_empty() {
        prompt.push_str("\n\nYou have no tools: answer directly from the information you were given.");
    } else {
        prompt.push_str(&format!(
            "\n\nYou have access to these real tools: {}. To use one, respond with exactly one line in the form:\nTOOL_CALL: <tool_key> <json_params>\nYou will be given the real result and can then answer or call another tool. Never invent a tool result.",
            bound.join(", ")
        ));
    }
    prompt.push_str("\n\nNever invent numbers, dates, or facts you were not given. If you don't know something, say so plainly.");

    let label = format!("studio:{}", row.agent_key);
    let (governance, tenant_key) = crate::agent_governance::begin_governed_run(&state, &claims, &label, false, &[]).await?;
    let llm = crate::agent_bridge::InferenceLlmPort::new(state.inference.clone());
    let tools = crate::agent_bridge::ExecutorToolPort::new(state.pg.clone(), claims.sub.clone());
    let task = AgentTask {
        input: payload.input, tenant_id: Some(tenant_id), mission_id: None,
        actor: Some(claims.sub.clone()), governance: Some(governance), memory: None,
    };
    let output = run_agent_turn(&prompt, &task, &bound, &llm, &tools).await
        .map_err(|e| match e {
            senti_agent_base::errors::AgentError::Runtime => AppError::ServiceUnavailable("The AI model is not available right now. Please try again shortly.".to_string()),
            other => AppError::Internal(format!("studio agent failed: {:?}", other)),
        })?;

    let (status, Json(mut body)) = crate::agent_governance::finish_governed_run(&state, &claims, &label, &tenant_key, &output).await?;
    body["tools_withheld"] = serde_json::json!(withheld);
    Ok((status, Json(body)))
}

/// A-63 (3): studio agents saved before `studio_tool_problem` existed may still list tools no tenant agent may hold
/// (internal `team.*`/`platform.*` tools, action-tier tools, or names that are no longer registered). They are
/// already withheld at invoke; this removes them from the stored rows once at startup, so listings stop showing
/// them and nothing depends on the invoke-time filter alone. Judged at the most permissive tenant tier
/// (institutional): a tool refused even there is refused for every tenant. Each removal is logged for audit.
pub async fn sweep_disallowed_studio_tools(pg: sqlx::PgPool) {
    let rows: Vec<(Uuid, String, String, Vec<String>)> = match sqlx::query_as(
        "SELECT agent_id, tenant_id, agent_key, allowed_tools FROM studio_agents WHERE cardinality(allowed_tools) > 0",
    )
    .fetch_all(&pg)
    .await
    {
        Ok(r) => r,
        Err(e) => {
            tracing::error!(error = %e, "studio tool sweep: could not read studio_agents");
            return;
        }
    };
    let mut cleaned = 0usize;
    for (agent_id, tenant_id, agent_key, tools) in rows {
        let (keep, drop): (Vec<String>, Vec<String>) = tools.into_iter()
            .partition(|t| crate::agent_governance::studio_tool_problem(t, "institutional").is_none());
        if drop.is_empty() {
            continue;
        }
        match sqlx::query("UPDATE studio_agents SET allowed_tools = $2 WHERE agent_id = $1")
            .bind(agent_id).bind(&keep)
            .execute(&pg).await
        {
            Ok(_) => {
                cleaned += 1;
                tracing::warn!(%agent_id, tenant = %tenant_id, agent = %agent_key, removed = ?drop,
                               "studio tool sweep: removed tools a tenant agent may not hold");
            }
            Err(e) => tracing::error!(error = %e, %agent_id, "studio tool sweep: update failed"),
        }
    }
    tracing::info!(agents_cleaned = cleaned, "studio tool sweep finished");
}
