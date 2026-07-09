// core/api/src/semantic_commands.rs
// Track 2 Wave 5: Semantic Command System — natural-language-executable
// commands ("Pay salaries," "Close books"), resolving to either the
// Automation & Workflow Engine (Wave 2.12) or Planning Engine (Wave
// 2.13), beyond the existing navigation-only command_palette_actions.
use axum::extract::State;
use axum::Json;
use serde::Deserialize;
use crate::{AppState, error::AppError, auth::Claims};

#[derive(Debug, Deserialize)]
pub struct ResolveCommandPayload {
    pub phrase: String,
}

/// Simple substring match against registered phrase_patterns — the same
/// pragmatic scope as brain::intent::keywords' fallback classifier (Track
/// 1), not a full NLU stack. Returns the matched command's action so the
/// caller can invoke workflows::start_workflow or planning::create_goal
/// directly with it.
pub async fn resolve_command(
    State(state): State<AppState>,
    claims: Claims,
    Json(payload): Json<ResolveCommandPayload>,
) -> Result<Json<serde_json::Value>, AppError> {
    let tenant_id = claims.tenant_id.clone();
    let phrase_lower = payload.phrase.to_lowercase();

    let rows = sqlx::query!(
        r#"SELECT command_id, phrase_patterns, action_type, action_ref, requires_approval
           FROM semantic_commands WHERE tenant_id IS NULL OR tenant_id = $1"#,
        tenant_id,
    )
    .fetch_all(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    for row in rows {
        if row.phrase_patterns.iter().any(|p| phrase_lower.contains(&p.to_lowercase())) {
            return Ok(Json(serde_json::json!({
                "matched": true,
                "command_id": row.command_id,
                "action_type": row.action_type,
                "action_ref": row.action_ref,
                "requires_approval": row.requires_approval,
            })));
        }
    }

    Ok(Json(serde_json::json!({ "matched": false })))
}

#[derive(Debug, Deserialize)]
pub struct RegisterCommandPayload {
    pub phrase_patterns:   Vec<String>,
    pub action_type:       String,
    pub action_ref:        String,
    pub requires_approval: Option<bool>,
}

pub async fn register_command(
    State(state): State<AppState>,
    claims: Claims,
    Json(payload): Json<RegisterCommandPayload>,
) -> Result<Json<serde_json::Value>, AppError> {
    let tenant_id = claims.tenant_id.clone();
    let command_id = uuid::Uuid::new_v4();

    sqlx::query!(
        r#"INSERT INTO semantic_commands (command_id, tenant_id, phrase_patterns, action_type, action_ref, requires_approval)
           VALUES ($1, $2, $3, $4, $5, $6)"#,
        command_id, tenant_id, &payload.phrase_patterns, payload.action_type, payload.action_ref,
        payload.requires_approval.unwrap_or(false),
    )
    .execute(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(serde_json::json!({ "command_id": command_id, "status": "registered" })))
}
