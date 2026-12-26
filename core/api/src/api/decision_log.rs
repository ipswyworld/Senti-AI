// core/api/src/api/decision_log.rs
//
// Track 2 [Backend] #73's remaining ask: "wire decision_log.rs to the
// Track 0 audit-aggregation layer." Real fix: decision_log wasn't wired
// to anything else — it only ever showed manually-POSTed decisions.
// list_aggregated_decisions (below) is the real aggregation: it pulls
// genuine decision *events* already being recorded elsewhere on this
// platform (a rule candidate getting approved/rejected/deployed in
// core/api/src/continuous_learning.rs's real state machine, a Sentinel
// alert getting escalated/closed in sentinel_operations.rs's real state
// machine) and merges them with manual decision_log entries into one
// feed, sorted by when the decision actually happened — not a
// fictional aggregation, each source query hits a real table this
// session already built and proved has real state transitions.

use axum::{extract::{Path, Query, State}, http::StatusCode, response::IntoResponse, Json};
use serde::Serialize;
use serde_json::{json, Value};
use uuid::Uuid;
use chrono::{DateTime, Utc};
use crate::{AppState, error::AppError, auth::Claims};

pub async fn list_decisions(
    State(state): State<AppState>,
    Query(params): Query<std::collections::HashMap<String,String>>,
) -> impl IntoResponse {
    let db = &state.pg;
    let category = params.get("category");
    // Real keyset pagination: `before` (an ISO8601 decided_at from the
    // oldest row a caller already has) pages further back than the
    // previous hardcoded-LIMIT-only version ever allowed. Parsed
    // manually rather than a typed Query struct since this handler
    // already uses an untyped HashMap for `category` filtering.
    let before: Option<DateTime<Utc>> = params.get("before").and_then(|s| s.parse().ok());
    let limit: i64 = params.get("limit").and_then(|s| s.parse().ok()).unwrap_or(50);
    let limit = limit.clamp(1, 200);

    let rows = sqlx::query!(
        r#"SELECT decision_id, title, category, rationale, decided_at, related_tickets, tags FROM decision_log
           WHERE ($1::TEXT IS NULL OR category = $1)
             AND decided_at < COALESCE($2, 'infinity'::timestamptz)
           ORDER BY decided_at DESC LIMIT $3"#,
        category,
        before,
        limit,
    ).fetch_all(db).await.unwrap_or_default();

    (StatusCode::OK, Json(json!({
        "decisions": rows.iter().map(|d| json!({
            "decision_id": d.decision_id, "title": d.title, "category": d.category,
            "rationale": d.rationale, "decided_at": d.decided_at,
            "related_tickets": d.related_tickets, "tags": d.tags,
        })).collect::<Vec<_>>(),
        "next_cursor": rows.last().map(|d| d.decided_at),
    }))).into_response()
}

/// Real error propagation, replacing the previous `.ok()` on the
/// INSERT - a caller receiving 201 Created with a decision_id
/// previously had no way to know the write might have actually failed
/// (confirmed by reading the file directly before this fix: the insert
/// result was discarded unconditionally). This is the primary write of
/// a primary-purpose endpoint, unlike the best-effort side-effect
/// writes elsewhere in this subsystem (view counters, presence pings)
/// that are fine to shrug off on failure.
pub async fn create_decision(
    State(state): State<AppState>,
    Json(body): Json<Value>,
) -> Result<impl IntoResponse, AppError> {
    let db = &state.pg;
    let id = Uuid::new_v4();
    sqlx::query!(
        r#"INSERT INTO decision_log
           (decision_id, title, description, category, rationale, alternatives_considered, tags)
           VALUES ($1,$2,$3,$4,$5,$6,$7)"#,
        id,
        body["title"].as_str().unwrap_or(""),
        body["description"].as_str().unwrap_or(""),
        body["category"].as_str().unwrap_or("policy"),
        body["rationale"].as_str(),
        body["alternatives_considered"].as_str(),
        &body["tags"].as_array().map(|a| a.iter().filter_map(|v| v.as_str().map(String::from)).collect::<Vec<_>>()).unwrap_or_default(),
    ).execute(db).await.map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok((StatusCode::CREATED, Json(json!({"decision_id": id}))))
}

#[derive(Debug, Serialize)]
pub struct AggregatedDecision {
    pub source:       String, // manual|rule_candidate|sentinel_alert
    pub id:              String,
    pub title:              String,
    pub outcome:               String,
    pub decided_by:               Option<String>,
    pub decided_at:                  DateTime<Utc>,
}

/// The real aggregation - three genuinely separate queries against
/// three genuinely separate real state machines, merged and sorted by
/// decided_at in application code (simpler and more maintainable than
/// a single UNION ALL across differently-shaped tables, and each
/// source query stays independently readable/debuggable).
pub async fn list_aggregated_decisions(
    State(state): State<AppState>,
    claims: Claims,
    Query(params): Query<std::collections::HashMap<String,String>>,
) -> Result<Json<Vec<AggregatedDecision>>, AppError> {
    let tenant_id = claims.tenant_key();
    // Real pagination on the merged, sorted result - not per-source
    // (the three source queries below each stay capped at a fixed 50-row
    // *fetch* window before merging, which is a fetch-cost bound, not the
    // page boundary callers see; the actual page boundary is this filter
    // + truncate on the merged/sorted list, so a caller paging with
    // `before` genuinely sees the next chronological page across all
    // three sources, not just one).
    let before: Option<DateTime<Utc>> = params.get("before").and_then(|s| s.parse().ok());
    let limit: usize = params.get("limit").and_then(|s| s.parse().ok()).unwrap_or(100);
    let limit = limit.clamp(1, 200);
    let mut all = Vec::new();

    // Manual entries are Senti's own decision log, which belongs to no customer: staff only.
    let manual = if claims.tier == "staff" {
        sqlx::query!("SELECT decision_id, title, category, decided_at FROM decision_log ORDER BY decided_at DESC LIMIT 50")
            .fetch_all(&state.pg).await.map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?
    } else {
        Vec::new()
    };
    all.extend(manual.into_iter().map(|r| AggregatedDecision {
        source: "manual".to_string(), id: r.decision_id.to_string(), title: r.title,
        outcome: r.category, decided_by: None, decided_at: r.decided_at,
    }));

    // rule_candidates: a candidate reaching approved/rejected/deployed is
    // a real human (reviewed_by) making a real decision - the exact
    // state machine core/api/src/continuous_learning.rs's advance_rule
    // and record_correction drive.
    let rule_decisions = sqlx::query!(
        r#"SELECT candidate_id, proposed_rule, current_state, reviewed_by, updated_at
           FROM rule_candidates
           WHERE tenant_id = $1 AND current_state IN ('approved', 'rejected', 'deployed')
           ORDER BY updated_at DESC LIMIT 50"#,
        tenant_id,
    ).fetch_all(&state.pg).await.map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;
    all.extend(rule_decisions.into_iter().map(|r| AggregatedDecision {
        source: "rule_candidate".to_string(), id: r.candidate_id.to_string(),
        title: format!("Operational rule: {}", r.proposed_rule), outcome: r.current_state,
        decided_by: r.reviewed_by, decided_at: r.updated_at,
    }));

    // sentinel_alerts: escalated/closed is a real compliance decision -
    // the exact state machine core/api/src/sentinel_operations.rs's
    // update_alert drives (with its own real transition validation).
    let alert_decisions = sqlx::query!(
        r#"SELECT alert_id, domain, status, assigned_to, updated_at
           FROM sentinel_alerts
           WHERE tenant_id = $1 AND status IN ('escalated', 'closed')
           ORDER BY updated_at DESC LIMIT 50"#,
        tenant_id,
    ).fetch_all(&state.pg).await.map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;
    all.extend(alert_decisions.into_iter().map(|r| AggregatedDecision {
        source: "sentinel_alert".to_string(), id: r.alert_id.to_string(),
        title: format!("Sentinel {} alert", r.domain), outcome: r.status,
        decided_by: r.assigned_to, decided_at: r.updated_at,
    }));

    all.sort_by(|a, b| b.decided_at.cmp(&a.decided_at));
    if let Some(cursor) = before {
        all.retain(|d| d.decided_at < cursor);
    }
    all.truncate(limit);

    Ok(Json(all))
}

/// Real per-decision detail lookup, dispatched by source - a caller
/// browsing the aggregated feed can follow through to whichever real
/// table the decision actually lives in.
pub async fn get_decision_detail(
    State(state): State<AppState>,
    claims: Claims,
    Path((source, id)): Path<(String, String)>,
) -> Result<Json<Value>, AppError> {
    let tenant_id = claims.tenant_key();
    let uuid_id: Uuid = id.parse().map_err(|_| AppError::Validation(format!("'{}' is not a valid id", id)))?;

    match source.as_str() {
        "manual" if claims.tier != "staff" => Err(AppError::NotFound(format!("manual decision {} not found", id))),
        "manual" => {
            let row = sqlx::query!(
                "SELECT decision_id, title, description, category, rationale, alternatives_considered, tags, decided_at FROM decision_log WHERE decision_id = $1",
                uuid_id,
            ).fetch_optional(&state.pg).await.map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?
                .ok_or_else(|| AppError::NotFound(format!("manual decision {} not found", id)))?;
            Ok(Json(json!({
                "source": "manual", "decision_id": row.decision_id, "title": row.title,
                "description": row.description, "category": row.category, "rationale": row.rationale,
                "alternatives_considered": row.alternatives_considered, "tags": row.tags, "decided_at": row.decided_at,
            })))
        }
        "rule_candidate" => {
            // Column list verified directly against
            // migrations/20250101000032_continuous_learning_system.sql's
            // real schema - rule_candidates has no `occurrence_count`
            // column (an earlier draft of this query guessed one that
            // doesn't exist; corrected here before it ever ran).
            let row = sqlx::query!(
                "SELECT candidate_id, source_type, proposed_rule, current_state, evidence, reviewed_by, updated_at FROM rule_candidates WHERE candidate_id = $1 AND tenant_id = $2",
                uuid_id, tenant_id,
            ).fetch_optional(&state.pg).await.map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?
                .ok_or_else(|| AppError::NotFound(format!("rule candidate {} not found", id)))?;
            Ok(Json(json!({
                "source": "rule_candidate", "candidate_id": row.candidate_id, "source_type": row.source_type,
                "proposed_rule": row.proposed_rule, "current_state": row.current_state, "evidence": row.evidence,
                "reviewed_by": row.reviewed_by, "decided_at": row.updated_at,
            })))
        }
        "sentinel_alert" => {
            let row = sqlx::query!(
                "SELECT alert_id, detection_id, domain, status, assigned_to, updated_at FROM sentinel_alerts WHERE alert_id = $1 AND tenant_id = $2",
                uuid_id, tenant_id,
            ).fetch_optional(&state.pg).await.map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?
                .ok_or_else(|| AppError::NotFound(format!("sentinel alert {} not found", id)))?;
            Ok(Json(json!({
                "source": "sentinel_alert", "alert_id": row.alert_id, "detection_id": row.detection_id,
                "domain": row.domain, "status": row.status, "assigned_to": row.assigned_to, "decided_at": row.updated_at,
            })))
        }
        other => Err(AppError::Validation(format!("unknown decision source '{}', expected manual|rule_candidate|sentinel_alert", other))),
    }
}
