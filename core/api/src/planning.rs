// core/api/src/planning.rs
//
// Track 2 Wave 2.13: Planning & Execution Engine — first slice.
// Caller-specified goal decomposition (ordered sub-steps, optionally each
// bound to a real `core::tools::registry` tool) + sequential execution,
// built fresh rather than extending the dormant `swarms/missions` crate
// (see migration 20250101000030's header for why). LLM-driven automatic
// decomposition is real future work, not attempted here.

use axum::extract::{State, Path};
use axum::Json;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use std::collections::HashMap;
use senti_core::tools::executor::ToolExecutor;
use senti_core::tools::schema::{ToolInput, ToolCaller};
use crate::{AppState, error::AppError, auth::Claims};

#[derive(Debug, Deserialize)]
pub struct GoalStepInput {
    pub description: String,
    pub tool_name:   Option<String>,
    pub tool_params: Option<serde_json::Value>,
}

#[derive(Debug, Deserialize)]
pub struct CreateGoalPayload {
    pub description: String,
    pub steps:        Vec<GoalStepInput>,
    pub parent_goal_id: Option<Uuid>,
}

#[derive(Debug, Serialize)]
pub struct GoalStepView {
    pub step_id:        Uuid,
    pub sequence_order:  i32,
    pub description:     String,
    pub tool_name:       Option<String>,
    pub status:          String,
}

#[derive(Debug, Serialize)]
pub struct GoalView {
    pub goal_id:      Uuid,
    pub description:   String,
    pub status:        String,
    pub steps:         Vec<GoalStepView>,
}

/// Create a goal plus its ordered steps in one call — a goal with zero
/// steps is rejected (there's nothing to execute), rather than silently
/// creating an empty plan a caller might forget to populate.
pub async fn create_goal(
    State(state): State<AppState>,
    claims: Claims,
    Json(payload): Json<CreateGoalPayload>,
) -> Result<Json<GoalView>, AppError> {
    if payload.steps.is_empty() {
        return Err(AppError::Validation("A goal needs at least one step".to_string()));
    }

    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());
    let created_by = claims.sub.clone();
    let goal_id = Uuid::new_v4();

    sqlx::query!(
        r#"INSERT INTO goals (goal_id, tenant_id, parent_goal_id, description, created_by)
           VALUES ($1, $2, $3, $4, $5)"#,
        goal_id, tenant_id, payload.parent_goal_id, payload.description, created_by,
    )
    .execute(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    let mut steps = Vec::new();
    for (idx, step) in payload.steps.iter().enumerate() {
        let step_id = Uuid::new_v4();
        let sequence_order = idx as i32;
        let tool_params = step.tool_params.clone().unwrap_or_else(|| serde_json::json!({}));

        sqlx::query!(
            r#"INSERT INTO goal_steps (step_id, goal_id, tenant_id, sequence_order, description, tool_name, tool_params)
               VALUES ($1, $2, $3, $4, $5, $6, $7)"#,
            step_id, goal_id, tenant_id, sequence_order, step.description, step.tool_name, tool_params,
        )
        .execute(&state.pg)
        .await
        .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

        steps.push(GoalStepView {
            step_id, sequence_order, description: step.description.clone(),
            tool_name: step.tool_name.clone(), status: "pending".to_string(),
        });
    }

    Ok(Json(GoalView { goal_id, description: payload.description, status: "pending".to_string(), steps }))
}

pub async fn get_goal(
    State(state): State<AppState>,
    claims: Claims,
    Path(goal_id): Path<Uuid>,
) -> Result<Json<GoalView>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());

    let goal = sqlx::query!(
        "SELECT description, status FROM goals WHERE goal_id = $1 AND tenant_id = $2",
        goal_id, tenant_id,
    )
    .fetch_optional(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?
    .ok_or_else(|| AppError::NotFound(format!("Goal {} not found", goal_id)))?;

    let steps = sqlx::query!(
        r#"SELECT step_id, sequence_order, description, tool_name, status
           FROM goal_steps WHERE goal_id = $1 ORDER BY sequence_order ASC"#,
        goal_id,
    )
    .fetch_all(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?
    .into_iter()
    .map(|r| GoalStepView { step_id: r.step_id, sequence_order: r.sequence_order, description: r.description, tool_name: r.tool_name, status: r.status })
    .collect();

    Ok(Json(GoalView { goal_id, description: goal.description, status: goal.status, steps }))
}

/// Execute the next pending step in sequence order. A step bound to a
/// tool_name calls it via the real ToolExecutor (Track 1's live tool
/// system); a step with no tool_name is treated as a manual/human step —
/// marking it "completed" is the caller's job (via a separate manual
/// completion call, not built in this first slice) rather than this
/// engine assuming it auto-completes.
pub async fn execute_next_step(
    State(state): State<AppState>,
    claims: Claims,
    Path(goal_id): Path<Uuid>,
) -> Result<Json<GoalStepView>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());

    let step = sqlx::query!(
        r#"SELECT step_id, sequence_order, description, tool_name, tool_params
           FROM goal_steps
           WHERE goal_id = $1 AND tenant_id = $2 AND status = 'pending'
           ORDER BY sequence_order ASC LIMIT 1"#,
        goal_id, tenant_id,
    )
    .fetch_optional(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?
    .ok_or_else(|| AppError::NotFound(format!("No pending step for goal {}", goal_id)))?;

    sqlx::query!(
        "UPDATE goal_steps SET status = 'in_progress', started_at = NOW() WHERE step_id = $1",
        step.step_id,
    ).execute(&state.pg).await.map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;
    sqlx::query!(
        "UPDATE goals SET status = 'in_progress' WHERE goal_id = $1 AND status = 'pending'",
        goal_id,
    ).execute(&state.pg).await.map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    let final_status = if let Some(tool_name) = &step.tool_name {
        let params: HashMap<String, serde_json::Value> = serde_json::from_value(step.tool_params).unwrap_or_default();
        let tool_input = ToolInput { tool_name: tool_name.clone(), params, caller: ToolCaller::User };

        match ToolExecutor::execute(tool_input, Some(&state.pg)).await {
            Ok(output) if output.success => {
                sqlx::query!(
                    "UPDATE goal_steps SET status = 'completed', result = $1, completed_at = NOW() WHERE step_id = $2",
                    output.data, step.step_id,
                ).execute(&state.pg).await.map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;
                "completed"
            }
            Ok(output) => {
                let error = output.error.unwrap_or_else(|| "tool reported failure with no error message".to_string());
                sqlx::query!(
                    "UPDATE goal_steps SET status = 'failed', error = $1, completed_at = NOW() WHERE step_id = $2",
                    error, step.step_id,
                ).execute(&state.pg).await.map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;
                sqlx::query!("UPDATE goals SET status = 'failed' WHERE goal_id = $1", goal_id)
                    .execute(&state.pg).await.map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;
                "failed"
            }
            Err(e) => {
                let error = e.to_string();
                sqlx::query!(
                    "UPDATE goal_steps SET status = 'failed', error = $1, completed_at = NOW() WHERE step_id = $2",
                    error, step.step_id,
                ).execute(&state.pg).await.map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;
                sqlx::query!("UPDATE goals SET status = 'failed' WHERE goal_id = $1", goal_id)
                    .execute(&state.pg).await.map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;
                "failed"
            }
        }
    } else {
        // No tool bound — this is a manual step, left in_progress for a
        // human/another system to explicitly complete.
        "in_progress"
    };

    // If that was the last step and it completed, mark the whole goal done.
    if final_status == "completed" {
        let remaining = sqlx::query_scalar!(
            "SELECT COUNT(*) FROM goal_steps WHERE goal_id = $1 AND status != 'completed' AND status != 'skipped'",
            goal_id,
        ).fetch_one(&state.pg).await.map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;
        if remaining.unwrap_or(1) == 0 {
            sqlx::query!(
                "UPDATE goals SET status = 'completed', completed_at = NOW() WHERE goal_id = $1",
                goal_id,
            ).execute(&state.pg).await.map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;
        }
    }

    Ok(Json(GoalStepView {
        step_id: step.step_id, sequence_order: step.sequence_order,
        description: step.description, tool_name: step.tool_name,
        status: final_status.to_string(),
    }))
}
