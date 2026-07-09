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
