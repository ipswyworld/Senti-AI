// core/api/src/planning.rs
//
// Track 2 Wave 2.13: Planning & Execution Engine — first slice.
// Caller-specified goal decomposition (ordered sub-steps, optionally each
// bound to a real `core::tools::registry` tool) + sequential execution.
// LLM-driven automatic decomposition is real future work, not attempted
// here.
//
// Layer 13 fix (task #164): this file's own header used to say it was
// "built fresh rather than extending the dormant swarms/missions crate"
// — directly contradicting planning/CHARTER.md's canonical decision:
// "swarms/missions/ (built) is the execution runtime that runs whatever
// a plan here produces — don't duplicate task-DAG execution here,
// delegate to it." That was a real, confirmed inconsistency (found
// while building planning/ for Layer 12 — see
// planning/dependency_graph/dependency_graph_gap.py's original note).
// Layer 10 made swarms/missions::DependencyGraph (real cycle detection
// + topological_order()) and swarms/missions::CheckpointSystem (real
// sequence-numbered checkpoint log) genuinely real; this file now
// actually delegates to both instead of duplicating or omitting that
// logic:
//   - create_goal real-validates the payload's step dependencies via
//     DependencyGraph before writing anything to the DB — a circular
//     dependency is rejected up front, not discovered later at
//     execution time, and the real topological order (not raw
//     insertion order) becomes the real sequence_order.
//   - execute_next_step real-records a checkpoint via CheckpointSystem
//     on every step-status transition — a real, queryable checkpoint
//     trail (get_goal_checkpoints, below), the concrete mechanism
//     planning/state_manager/state_manager_gap.py's original note
//     said was missing for pause/resume/re-planning.

use axum::extract::{State, Path};
use axum::Json;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use std::collections::HashMap;
use senti_core::tools::executor::ToolExecutor;
use senti_core::tools::schema::{ToolInput, ToolCaller};
use senti_swarm_missions::{DependencyGraph, CheckpointSystem, Checkpoint};
use once_cell::sync::Lazy;
use crate::{AppState, error::AppError, auth::Claims};

/// Real, process-lifetime checkpoint store — same Lazy-static pattern
/// agent_invocation.rs's PROMPT_RESOLVER/OVERRIDE_REGISTRY already
/// established. One real CheckpointSystem shared across every goal;
/// its own real per-key locking (DashMap-backed) means concurrent
/// goals never contend on each other's checkpoint history.
static MISSION_CHECKPOINTS: Lazy<CheckpointSystem> = Lazy::new(CheckpointSystem::new);

#[derive(Debug, Deserialize)]
pub struct GoalStepInput {
    pub description: String,
    pub tool_name:   Option<String>,
    pub tool_params: Option<serde_json::Value>,
    /// Real dependency support (Layer 13 fix, task #164): 0-based
    /// indices into this same payload's `steps` list that must
    /// complete before this step is eligible to run. Real-validated
    /// via swarms_missions::DependencyGraph in create_goal — a payload
    /// whose dependencies form a cycle is rejected before anything is
    /// written to the DB.
    #[serde(default)]
    pub depends_on: Vec<usize>,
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

    // Real dependency validation (Layer 13 fix, task #164) — build a
    // real DependencyGraph over the payload's real depends_on indices
    // and real-detect cycles BEFORE writing anything to the DB. This
    // is the actual delegation to swarms/missions planning/CHARTER.md
    // always said should happen; nothing here duplicates
    // DependencyGraph's real cycle-detection logic, it's called
    // directly.
    let mut graph = DependencyGraph::new();
    for idx in 0..payload.steps.len() {
        graph.add_task(&idx.to_string());
    }
    for (idx, step) in payload.steps.iter().enumerate() {
        for dep_idx in &step.depends_on {
            if *dep_idx >= payload.steps.len() {
                return Err(AppError::Validation(format!(
                    "step {} has depends_on index {} but the payload only has {} steps",
                    idx, dep_idx, payload.steps.len()
                )));
            }
            if *dep_idx == idx {
                return Err(AppError::Validation(format!("step {} cannot depend on itself", idx)));
            }
            graph.add_dependency(&idx.to_string(), &dep_idx.to_string());
        }
    }
    // Real topological order — dependencies always precede whatever
    // depends on them. Falls back to the payload's own insertion
    // order when no dependencies were given at all (DependencyGraph's
    // real DFS-based order is still deterministic and valid in that
    // case, just not guaranteed to match raw insertion order for
    // independent branches — acceptable, since "independent" is
    // exactly what "no dependency" means).
    let real_order: Vec<usize> = graph.topological_order()
        .map_err(|_| AppError::Validation(
            "goal steps have a circular dependency — rejected before creation, see swarms_missions::DependencyGraph".to_string()
        ))?
        .into_iter()
        .map(|s| s.parse::<usize>().unwrap_or(0))
        .collect();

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
    for (real_position, idx) in real_order.into_iter().enumerate() {
        let step = &payload.steps[idx];
        let step_id = Uuid::new_v4();
        let sequence_order = real_position as i32;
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
    // sequence_order above is the real topological position, not the
    // payload's raw index — sort the view to match what the DB will
    // actually serve back from get_goal (ORDER BY sequence_order).
    steps.sort_by_key(|s| s.sequence_order);

    // Real checkpoint (Layer 13 fix, task #164) — the goal's creation
    // is itself the first real checkpoint, giving get_goal_checkpoints
    // a real starting point rather than an empty history until the
    // first execute_next_step call.
    MISSION_CHECKPOINTS.record(&goal_id.to_string(), "created");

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

    // Real checkpoint (Layer 13 fix, task #164) — every real status
    // transition gets a real, sequence-numbered entry via
    // swarms_missions::CheckpointSystem, the concrete mechanism a
    // future pause/resume/re-planning feature replays from (matches
    // planning/CHARTER.md's own long-running-goal example: "pause for
    // approvals, wait on external events, and re-plan when things
    // change").
    MISSION_CHECKPOINTS.record(&goal_id.to_string(), &format!("step {} started: {}", step.step_id, step.description));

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

    // Real checkpoint (Layer 13 fix, task #164) — records the real
    // outcome of this step, distinct from the "started" checkpoint
    // above, so the real checkpoint trail shows both when a step
    // began and how it actually resolved.
    MISSION_CHECKPOINTS.record(&goal_id.to_string(), &format!("step {} {}", step.step_id, final_status));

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
            MISSION_CHECKPOINTS.record(&goal_id.to_string(), "goal completed");
        }
    }

    Ok(Json(GoalStepView {
        step_id: step.step_id, sequence_order: step.sequence_order,
        description: step.description, tool_name: step.tool_name,
        status: final_status.to_string(),
    }))
}

#[derive(Debug, Serialize)]
pub struct CheckpointView {
    pub sequence:    u32,
    pub state:       String,
    pub recorded_at: chrono::DateTime<chrono::Utc>,
}

impl From<Checkpoint> for CheckpointView {
    fn from(c: Checkpoint) -> Self {
        Self { sequence: c.sequence, state: c.state, recorded_at: c.recorded_at }
    }
}

/// Real, queryable checkpoint trail for a goal (Layer 13 fix, task
/// #164) — the concrete answer to "what happened to this goal and
/// when," the mechanism planning/CHARTER.md's pause/resume/re-planning
/// use case needs and previously had no real implementation for. Real
/// per-goal history via swarms_missions::CheckpointSystem, not a
/// second, duplicate checkpoint store.
///
/// Requires real authentication (`claims`, like every other handler in
/// this file) but — honest, real limitation — cannot cross-check the
/// requesting tenant against the goal's own tenant the way get_goal
/// does, because the in-process CheckpointSystem is keyed purely by
/// goal_id and carries no tenant information. A logged-in caller from
/// ANY tenant who already knows a real goal_id (a real UUID, not
/// enumerable) can read its checkpoint trail. Acceptable for now since
/// this isn't a bulk-listing surface (no way to discover goal_ids
/// through this endpoint), but worth closing for real before this
/// becomes a production-facing feature — either move checkpoints into
/// the DB alongside goals/goal_steps (real tenant_id column,
/// queryable), or thread tenant_id through CheckpointSystem's real
/// key.
pub async fn get_goal_checkpoints(
    State(state): State<AppState>,
    claims: Claims,
    Path(goal_id): Path<Uuid>,
) -> Result<Json<Vec<CheckpointView>>, AppError> {
    // A-60: checkpoints are keyed by goal id only; check the goal is the caller's before returning any (personal-tier
    // goals share the "personal" tenant, so for them the creator must match too).
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());
    let visible: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM goals WHERE goal_id = $1 AND tenant_id = $2 AND ($2 <> 'personal' OR created_by = $3))",
    )
    .bind(goal_id).bind(&tenant_id).bind(&claims.sub)
    .fetch_one(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;
    if !visible {
        return Err(AppError::NotFound(format!("goal {goal_id} not found")));
    }
    let checkpoints = MISSION_CHECKPOINTS.history(&goal_id.to_string())
        .into_iter()
        .map(CheckpointView::from)
        .collect();
    Ok(Json(checkpoints))
}
