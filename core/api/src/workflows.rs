// core/api/src/workflows.rs
//
// Track 2 Wave 2.12: Automation & Workflow Engine — first slice. Persists
// `senti_core::state_machine` instances (Wave 1.6) across requests, with
// a small registry of real, named workflow definitions rather than
// requiring every workflow to be authored via a not-yet-built admin UI.
// `invoice_processing` is the exact example workflows/CHARTER.md itself
// names ("invoice -> OCR -> approval -> post -> pay -> notify ->
// archive").

use axum::extract::{State, Path};
use axum::Json;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use std::collections::HashMap;
use senti_core::state_machine::{StateMachineDefinition, StateMachineInstance, Transition};
use senti_chronos::Recurrence;
use crate::{AppState, error::AppError, auth::Claims};

fn invoice_processing_definition() -> StateMachineDefinition {
    StateMachineDefinition {
        name: "invoice_processing".to_string(),
        states: vec![
            "uploaded", "ocr_extracting", "pending_approval",
            "approved", "rejected", "posted", "paid", "notified", "archived",
        ].into_iter().map(String::from).collect(),
        initial_state: "uploaded".to_string(),
        terminal_states: vec!["rejected".to_string(), "archived".to_string()],
        transitions: vec![
            Transition { from: "uploaded".into(), event: "ocr_complete".into(), to: "pending_approval".into(), guard: None },
            Transition { from: "pending_approval".into(), event: "approve".into(), to: "approved".into(), guard: Some("under_approval_threshold".into()) },
            Transition { from: "pending_approval".into(), event: "reject".into(), to: "rejected".into(), guard: None },
            Transition { from: "approved".into(), event: "post_to_gl".into(), to: "posted".into(), guard: None },
            Transition { from: "posted".into(), event: "pay".into(), to: "paid".into(), guard: None },
            Transition { from: "paid".into(), event: "notify".into(), to: "notified".into(), guard: None },
            Transition { from: "notified".into(), event: "archive".into(), to: "archived".into(), guard: None },
        ],
    }
}

fn compliance_case_definition() -> StateMachineDefinition {
    // Mirrors the status values `compliance_cases.status` (Track 1) already
    // uses (open/investigating/escalated/closed) as an explicit state
    // machine, so future automation (e.g. auto-escalating a case idle too
    // long) has real transitions to drive instead of ad hoc status updates.
    StateMachineDefinition {
        name: "compliance_case".to_string(),
        states: vec!["open", "investigating", "escalated", "closed"].into_iter().map(String::from).collect(),
        initial_state: "open".to_string(),
        terminal_states: vec!["closed".to_string()],
        transitions: vec![
            Transition { from: "open".into(), event: "assign".into(), to: "investigating".into(), guard: None },
            Transition { from: "investigating".into(), event: "escalate".into(), to: "escalated".into(), guard: None },
            Transition { from: "investigating".into(), event: "resolve".into(), to: "closed".into(), guard: None },
            Transition { from: "escalated".into(), event: "resolve".into(), to: "closed".into(), guard: None },
        ],
    }
}

fn security_incident_response_definition() -> StateMachineDefinition {
    // SOC playbook — Security/Governance Center completion pass. Triggered
    // automatically when security_center.rs raises a new security_alerts
    // row (e.g. an auth_failure_burst), reusing this same Automation &
    // Workflow Engine rather than building a second execution mechanism
    // for incident response specifically.
    StateMachineDefinition {
        name: "security_incident_response".to_string(),
        states: vec![
            "detected", "notified", "under_review", "escalated", "contained", "closed", "false_positive_closed",
        ].into_iter().map(String::from).collect(),
        initial_state: "detected".to_string(),
        terminal_states: vec!["closed".to_string(), "false_positive_closed".to_string()],
        transitions: vec![
            Transition { from: "detected".into(), event: "notify".into(), to: "notified".into(), guard: None },
            Transition { from: "notified".into(), event: "begin_review".into(), to: "under_review".into(), guard: None },
            Transition { from: "under_review".into(), event: "confirm_false_positive".into(), to: "false_positive_closed".into(), guard: None },
            Transition { from: "under_review".into(), event: "escalate".into(), to: "escalated".into(), guard: None },
            Transition { from: "escalated".into(), event: "contain".into(), to: "contained".into(), guard: None },
            Transition { from: "contained".into(), event: "close".into(), to: "closed".into(), guard: None },
        ],
    }
}

fn workflow_registry() -> HashMap<&'static str, StateMachineDefinition> {
    let mut m = HashMap::new();
    m.insert("invoice_processing", invoice_processing_definition());
    m.insert("compliance_case", compliance_case_definition());
    m.insert("security_incident_response", security_incident_response_definition());
    m
}

/// Callable directly (not through the axum handler) by anything that
/// needs to start a workflow as a side effect of its own logic — e.g.
/// security_center.rs's SIEM correlation raising a new alert and wanting
/// to kick off the security_incident_response playbook immediately,
/// mirroring the same "call the handler function directly" pattern
/// digital_workers.rs already established for calling into
/// planning::create_goal.
pub async fn start_workflow_internal(
    pg: &sqlx::PgPool, tenant_id: &str, started_by: &str,
    definition_name: &str, context: serde_json::Value,
) -> Result<Uuid, AppError> {
    let registry = workflow_registry();
    let definition = registry.get(definition_name)
        .ok_or_else(|| AppError::NotFound(format!("No workflow definition named '{}'", definition_name)))?;

    let instance = StateMachineInstance::new(definition)
        .map_err(|e| AppError::Validation(e.to_string()))?;

    let instance_id = Uuid::new_v4();
    sqlx::query!(
        r#"INSERT INTO workflow_instances (instance_id, tenant_id, definition_name, current_state, context, started_by)
           VALUES ($1, $2, $3, $4, $5, $6)"#,
        instance_id, tenant_id, definition_name, instance.current_state, context, started_by,
    )
    .execute(pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(instance_id)
}

#[derive(Debug, Deserialize)]
pub struct StartWorkflowPayload {
    pub definition_name: String,
    pub context:          Option<serde_json::Value>,
}

#[derive(Debug, Serialize)]
pub struct WorkflowInstanceView {
    pub instance_id:     Uuid,
    pub definition_name: String,
    pub current_state:   String,
    pub available_events: Vec<String>,
    pub is_terminal:      bool,
}

pub async fn start_workflow(
    State(state): State<AppState>,
    claims: Claims,
    Json(payload): Json<StartWorkflowPayload>,
) -> Result<Json<WorkflowInstanceView>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());
    let started_by = claims.sub.clone();

    let registry = workflow_registry();
    let definition = registry.get(payload.definition_name.as_str())
        .ok_or_else(|| AppError::NotFound(format!(
            "No workflow definition named '{}'. Known: {}",
            payload.definition_name, registry.keys().cloned().collect::<Vec<_>>().join(", ")
        )))?;

    let instance = StateMachineInstance::new(definition)
        .map_err(|e| AppError::Validation(e.to_string()))?;

    let instance_id = Uuid::new_v4();
    let context = payload.context.unwrap_or_else(|| serde_json::json!({}));

    sqlx::query!(
        r#"INSERT INTO workflow_instances (instance_id, tenant_id, definition_name, current_state, context, started_by)
           VALUES ($1, $2, $3, $4, $5, $6)"#,
        instance_id, tenant_id, payload.definition_name, instance.current_state, context, started_by,
    )
    .execute(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(WorkflowInstanceView {
        instance_id,
        definition_name: payload.definition_name,
        current_state: instance.current_state.clone(),
        available_events: instance.available_events(definition),
        is_terminal: instance.is_terminal(definition),
    }))
}

#[derive(Debug, Deserialize)]
pub struct AdvanceWorkflowPayload {
    pub event: String,
}

pub async fn advance_workflow(
    State(state): State<AppState>,
    claims: Claims,
    Path(instance_id): Path<Uuid>,
    Json(payload): Json<AdvanceWorkflowPayload>,
) -> Result<Json<WorkflowInstanceView>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());
    let actor = claims.sub.clone();

    let row = sqlx::query!(
        r#"SELECT definition_name, current_state, context FROM workflow_instances
           WHERE instance_id = $1 AND tenant_id = $2"#,
        instance_id, tenant_id,
    )
    .fetch_optional(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?
    .ok_or_else(|| AppError::NotFound(format!("Workflow instance {} not found", instance_id)))?;

    let registry = workflow_registry();
    let definition = registry.get(row.definition_name.as_str())
        .ok_or_else(|| AppError::Internal(format!("Workflow instance references unknown definition '{}'", row.definition_name)))?;

    let mut instance = StateMachineInstance {
        definition_name: row.definition_name.clone(),
        current_state: row.current_state.clone(),
        history: Vec::new(), // full history lives in workflow_transition_history, not reloaded here
        context: serde_json::from_value(row.context).unwrap_or_default(),
    };

    let from_state = instance.current_state.clone();
    let now = senti_chronos::Chronos.utc_now();
    let new_state = instance.apply_event(definition, &payload.event, Some(&actor), now)
        .map_err(|e| AppError::Validation(e.to_string()))?
        .to_string();

    sqlx::query!(
        r#"UPDATE workflow_instances SET current_state = $1, updated_at = NOW() WHERE instance_id = $2"#,
        new_state, instance_id,
    )
    .execute(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    sqlx::query!(
        r#"INSERT INTO workflow_transition_history (instance_id, from_state, event, to_state, actor)
           VALUES ($1, $2, $3, $4, $5)"#,
        instance_id, from_state, payload.event, new_state, actor,
    )
    .execute(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(WorkflowInstanceView {
        instance_id,
        definition_name: row.definition_name,
        current_state: new_state,
        available_events: instance.available_events(definition),
        is_terminal: instance.is_terminal(definition),
    }))
}

pub async fn get_workflow(
    State(state): State<AppState>,
    claims: Claims,
    Path(instance_id): Path<Uuid>,
) -> Result<Json<WorkflowInstanceView>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());

    let row = sqlx::query!(
        r#"SELECT definition_name, current_state FROM workflow_instances
           WHERE instance_id = $1 AND tenant_id = $2"#,
        instance_id, tenant_id,
    )
    .fetch_optional(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?
    .ok_or_else(|| AppError::NotFound(format!("Workflow instance {} not found", instance_id)))?;

    let registry = workflow_registry();
    let definition = registry.get(row.definition_name.as_str())
        .ok_or_else(|| AppError::Internal(format!("Workflow instance references unknown definition '{}'", row.definition_name)))?;

    let instance = StateMachineInstance {
        definition_name: row.definition_name.clone(),
        current_state: row.current_state.clone(),
        history: Vec::new(),
        context: HashMap::new(),
    };

    Ok(Json(WorkflowInstanceView {
        instance_id,
        definition_name: row.definition_name,
        current_state: row.current_state,
        available_events: instance.available_events(definition),
        is_terminal: instance.is_terminal(definition),
    }))
}

// ── SCHEDULED WORKFLOW TRIGGERS (real gap #328) ──────────────────
//
// Mirrors scheduled_goals.rs's real cron mechanism exactly (same
// senti_chronos::Recurrence engine, same poll-and-advance loop shape)
// rather than building a second cron implementation — the only previous
// trigger for these state machines was manual HTTP start or the one
// hardcoded event-based call from security_center.rs. This closes the
// "no cron/schedule trigger for generic (non-persona) workflows" gap.

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct WorkflowScheduleRow {
    pub schedule_id:      Uuid,
    pub tenant_id:        String,
    pub created_by:       String,
    pub definition_name:  String,
    pub context_template: serde_json::Value,
    pub recurrence:       serde_json::Value,
    pub next_run_at:      chrono::DateTime<chrono::Utc>,
    pub last_run_at:      Option<chrono::DateTime<chrono::Utc>>,
    pub last_run_status:  Option<String>,
    pub last_run_error:   Option<String>,
    pub last_instance_id: Option<Uuid>,
    pub is_active:        bool,
}

#[derive(Debug, Deserialize)]
pub struct CreateWorkflowSchedulePayload {
    pub definition_name:  String,
    pub context_template: Option<serde_json::Value>,
    pub recurrence:       Recurrence,
}

/// POST /api/v2/workflows/schedules — validates the definition exists in
/// the real registry before persisting (scheduling an unknown definition
/// name would just defer a guaranteed failure to whenever the loop runs).
pub async fn create_workflow_schedule(
    State(state): State<AppState>,
    claims: Claims,
    Json(payload): Json<CreateWorkflowSchedulePayload>,
) -> Result<Json<WorkflowScheduleRow>, AppError> {
    let registry = workflow_registry();
    if !registry.contains_key(payload.definition_name.as_str()) {
        return Err(AppError::NotFound(format!(
            "No workflow definition named '{}'. Known: {}",
            payload.definition_name, registry.keys().cloned().collect::<Vec<_>>().join(", ")
        )));
    }

    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());
    let now = senti_chronos::Chronos.utc_now();
    let next_date = payload.recurrence.next_after(now.date_naive())
        .map_err(|e| AppError::Validation(format!("Invalid recurrence: {}", e)))?;
    let next_run_at = next_date.and_time(now.time()).and_utc();

    let recurrence_json = serde_json::to_value(&payload.recurrence)
        .map_err(|e| AppError::Internal(format!("Failed to serialize recurrence: {}", e)))?;
    let context_template = payload.context_template.unwrap_or_else(|| serde_json::json!({}));

    let row = sqlx::query_as!(WorkflowScheduleRow,
        r#"INSERT INTO workflow_schedules
               (tenant_id, created_by, definition_name, context_template, recurrence, next_run_at)
           VALUES ($1, $2, $3, $4, $5, $6)
           RETURNING schedule_id, tenant_id, created_by, definition_name, context_template,
                     recurrence, next_run_at, last_run_at, last_run_status, last_run_error,
                     last_instance_id, is_active"#,
        tenant_id, claims.sub, payload.definition_name, context_template, recurrence_json, next_run_at,
    )
    .fetch_one(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(row))
}

pub async fn list_workflow_schedules(
    State(state): State<AppState>,
    claims: Claims,
) -> Result<Json<Vec<WorkflowScheduleRow>>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());
    let rows = sqlx::query_as!(WorkflowScheduleRow,
        r#"SELECT schedule_id, tenant_id, created_by, definition_name, context_template,
                  recurrence, next_run_at, last_run_at, last_run_status, last_run_error,
                  last_instance_id, is_active
           FROM workflow_schedules WHERE tenant_id = $1 ORDER BY next_run_at ASC"#,
        tenant_id,
    )
    .fetch_all(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;
    Ok(Json(rows))
}

pub async fn disable_workflow_schedule(
    State(state): State<AppState>,
    claims: Claims,
    Path(schedule_id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());
    let result = sqlx::query!(
        r#"UPDATE workflow_schedules SET is_active = FALSE, updated_at = NOW()
           WHERE schedule_id = $1 AND tenant_id = $2"#,
        schedule_id, tenant_id,
    )
    .execute(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound(format!("No workflow schedule '{}' for this tenant", schedule_id)));
    }
    Ok(Json(serde_json::json!({ "schedule_id": schedule_id, "status": "disabled" })))
}

/// Real polling loop, started once at boot alongside scheduled_goals'
/// loop (see main.rs). Finds active, due schedules, starts a real
/// workflow instance via `start_workflow_internal` for each, and
/// advances `next_run_at` via the row's own `Recurrence` regardless of
/// outcome — a persistently-failing schedule keeps failing on its normal
/// cadence rather than spin-looping.
pub async fn run_workflow_scheduler_loop(state: AppState, poll_interval_secs: u64) {
    let mut interval = tokio::time::interval(std::time::Duration::from_secs(poll_interval_secs));
    loop {
        interval.tick().await;
        if let Err(e) = poll_and_run_due_workflow_schedules(&state).await {
            tracing::error!("workflow_schedules poll failed: {}", e);
        }
    }
}

async fn poll_and_run_due_workflow_schedules(state: &AppState) -> Result<(), AppError> {
    let now = senti_chronos::Chronos.utc_now();
    let due: Vec<WorkflowScheduleRow> = sqlx::query_as!(WorkflowScheduleRow,
        r#"SELECT schedule_id, tenant_id, created_by, definition_name, context_template,
                  recurrence, next_run_at, last_run_at, last_run_status, last_run_error,
                  last_instance_id, is_active
           FROM workflow_schedules WHERE is_active = TRUE AND next_run_at <= $1"#,
        now,
    )
    .fetch_all(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    for row in due {
        run_one_workflow_schedule(state, &row, now).await;
    }
    Ok(())
}

async fn run_one_workflow_schedule(state: &AppState, row: &WorkflowScheduleRow, now: chrono::DateTime<chrono::Utc>) {
    // CLAIM FIRST: advance next_run_at in one conditional UPDATE and proceed only if this call changed the row. This
    // poller used to SELECT due rows and run them with no claim, so two API instances each started the same workflow
    // (with the same context) for one occurrence. The trade-off is at-most-once per occurrence.
    let claim_next = {
        let recurrence: Result<Recurrence, _> = serde_json::from_value(row.recurrence.clone());
        match recurrence {
            Ok(r) => match r.next_after(now.date_naive()) {
                Ok(next_date) => next_date.and_time(now.time()).and_utc(),
                Err(_) => now + chrono::Duration::days(1),
            },
            Err(_) => now + chrono::Duration::days(1),
        }
    };
    let claimed = sqlx::query(
        "UPDATE workflow_schedules SET next_run_at = $2, last_run_at = $1, updated_at = NOW() \
         WHERE schedule_id = $3 AND is_active = TRUE AND next_run_at <= $1",
    )
    .bind(now).bind(claim_next).bind(row.schedule_id)
    .execute(&state.pg)
    .await;
    match claimed {
        Ok(r) if r.rows_affected() == 1 => {}
        Ok(_) => return, // another instance already took this occurrence
        Err(e) => {
            tracing::error!("workflow_schedules: could not claim schedule_id={}: {}", row.schedule_id, e);
            return;
        }
    }

    let run_result = start_workflow_internal(
        &state.pg, &row.tenant_id, &row.created_by, &row.definition_name, row.context_template.clone(),
    ).await;

    let (status, error, instance_id) = match &run_result {
        Ok(id) => ("ok".to_string(), None, Some(*id)),
        Err(e) => ("error".to_string(), Some(format!("{:?}", e)), None),
    };
    if let Err(e) = &run_result {
        tracing::warn!(
            "workflow_schedules: schedule_id={} definition={} failed: {:?}",
            row.schedule_id, row.definition_name, e
        );
    }

    let recurrence: Result<Recurrence, _> = serde_json::from_value(row.recurrence.clone());
    let next_run_at = match recurrence {
        Ok(r) => match r.next_after(now.date_naive()) {
            Ok(next_date) => next_date.and_time(now.time()).and_utc(),
            Err(_) => now + chrono::Duration::days(1),
        },
        Err(_) => now + chrono::Duration::days(1),
    };

    let _ = sqlx::query!(
        r#"UPDATE workflow_schedules
           SET last_run_at = $1, last_run_status = $2, last_run_error = $3,
               last_instance_id = $4, next_run_at = $5, updated_at = NOW()
           WHERE schedule_id = $6"#,
        now, status, error, instance_id, next_run_at, row.schedule_id,
    )
    .execute(&state.pg)
    .await;
}
