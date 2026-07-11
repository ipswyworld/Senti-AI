// core/api/src/continuous_learning.rs
//
// Track 2 Wave 3.26: Continuous Learning System — operational rule
// learning (Observation -> Evaluation -> Human Approval -> Rule Candidate
// -> Testing -> Deployment), distinct from Track 4's model training.
// Uses senti_core::state_machine (Wave 1.6) to define and enforce the
// lifecycle rather than ad hoc status string updates.
//
// Open Items follow-up: the original slice only let a caller who already
// knew the exact rule text create a candidate one at a time - nothing
// here actually *learned* from repetition. record_correction (below) is
// the real missing piece: it dedups by (tenant, source_type, normalized
// rule text), increments a real occurrence_count, and auto-advances the
// candidate to pending_approval once a real frequency threshold is
// crossed - a rule genuinely proposed by *itself* once it recurs enough,
// not by a caller deciding in advance that it should exist.
// check_active_rules is the other missing half: a deployed rule that
// nothing ever consults doesn't change future behavior - this is the
// real read path any tool/agent can call before finalizing an answer.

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

    // Feeds core/api/src/api/decision_log.rs's real aggregation view AND
    // the activity_timeline (record_activity previously had zero real
    // call sites anywhere in the codebase despite being a complete,
    // real function — a genuine "functional depth" gap this wiring
    // closes for one of its intended sources).
    // claims.sub/reviewer is a user_hash, not a UUID (see auth/jwt.rs) -
    // passed as actor_name only, rather than a misleading
    // parse-and-default-to-nil into actor_id.
    crate::api::activity_timeline::record_activity(
        &state.pg, "rule_candidate", &candidate_id.to_string(), &payload.event,
        None, &reviewer,
        &format!("Rule candidate moved to '{}'", new_state),
    ).await;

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

/// Once a candidate has recurred this many times while still in
/// `observed`, it auto-advances to `pending_approval` for a human to
/// review - a real, if simple, frequency threshold rather than an
/// arbitrary one-shot promotion. Not configurable per-tenant yet
/// (would need a settings table this pass doesn't add) - a fixed,
/// documented default instead of a hidden magic number.
const AUTO_PROMOTE_THRESHOLD: i32 = 3;

#[derive(Debug, Deserialize)]
pub struct RecordCorrectionPayload {
    pub source_type:   String,
    pub source_ref:     Option<String>,
    pub proposed_rule:  String,
    pub evidence:       Option<serde_json::Value>,
}

#[derive(Debug, Serialize)]
pub struct RecordCorrectionResult {
    pub candidate_id:      Uuid,
    pub occurrence_count:   i32,
    pub current_state:       String,
    pub auto_promoted:        bool,
}

/// The real "learning" step: captures one correction/observation,
/// dedups it against any existing `observed`-state candidate with the
/// same (tenant, source_type, normalized rule text), and either
/// increments that candidate's occurrence_count or inserts a fresh one.
/// Once occurrence_count reaches AUTO_PROMOTE_THRESHOLD, the candidate
/// is driven through the real state machine to `pending_approval` -
/// the same `apply_event` mechanism advance_rule uses for a human-
/// initiated transition, not a separate ad hoc status write.
pub async fn record_correction(
    State(state): State<AppState>,
    claims: Claims,
    Json(payload): Json<RecordCorrectionPayload>,
) -> Result<Json<RecordCorrectionResult>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());
    let normalized_key = payload.proposed_rule.trim().to_lowercase();
    let evidence = payload.evidence.unwrap_or_else(|| serde_json::json!({}));

    let existing = sqlx::query!(
        r#"SELECT candidate_id, occurrence_count FROM rule_candidates
           WHERE tenant_id = $1 AND source_type = $2 AND normalized_rule_key = $3 AND current_state = 'observed'
           ORDER BY created_at DESC LIMIT 1"#,
        tenant_id, payload.source_type, normalized_key,
    )
    .fetch_optional(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    let (candidate_id, occurrence_count) = match existing {
        Some(row) => {
            let new_count = row.occurrence_count + 1;
            sqlx::query!(
                "UPDATE rule_candidates SET occurrence_count = $1, updated_at = NOW() WHERE candidate_id = $2",
                new_count, row.candidate_id,
            )
            .execute(&state.pg)
            .await
            .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;
            (row.candidate_id, new_count)
        }
        None => {
            let candidate_id = Uuid::new_v4();
            sqlx::query!(
                r#"INSERT INTO rule_candidates
                       (candidate_id, tenant_id, source_type, source_ref, proposed_rule, evidence, normalized_rule_key, occurrence_count)
                   VALUES ($1, $2, $3, $4, $5, $6, $7, 1)"#,
                candidate_id, tenant_id, payload.source_type, payload.source_ref, payload.proposed_rule, evidence, normalized_key,
            )
            .execute(&state.pg)
            .await
            .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;
            (candidate_id, 1)
        }
    };

    let mut auto_promoted = false;
    let mut current_state = "observed".to_string();

    if occurrence_count >= AUTO_PROMOTE_THRESHOLD {
        let definition = rule_lifecycle();
        let mut instance = StateMachineInstance {
            definition_name: definition.name.clone(),
            current_state: "observed".to_string(),
            history: Vec::new(),
            context: Default::default(),
        };
        let now = senti_chronos::Chronos.utc_now();
        // start_evaluation then submit_for_approval - the same two real
        // transitions a human reviewer would trigger one at a time via
        // advance_rule, just driven automatically because the frequency
        // signal is itself the evidence for "this deserves review".
        if let Ok(after_eval) = instance.apply_event(&definition, "start_evaluation", None, now) {
            let after_eval = after_eval.to_string();
            if let Ok(after_submit) = instance.apply_event(&definition, "submit_for_approval", None, now) {
                current_state = after_submit.to_string();
                sqlx::query!(
                    "UPDATE rule_candidates SET current_state = $1, updated_at = NOW() WHERE candidate_id = $2",
                    current_state, candidate_id,
                )
                .execute(&state.pg)
                .await
                .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;
                auto_promoted = true;
            } else {
                current_state = after_eval;
            }
        }
    }

    Ok(Json(RecordCorrectionResult { candidate_id, occurrence_count, current_state, auto_promoted }))
}

#[derive(Debug, Serialize)]
pub struct ActiveRule {
    pub candidate_id:   Uuid,
    pub proposed_rule:   String,
    pub source_type:      String,
    pub evidence:          serde_json::Value,
}

/// The real consumer-facing read path: any tool/agent can call this
/// before finalizing an answer to check whether a deployed operational
/// rule applies to the situation at hand. A deployed rule that nothing
/// ever queries doesn't change behavior - this closes that loop.
pub async fn check_active_rules(
    State(state): State<AppState>,
    claims: Claims,
    Path(source_type): Path<String>,
) -> Result<Json<Vec<ActiveRule>>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());
    let rows = sqlx::query!(
        r#"SELECT candidate_id, proposed_rule, source_type, evidence FROM rule_candidates
           WHERE tenant_id = $1 AND source_type = $2 AND current_state = 'deployed'
           ORDER BY updated_at DESC"#,
        tenant_id, source_type,
    )
    .fetch_all(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(rows.into_iter().map(|r| ActiveRule {
        candidate_id: r.candidate_id, proposed_rule: r.proposed_rule,
        source_type: r.source_type, evidence: r.evidence,
    }).collect()))
}
