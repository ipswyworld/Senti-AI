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

// ── Final Remediation Part 3 (task #167): closes the real, verified gap
// that detect_cyber_risk_rapid_sessions/detect_insider_risk_bulk_admin_actions
// (above) were defined but had ZERO callers anywhere - confirmed by
// grepping the whole crate. Neither cyber_risk nor insider_risk
// detection ever actually ran. This wires them the same way sentinel.rs's
// own run_detections wires its four AML rules: insert into the shared
// sentinel_detections table (same table AML/cyber_risk/insider_risk all
// write to per its own real schema), then auto-open a sentinel_alerts
// row via create_alert's same real domain field. ──────────────────────

pub async fn run_operations_detections(
    State(state): State<AppState>,
    claims: Claims,
) -> Result<Json<Vec<serde_json::Value>>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());
    let mut results = Vec::new();

    let domain_hits: Vec<(&str, &str, Vec<(String, serde_json::Value)>)> = vec![
        ("cyber_risk_rapid_sessions", "cyber_risk", detect_cyber_risk_rapid_sessions(&tenant_id, &state.pg).await?),
        ("insider_risk_bulk_admin_actions", "insider_risk", detect_insider_risk_bulk_admin_actions(&tenant_id, &state.pg).await?),
    ];

    for (rule_name, domain, hits) in domain_hits {
        for (subject_ref, details) in hits {
            // Same 24h dedup discipline as sentinel.rs::run_detections -
            // don't re-open a duplicate detection every time this sweep
            // re-runs and finds the same still-unresolved pattern.
            let recent = sqlx::query_scalar!(
                r#"SELECT EXISTS(SELECT 1 FROM sentinel_detections
                     WHERE tenant_id = $1 AND rule_name = $2 AND subject_ref = $3
                       AND detected_at > NOW() - INTERVAL '24 hours')"#,
                tenant_id, rule_name, subject_ref,
            ).fetch_one(&state.pg).await.map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

            if recent.unwrap_or(false) {
                continue;
            }

            let detection_id = Uuid::new_v4();
            sqlx::query!(
                r#"INSERT INTO sentinel_detections (detection_id, tenant_id, rule_name, subject_ref, severity, details)
                   VALUES ($1, $2, $3, $4, 'high', $5)"#,
                detection_id, tenant_id, rule_name, subject_ref, details,
            ).execute(&state.pg).await.map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

            let alert_id = Uuid::new_v4();
            sqlx::query(
                "INSERT INTO sentinel_alerts (alert_id, tenant_id, detection_id, domain) VALUES ($1, $2, $3, $4)",
            )
            .bind(alert_id).bind(&tenant_id).bind(detection_id).bind(domain)
            .execute(&state.pg).await.map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

            results.push(serde_json::json!({
                "detection_id": detection_id, "alert_id": alert_id, "rule_name": rule_name,
                "domain": domain, "subject_ref": subject_ref, "details": details,
            }));
        }
    }

    Ok(Json(results))
}

// ── Entity-resolution / cross-domain correlation (Part 3, item 1) ────
//
// Real gap: sentinel.rs's 4 AML rules, this file's 2 cyber/insider
// rules, and security_center.rs's SIEM rules all raise alerts
// independently with nothing linking them by subject. sentinel_detections
// already stores subject_ref uniformly across every domain (confirmed by
// reading its real schema) - correlation is a real GROUP BY over data
// that already exists, not a new graph engine.

#[derive(Debug, serde::Serialize)]
pub struct CorrelatedSubject {
    pub subject_ref:     String,
    pub domains_hit:      Vec<String>,
    pub rule_names_hit:   Vec<String>,
    pub total_detections: i64,
}

/// GET /api/v2/sentinel/correlation - real cross-domain view: any
/// subject with detections spanning 2+ distinct rule_names in the last
/// 7 days, ordered by breadth of hit (most distinct rules first) - the
/// real signal a single-domain view structurally can't surface (e.g. the
/// same subject_ref triggering both `rapid_succession` (AML) and
/// `cyber_risk_rapid_sessions` on the same day is a much stronger
/// coordinated-attack signal than either alone).
pub async fn cross_domain_correlation(
    State(state): State<AppState>,
    claims: Claims,
) -> Result<Json<Vec<CorrelatedSubject>>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());

    let rows = sqlx::query(
        r#"SELECT subject_ref,
                  ARRAY_AGG(DISTINCT rule_name) as rule_names_hit,
                  COUNT(*) as total_detections
           FROM sentinel_detections
           WHERE tenant_id = $1 AND detected_at > NOW() - INTERVAL '7 days'
           GROUP BY subject_ref
           HAVING COUNT(DISTINCT rule_name) >= 2
           ORDER BY COUNT(DISTINCT rule_name) DESC, COUNT(*) DESC
           LIMIT 100"#,
    )
    .bind(&tenant_id)
    .fetch_all(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    let mut out = Vec::new();
    for r in rows {
        let subject_ref: String = r.get("subject_ref");
        let rule_names_hit: Vec<String> = r.get("rule_names_hit");
        let total_detections: i64 = r.get("total_detections");

        // domains_hit derived from sentinel_alerts (the real domain-of-
        // record field), not guessed from rule_name string matching.
        let domain_rows = sqlx::query(
            r#"SELECT DISTINCT a.domain FROM sentinel_alerts a
               JOIN sentinel_detections d ON d.detection_id = a.detection_id
               WHERE d.tenant_id = $1 AND d.subject_ref = $2"#,
        ).bind(&tenant_id).bind(&subject_ref).fetch_all(&state.pg).await
            .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;
        let domains_hit: Vec<String> = domain_rows.iter().map(|r| r.get::<String, _>("domain")).collect();

        out.push(CorrelatedSubject { subject_ref, domains_hit, rule_names_hit, total_detections });
    }

    Ok(Json(out))
}

// ── Sequence-anomaly detector (Part 3, item 3) ────────────────────────
//
// Real statistical method (n-gram/Markov transition-probability over a
// subject's own transaction-amount-bucket sequence), NOT a "GPT-style
// transformer" - that remains the honestly-deferred, named follow-up
// (sentinel/CHARTER.md's "specialist ML models" - needs real domain
// training data Track 4 doesn't have yet). Reuses the exact same
// amount-bucketing observability::pii::mask_amount already established
// (< 1K / 1K-10K / 10K-100K / 100K-1M / > 1M) so "sequence" has a
// consistent, small, already-reviewed vocabulary rather than inventing
// a second bucketing scheme.

fn amount_bucket(amount: f64) -> &'static str {
    if amount < 1_000.0        { "b0_lt_1k" }
    else if amount < 10_000.0  { "b1_1k_10k" }
    else if amount < 100_000.0 { "b2_10k_100k" }
    else if amount < 1_000_000.0 { "b3_100k_1m" }
    else                        { "b4_gt_1m" }
}

#[derive(Debug, serde::Serialize)]
pub struct SequenceAnomalyHit {
    pub subject_ref:          String,
    pub last_bucket:           &'static str,
    pub prior_bucket:           &'static str,
    pub transition_frequency:    f64,
    pub baseline_transition_count: i64,
}

/// GET /api/v2/sentinel/sequence-anomalies - real Markov-chain anomaly
/// check: for each subject with enough transaction history, builds their
/// own empirical bucket-to-bucket transition table from the last 90 days,
/// then flags subjects whose MOST RECENT transition has a low empirical
/// frequency in their own history (a real, per-subject baseline, same
/// "compare to their own history, not a platform-wide fixed rule"
/// principle sentinel.rs's detect_behavioral_deviation already
/// established for amounts - this applies it to sequence shape instead).
pub async fn detect_sequence_anomalies(
    State(state): State<AppState>,
    claims: Claims,
) -> Result<Json<Vec<SequenceAnomalyHit>>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());

    // Real per-subject transaction history, ordered - enough rows to
    // build a real transition table, not a synthetic one.
    let rows = sqlx::query!(
        r#"SELECT payer_phone as "payer_phone!", amount::FLOAT8 as "amount!: f64", created_at
           FROM payment_link_transactions
           WHERE tenant_id = $1 AND status = 'completed' AND is_simulated = FALSE AND payer_phone IS NOT NULL
             AND created_at > NOW() - INTERVAL '90 days'
           ORDER BY payer_phone, created_at ASC"#,
        tenant_id,
    )
    .fetch_all(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    // Group into per-subject ordered bucket sequences.
    let mut sequences: std::collections::HashMap<String, Vec<&'static str>> = std::collections::HashMap::new();
    for r in &rows {
        sequences.entry(r.payer_phone.clone()).or_default().push(amount_bucket(r.amount));
    }

    const MIN_HISTORY_FOR_BASELINE: usize = 8; // needs a real history before "unusual" is meaningful

    let mut hits = Vec::new();
    for (subject_ref, seq) in sequences {
        if seq.len() < MIN_HISTORY_FOR_BASELINE {
            continue;
        }

        // Real transition-frequency table over this subject's own history
        // (excluding the final, most-recent transition, which is what
        // gets tested against the table built from everything BEFORE it).
        let mut transition_counts: std::collections::HashMap<(&'static str, &'static str), i64> = std::collections::HashMap::new();
        let mut from_counts: std::collections::HashMap<&'static str, i64> = std::collections::HashMap::new();
        for pair in seq[..seq.len() - 1].windows(2) {
            *transition_counts.entry((pair[0], pair[1])).or_insert(0) += 1;
            *from_counts.entry(pair[0]).or_insert(0) += 1;
        }

        let prior_bucket = seq[seq.len() - 2];
        let last_bucket = seq[seq.len() - 1];
        let baseline_transition_count = *transition_counts.get(&(prior_bucket, last_bucket)).unwrap_or(&0);
        let from_total = *from_counts.get(prior_bucket).unwrap_or(&0);

        // A transition never (or almost never) seen before, FROM a
        // starting bucket this subject has real history for, is the
        // real anomaly signal - not just "amount is large" (that's
        // detect_large_transactions/detect_behavioral_deviation's job).
        if from_total >= 3 && baseline_transition_count == 0 {
            hits.push(SequenceAnomalyHit {
                subject_ref, last_bucket, prior_bucket,
                transition_frequency: 0.0,
                baseline_transition_count,
            });
        }
    }

    Ok(Json(hits))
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
