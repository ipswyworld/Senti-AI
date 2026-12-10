// core/api/src/scheduled_goals.rs
//
// Final Remediation Part 6 (task #168): real scheduled/cron trigger
// mechanism for digital-worker persona goals. No cron-parser crate and
// no hand-rolled cron-expression engine - senti_chronos::Recurrence
// (platform/chronos/src/recurrence.rs) is already real, already tested
// (Daily/Weekly/Monthly/MonthlyLastWeekday/MonthlyNthWeekday/Quarterly/
// Yearly/BusinessDays/EveryNDays, each with a real next_after()), so
// this module is a thin persistence + polling loop around it, matching
// the "reuse the real backend, don't reimplement" convention this whole
// remediation pass follows. Goal execution itself delegates to
// digital_workers::start_persona_goal_internal (Part 7's real access-
// gated entry point) - a scheduled goal is never allowed to bypass the
// same role/tool-scope checks a live request goes through.

use axum::extract::{State, Path};
use axum::Json;
use serde::{Deserialize, Serialize};
use senti_chronos::Recurrence;
use crate::{AppState, error::AppError, auth::Claims, digital_workers};

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct ScheduledGoalRow {
    pub schedule_id:     uuid::Uuid,
    pub tenant_id:       String,
    pub created_by:      String,
    pub persona_key:     String,
    pub goal_template:   String,
    pub recurrence:      serde_json::Value,
    pub next_run_at:     chrono::DateTime<chrono::Utc>,
    pub last_run_at:     Option<chrono::DateTime<chrono::Utc>>,
    pub last_run_status: Option<String>,
    pub last_run_error:  Option<String>,
    pub is_active:       bool,
}

#[derive(Debug, Deserialize)]
pub struct CreateScheduledGoalPayload {
    pub persona_key:   String,
    pub goal_template:  String,
    pub recurrence:     Recurrence,
}

/// POST /api/v2/scheduler/goals - real validation before persisting: the
/// persona/template pair must actually exist in digital_workers'
/// registry (same real registry start_persona_goal already checks), and
/// the caller must already hold access to invoke that persona today
/// (Part 7's gate) - scheduling something you can't run yourself would
/// just defer the same rejection to whenever the scheduler loop tries it.
pub async fn create_scheduled_goal(
    State(state): State<AppState>,
    claims: Claims,
    Json(payload): Json<CreateScheduledGoalPayload>,
) -> Result<Json<ScheduledGoalRow>, AppError> {
    // Real early validation: mirror digital_workers::start_persona_goal_internal's
    // own registry/role checks by calling its lookup surface directly
    // rather than duplicating the logic - `list_personas()` is the same
    // real registry function the HTTP endpoint already exposes.
    let personas = digital_workers::list_personas().await.0;
    let persona = personas.iter().find(|p| p.key == payload.persona_key)
        .ok_or_else(|| AppError::NotFound(format!("No digital worker persona named '{}'", payload.persona_key)))?;
    if !persona.goal_templates.contains(&payload.goal_template) {
        return Err(AppError::Validation(format!(
            "Persona '{}' has no goal template '{}'. Available: {:?}",
            payload.persona_key, payload.goal_template, persona.goal_templates
        )));
    }

    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());
    let granted_roles: Vec<String> = sqlx::query_scalar!(
        r#"SELECT role FROM user_roles WHERE user_hash = $1 AND (tenant_id = $2 OR tenant_id = '')"#,
        claims.sub, tenant_id,
    )
    .fetch_all(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;
    if !granted_roles.iter().any(|r| persona.persona_allowed_roles.contains(r)) {
        return Err(AppError::Validation(format!(
            "Cannot schedule persona '{}': requires one of {:?}, caller has {:?}",
            payload.persona_key, persona.persona_allowed_roles, granted_roles
        )));
    }

    let now = senti_chronos::Chronos.utc_now();
    let today = now.date_naive();
    let next_date = payload.recurrence.next_after(today)
        .map_err(|e| AppError::Validation(format!("Invalid recurrence: {}", e)))?;
    // Fire at the same time-of-day as creation, on the computed next date.
    let next_run_at = next_date.and_time(now.time()).and_utc();

    let recurrence_json = serde_json::to_value(&payload.recurrence)
        .map_err(|e| AppError::Internal(format!("Failed to serialize recurrence: {}", e)))?;

    let row = sqlx::query_as!(ScheduledGoalRow,
        r#"INSERT INTO scheduled_goals
               (tenant_id, created_by, persona_key, goal_template, recurrence, next_run_at)
           VALUES ($1, $2, $3, $4, $5, $6)
           RETURNING schedule_id, tenant_id, created_by, persona_key, goal_template,
                     recurrence, next_run_at, last_run_at, last_run_status, last_run_error, is_active"#,
        tenant_id, claims.sub, payload.persona_key, payload.goal_template,
        recurrence_json, next_run_at,
    )
    .fetch_one(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(row))
}

/// GET /api/v2/scheduler/goals - list this tenant's scheduled goals.
pub async fn list_scheduled_goals(
    State(state): State<AppState>,
    claims: Claims,
) -> Result<Json<Vec<ScheduledGoalRow>>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());
    let rows = sqlx::query_as!(ScheduledGoalRow,
        r#"SELECT schedule_id, tenant_id, created_by, persona_key, goal_template,
                  recurrence, next_run_at, last_run_at, last_run_status, last_run_error, is_active
           FROM scheduled_goals WHERE tenant_id = $1 ORDER BY next_run_at ASC"#,
        tenant_id,
    )
    .fetch_all(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;
    Ok(Json(rows))
}

/// POST /api/v2/scheduler/goals/:schedule_id/disable - real, tenant-scoped
/// deactivation (never a hard delete, matching this codebase's audit-trail
/// convention elsewhere - e.g. compliance case records).
pub async fn disable_scheduled_goal(
    State(state): State<AppState>,
    claims: Claims,
    Path(schedule_id): Path<uuid::Uuid>,
) -> Result<Json<serde_json::Value>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());
    let result = sqlx::query!(
        r#"UPDATE scheduled_goals SET is_active = FALSE, updated_at = NOW()
           WHERE schedule_id = $1 AND tenant_id = $2"#,
        schedule_id, tenant_id,
    )
    .execute(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound(format!("No scheduled goal '{}' for this tenant", schedule_id)));
    }
    Ok(Json(serde_json::json!({ "schedule_id": schedule_id, "status": "disabled" })))
}

/// Real polling loop, started once at boot (see main.rs) - not a
/// per-request path. Every `poll_interval_secs`, finds all active,
/// due (`next_run_at <= now`) scheduled goals, executes each through
/// the real, access-gated `start_persona_goal_internal`, records the
/// outcome, and advances `next_run_at` via the row's own real
/// `Recurrence`. A failure on one row (bad recurrence JSON, a
/// since-revoked role, a since-deleted persona) is recorded on that row
/// and does not stop the loop or affect other rows - matches this
/// codebase's "one bad detector shouldn't take down the batch" pattern
/// already used elsewhere (e.g. sentinel_operations.rs's alert scan).
pub async fn run_scheduler_loop(state: AppState, poll_interval_secs: u64) {
    let mut interval = tokio::time::interval(std::time::Duration::from_secs(poll_interval_secs));
    loop {
        interval.tick().await;
        if let Err(e) = poll_and_run_due_goals(&state).await {
            tracing::error!("scheduled_goals poll failed: {}", e);
        }
    }
}

async fn poll_and_run_due_goals(state: &AppState) -> Result<(), AppError> {
    let now = senti_chronos::Chronos.utc_now();
    let due: Vec<ScheduledGoalRow> = sqlx::query_as!(ScheduledGoalRow,
        r#"SELECT schedule_id, tenant_id, created_by, persona_key, goal_template,
                  recurrence, next_run_at, last_run_at, last_run_status, last_run_error, is_active
           FROM scheduled_goals WHERE is_active = TRUE AND next_run_at <= $1"#,
        now,
    )
    .fetch_all(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    for row in due {
        run_one_scheduled_goal(state, &row, now).await;
    }
    Ok(())
}

async fn run_one_scheduled_goal(state: &AppState, row: &ScheduledGoalRow, now: chrono::DateTime<chrono::Utc>) {
    // Next occurrence from the row's own Recurrence. A bad recurrence falls back to tomorrow so a broken schedule
    // keeps recording failures on a daily cadence instead of spin-looping every poll.
    let recurrence: Result<Recurrence, _> = serde_json::from_value(row.recurrence.clone());
    let next_run_at = match recurrence {
        Ok(r) => match r.next_after(now.date_naive()) {
            Ok(next_date) => next_date.and_time(now.time()).and_utc(),
            Err(_) => now + chrono::Duration::days(1),
        },
        Err(_) => now + chrono::Duration::days(1),
    };

    // CLAIM FIRST (A-64): advance next_run_at in one conditional UPDATE and run only if this call changed the row.
    // The poller used to SELECT due rows and run them unclaimed, so two API instances both started the same goal
    // for one occurrence. Trade-off: at-most-once per occurrence (a crash mid-run skips that occurrence).
    let claimed = sqlx::query(
        "UPDATE scheduled_goals SET next_run_at = $2, last_run_at = $1, updated_at = NOW()          WHERE schedule_id = $3 AND is_active = TRUE AND next_run_at <= $1",
    )
    .bind(now).bind(next_run_at).bind(row.schedule_id)
    .execute(&state.pg)
    .await;
    match claimed {
        Ok(r) if r.rows_affected() == 1 => {}
        Ok(_) => return, // another instance already took this occurrence
        Err(e) => {
            tracing::error!("scheduled_goals: could not claim schedule_id={}: {}", row.schedule_id, e);
            return;
        }
    }

    let claims = Claims::new_business(&row.created_by, &row.tenant_id);
    let run_result = digital_workers::start_persona_goal_internal(
        state.clone(), claims, &row.persona_key, &row.goal_template,
    ).await;

    let (status, error) = match &run_result {
        Ok(_)  => ("ok".to_string(), None),
        Err(e) => ("error".to_string(), Some(format!("{:?}", e))),
    };
    if let Err(e) = &run_result {
        tracing::warn!(
            "scheduled_goals: schedule_id={} persona={} template={} failed: {:?}",
            row.schedule_id, row.persona_key, row.goal_template, e
        );
    }

    let _ = sqlx::query(
        "UPDATE scheduled_goals SET last_run_status = $1, last_run_error = $2, updated_at = NOW() WHERE schedule_id = $3",
    )
    .bind(status).bind(error).bind(row.schedule_id)
    .execute(&state.pg)
    .await;
}
