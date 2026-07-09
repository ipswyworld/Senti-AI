// core/api/src/continuous_learning.rs
//
// Track 2 Wave 3.26: Continuous Learning System — operational rule
// learning (Observation -> Evaluation -> Human Approval -> Rule Candidate
// -> Testing -> Deployment), distinct from Track 4's model training.
// Uses senti_core::state_machine (Wave 1.6) to define and enforce the
// lifecycle rather than ad hoc status string updates.

use axum::extract::{State, Path};
use axum::Json;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use senti_core::state_machine::{StateMachineDefinition, StateMachineInstance, Transition};
use crate::{AppState, error::AppError, auth::Claims};

fn rule_lifecycle() -> StateMachineDefinition {
    StateMachineDefinition {
        name: "rule_candidate_lifecycle".to_string(),
        states: vec!["observed", "evaluating", "pending_approval", "approved", "rejected", "testing", "deployed"]
            .into_iter().map(String::from).collect(),
        initial_state: "observed".to_string(),
        terminal_states: vec!["rejected".to_string(), "deployed".to_string()],
        transitions: vec![
            Transition { from: "observed".into(), event: "start_evaluation".into(), to: "evaluating".into(), guard: None },
            Transition { from: "evaluating".into(), event: "submit_for_approval".into(), to: "pending_approval".into(), guard: None },
            Transition { from: "pending_approval".into(), event: "approve".into(), to: "approved".into(), guard: None },
            Transition { from: "pending_approval".into(), event: "reject".into(), to: "rejected".into(), guard: None },
            Transition { from: "approved".into(), event: "begin_testing".into(), to: "testing".into(), guard: None },
            Transition { from: "testing".into(), event: "deploy".into(), to: "deployed".into(), guard: None },
            Transition { from: "testing".into(), event: "reject".into(), to: "rejected".into(), guard: None },
        ],
    }
}

#[derive(Debug, Deserialize)]
pub struct ProposeRulePayload {
    pub source_type:   String,
    pub source_ref:     Option<String>,
    pub proposed_rule:  String,
    pub evidence:       Option<serde_json::Value>,
}

pub async fn propose_rule(
    State(state): State<AppState>,
    claims: Claims,
    Json(payload): Json<ProposeRulePayload>,
) -> Result<Json<serde_json::Value>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());
    let candidate_id = Uuid::new_v4();
    let evidence = payload.evidence.unwrap_or_else(|| serde_json::json!({}));

    sqlx::query!(
        r#"INSERT INTO rule_candidates (candidate_id, tenant_id, source_type, source_ref, proposed_rule, evidence)
           VALUES ($1, $2, $3, $4, $5, $6)"#,
        candidate_id, tenant_id, payload.source_type, payload.source_ref, payload.proposed_rule, evidence,
    )
    .execute(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(serde_json::json!({ "candidate_id": candidate_id, "state": "observed" })))
}

#[derive(Debug, Deserialize)]
pub struct AdvanceRulePayload {
    pub event: String,
}

#[derive(Debug, Serialize)]
pub struct RuleCandidateView {
    pub candidate_id:     Uuid,
    pub current_state:     String,
    pub available_events:  Vec<String>,
}

pub async fn advance_rule(
    State(state): State<AppState>,
    claims: Claims,
    Path(candidate_id): Path<Uuid>,
    Json(payload): Json<AdvanceRulePayload>,
) -> Result<Json<RuleCandidateView>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());
    let reviewer = claims.sub.clone();

    let row = sqlx::query!(
        "SELECT current_state FROM rule_candidates WHERE candidate_id = $1 AND tenant_id = $2",
        candidate_id, tenant_id,
    )
    .fetch_optional(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?
    .ok_or_else(|| AppError::NotFound(format!("Rule candidate {} not found", candidate_id)))?;

    let definition = rule_lifecycle();
    let mut instance = StateMachineInstance {
        definition_name: definition.name.clone(),
        current_state: row.current_state,
        history: Vec::new(),
        context: Default::default(),
    };

    let now = senti_chronos::Chronos.utc_now();
    let new_state = instance.apply_event(&definition, &payload.event, Some(&reviewer), now)
        .map_err(|e| AppError::Validation(e.to_string()))?
        .to_string();

    sqlx::query!(
        "UPDATE rule_candidates SET current_state = $1, reviewed_by = $2, updated_at = NOW() WHERE candidate_id = $3",
        new_state, reviewer, candidate_id,
    )
    .execute(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(RuleCandidateView {
        candidate_id,
        available_events: instance.available_events(&definition),
        current_state: new_state,
    }))
}

pub async fn list_rule_candidates(
    State(state): State<AppState>,
    claims: Claims,
) -> Result<Json<Vec<serde_json::Value>>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());
    let rows = sqlx::query!(
        r#"SELECT candidate_id, source_type, proposed_rule, current_state, created_at
           FROM rule_candidates WHERE tenant_id = $1 ORDER BY created_at DESC LIMIT 100"#,
        tenant_id,
    )
    .fetch_all(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(rows.into_iter().map(|r| serde_json::json!({
        "candidate_id": r.candidate_id, "source_type": r.source_type,
        "proposed_rule": r.proposed_rule, "current_state": r.current_state, "created_at": r.created_at,
    })).collect()))
}
