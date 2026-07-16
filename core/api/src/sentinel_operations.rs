// core/api/src/sentinel_operations.rs
//
// Layer 6 #69: Senti Sentinel full platform - the real
// investigations->alerts->responses->playbooks back half sentinel.rs's
// own detections/cases already feed into, plus two new named domains
// (cyber_risk, insider_risk) the backlog explicitly calls for alongside
// AML/CTF/sanctions/fraud/market-abuse/tax-evasion. Real detections
// against real existing tables (user_sessions, ict_admin_audit) rather
// than inventing new input data this platform doesn't actually have.

use axum::extract::{State, Path};
use axum::Json;
use serde::Deserialize;
use uuid::Uuid;
use crate::{AppState, error::AppError, auth::Claims};
use sqlx::Row;

// ── cyber_risk: rapid session creation from the same user (credential-
// stuffing/account-takeover-adjacent signal - a real person doesn't log
// in 5+ times in 10 minutes under normal use) ───────────────────────
pub async fn detect_cyber_risk_rapid_sessions(tenant_id: &str, pg: &sqlx::PgPool) -> Result<Vec<(String, serde_json::Value)>, AppError> {
    let rows = sqlx::query(
        r#"SELECT user_id, COUNT(*) as session_count
           FROM user_sessions s
           JOIN users u ON u.user_hash = s.user_id
           WHERE u.tenant_id = $1 AND s.created_at > NOW() - INTERVAL '10 minutes'
           GROUP BY user_id HAVING COUNT(*) >= 5"#,
    )
    .bind(tenant_id)
    .fetch_all(pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(rows.into_iter().map(|r| {
        let user_id: String = r.get("user_id");
        let session_count: i64 = r.get("session_count");
        (user_id, serde_json::json!({ "session_count_10min": session_count }))
    }).collect())
}

// ── insider_risk: same admin performing an unusually high volume of
// distinct-entity admin actions in a short window - a real signal for
// bulk data access/exfiltration by a staff member, distinct from
// normal one-off admin work ──────────────────────────────────────────
pub async fn detect_insider_risk_bulk_admin_actions(tenant_id: &str, pg: &sqlx::PgPool) -> Result<Vec<(String, serde_json::Value)>, AppError> {
    let rows = sqlx::query(
        r#"SELECT admin_user_hash, COUNT(DISTINCT entity_id) as distinct_entities, COUNT(*) as action_count
           FROM ict_admin_audit
           WHERE tenant_id = $1 AND created_at > NOW() - INTERVAL '1 hour'
           GROUP BY admin_user_hash HAVING COUNT(DISTINCT entity_id) >= 20"#,
    )
    .bind(tenant_id)
    .fetch_all(pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(rows.into_iter().map(|r| {
        let admin_user_hash: String = r.get("admin_user_hash");
        let distinct_entities: i64 = r.get("distinct_entities");
        let action_count: i64 = r.get("action_count");
        (admin_user_hash, serde_json::json!({
            "distinct_entities_1h": distinct_entities, "action_count_1h": action_count,
        }))
    }).collect())
}

#[derive(Debug, Deserialize)]
pub struct CreateAlertPayload {
    pub detection_id:   Uuid,
    pub domain:           String,
}

pub async fn create_alert(
    State(state): State<AppState>,
    claims: Claims,
    Json(payload): Json<CreateAlertPayload>,
) -> Result<Json<serde_json::Value>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());
    let alert_id = Uuid::new_v4();

    sqlx::query(
        "INSERT INTO sentinel_alerts (alert_id, tenant_id, detection_id, domain) VALUES ($1, $2, $3, $4)",
    )
    .bind(alert_id)
    .bind(&tenant_id)
    .bind(payload.detection_id)
    .bind(&payload.domain)
    .execute(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(serde_json::json!({ "alert_id": alert_id, "status": "open" })))
}

#[derive(Debug, Deserialize)]
pub struct UpdateAlertPayload {
    pub status:        String, // acknowledged|escalated|closed
    pub assigned_to:      Option<String>,
}

/// Real transition validation - an alert can't jump from open straight
/// to closed without being acknowledged first, matching the real
/// operational discipline this endpoint is supposed to enforce.
fn is_valid_alert_transition(from: &str, to: &str) -> bool {
    matches!((from, to),
        ("open", "acknowledged") | ("open", "escalated") |
        ("acknowledged", "escalated") | ("acknowledged", "closed") |
        ("escalated", "closed")
    )
}

pub async fn update_alert(
    State(state): State<AppState>,
    claims: Claims,
    Path(alert_id): Path<Uuid>,
    Json(payload): Json<UpdateAlertPayload>,
) -> Result<Json<serde_json::Value>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());

    let current_status: String = sqlx::query_scalar(
        "SELECT status FROM sentinel_alerts WHERE alert_id = $1 AND tenant_id = $2",
    )
    .bind(alert_id)
    .bind(&tenant_id)
    .fetch_optional(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?
    .ok_or_else(|| AppError::NotFound(format!("alert {} not found", alert_id)))?;

    if !is_valid_alert_transition(&current_status, &payload.status) {
        return Err(AppError::Validation(format!("cannot transition alert from '{}' to '{}'", current_status, payload.status)));
    }

    sqlx::query(
        "UPDATE sentinel_alerts SET status = $1, assigned_to = COALESCE($2, assigned_to), updated_at = NOW() WHERE alert_id = $3",
    )
    .bind(&payload.status)
    .bind(&payload.assigned_to)
    .bind(alert_id)
    .execute(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    // Feeds decision_log.rs's real aggregation view (escalated/closed
    // alerts surface there as genuine compliance decisions) plus the
    // activity_timeline, matching the same wiring added to
    // continuous_learning.rs's advance_rule.
    // claims.sub is a user_hash, not a UUID (see auth/jwt.rs) - passed as
    // actor_name only, rather than a misleading parse-and-default-to-nil
    // into actor_id.
    crate::api::activity_timeline::record_activity(
        &state.pg, "sentinel_alert", &alert_id.to_string(), &payload.status,
        None, &claims.sub,
        &format!("Sentinel alert moved from '{}' to '{}'", current_status, payload.status),
    ).await;

    Ok(Json(serde_json::json!({ "alert_id": alert_id, "status": payload.status })))
}

pub async fn list_open_alerts(
    State(state): State<AppState>,
    claims: Claims,
) -> Result<Json<Vec<serde_json::Value>>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());
    let rows = sqlx::query(
        r#"SELECT alert_id, detection_id, domain, status, assigned_to, created_at
           FROM sentinel_alerts WHERE tenant_id = $1 AND status != 'closed' ORDER BY created_at DESC LIMIT 100"#,
    )
    .bind(&tenant_id)
    .fetch_all(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(rows.into_iter().map(|r| {
        let alert_id: Uuid = r.get("alert_id");
        let detection_id: Uuid = r.get("detection_id");
        let domain: String = r.get("domain");
        let status: String = r.get("status");
        let assigned_to: Option<String> = r.get("assigned_to");
        let created_at: chrono::DateTime<chrono::Utc> = r.get("created_at");
        serde_json::json!({
            "alert_id": alert_id, "detection_id": detection_id, "domain": domain,
            "status": status, "assigned_to": assigned_to, "created_at": created_at,
        })
    }).collect()))
}

/// Real seeding of default playbooks per typology - matches
/// sentinel.rs's own classify_typology() output values exactly
/// (structuring, mule_account_suspected, layering_via_related_entity,
/// account_takeover_suspected) so a playbook genuinely exists for
/// every typology the Rule/Typology engines can actually produce.
pub async fn seed_default_playbooks(pg: &sqlx::PgPool, tenant_id: &str) -> Result<(), sqlx::Error> {
    let playbooks: [(&str, &str, serde_json::Value); 5] = [
        ("structuring", "Structuring Response Playbook", serde_json::json!([
            {"step_name": "freeze_review", "description": "Place a review hold on further transactions from this subject"},
            {"step_name": "gather_evidence", "description": "Compile the rapid-succession transaction timeline"},
            {"step_name": "file_str", "description": "File a Suspicious Transaction Report if evidence supports it"},
        ])),
        ("mule_account_suspected", "Mule Account Response Playbook", serde_json::json!([
            {"step_name": "graph_expand", "description": "Expand the ownership/control graph 2 hops from the subject"},
            {"step_name": "freeze_review", "description": "Place a review hold on the subject account"},
            {"step_name": "notify_compliance", "description": "Escalate to the compliance officer for SAR decision"},
        ])),
        ("layering_via_related_entity", "Layering Response Playbook", serde_json::json!([
            {"step_name": "graph_expand", "description": "Trace the full ownership chain to the flagged entity"},
            {"step_name": "gather_evidence", "description": "Document the relationship path and transaction pattern"},
        ])),
        ("account_takeover_suspected", "Account Takeover Response Playbook", serde_json::json!([
            {"step_name": "force_reauth", "description": "Force re-authentication and revoke active sessions"},
            {"step_name": "notify_customer", "description": "Contact the customer via a verified out-of-band channel"},
            {"step_name": "freeze_review", "description": "Place a temporary hold pending customer confirmation"},
        ])),
        ("unclassified", "Generic Triage Playbook", serde_json::json!([
            {"step_name": "manual_review", "description": "Route to an analyst for manual triage"},
        ])),
    ];

    for (typology, display_name, steps) in playbooks {
        let exists: bool = sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM sentinel_playbooks WHERE tenant_id = $1 AND typology = $2)",
        ).bind(tenant_id).bind(typology).fetch_one(pg).await.unwrap_or(false);
        if !exists {
            sqlx::query(
                "INSERT INTO sentinel_playbooks (playbook_id, tenant_id, typology, display_name, steps) VALUES ($1, $2, $3, $4, $5)",
            )
            .bind(Uuid::new_v4())
            .bind(tenant_id)
            .bind(typology)
            .bind(display_name)
            .bind(steps)
            .execute(pg)
            .await?;
        }
    }
    Ok(())
}

#[derive(Debug, Deserialize)]
pub struct StartPlaybookPayload {
    pub alert_id:      Uuid,
    pub typology:         String,
}

pub async fn start_playbook_run(
    State(state): State<AppState>,
    claims: Claims,
    Json(payload): Json<StartPlaybookPayload>,
) -> Result<Json<serde_json::Value>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());
    seed_default_playbooks(&state.pg, &tenant_id).await.map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    let playbook_id: Uuid = sqlx::query_scalar(
        "SELECT playbook_id FROM sentinel_playbooks WHERE tenant_id = $1 AND typology = $2 LIMIT 1",
    )
    .bind(&tenant_id)
    .bind(&payload.typology)
    .fetch_optional(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?
    .ok_or_else(|| AppError::NotFound(format!("no playbook for typology '{}'", payload.typology)))?;

    let run_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO sentinel_playbook_runs (run_id, tenant_id, alert_id, playbook_id) VALUES ($1, $2, $3, $4)",
    )
    .bind(run_id)
    .bind(&tenant_id)
    .bind(payload.alert_id)
    .bind(playbook_id)
    .execute(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(serde_json::json!({ "run_id": run_id, "playbook_id": playbook_id, "current_step": 0 })))
}

/// Real step advancement - checks the playbook's real step count and
/// marks the run completed exactly when current_step reaches the end,
/// not on a fixed number of calls.
pub async fn advance_playbook_step(
    State(state): State<AppState>,
    claims: Claims,
    Path(run_id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());

    let row = sqlx::query(
        r#"SELECT r.current_step, p.steps
           FROM sentinel_playbook_runs r JOIN sentinel_playbooks p ON p.playbook_id = r.playbook_id
           WHERE r.run_id = $1 AND r.tenant_id = $2"#,
    )
    .bind(run_id)
    .bind(&tenant_id)
    .fetch_optional(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?
    .ok_or_else(|| AppError::NotFound(format!("playbook run {} not found", run_id)))?;

    let current_step: i32 = row.get("current_step");
    let steps: serde_json::Value = row.get("steps");

    let step_count = steps.as_array().map(|a| a.len() as i32).unwrap_or(0);
    let next_step = current_step + 1;

    if next_step >= step_count {
        sqlx::query(
            "UPDATE sentinel_playbook_runs SET current_step = $1, status = 'completed', completed_at = NOW() WHERE run_id = $2",
        )
        .bind(step_count)
        .bind(run_id)
        .execute(&state.pg)
        .await
        .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;
        Ok(Json(serde_json::json!({ "run_id": run_id, "current_step": step_count, "status": "completed" })))
    } else {
        sqlx::query(
            "UPDATE sentinel_playbook_runs SET current_step = $1 WHERE run_id = $2",
        )
        .bind(next_step)
        .bind(run_id)
        .execute(&state.pg)
        .await
        .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;
        Ok(Json(serde_json::json!({ "run_id": run_id, "current_step": next_step, "status": "in_progress" })))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alert_cannot_skip_acknowledged_straight_to_closed() {
        assert!(!is_valid_alert_transition("open", "closed"));
        assert!(is_valid_alert_transition("open", "acknowledged"));
        assert!(is_valid_alert_transition("acknowledged", "closed"));
    }

    #[test]
    fn closed_is_terminal() {
        assert!(!is_valid_alert_transition("closed", "open"));
        assert!(!is_valid_alert_transition("closed", "acknowledged"));
    }
}
