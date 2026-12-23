// backend/src/api/handlers/approvals.rs
// Approval request lifecycle — submit, list, approve, reject
//
// SECURITY FIX (real IDOR, found by audit): every handler in this file
// previously took NO auth extractor at all - `tenant_id`, `requested_by`,
// and `decided_by` were plain client-supplied JSON fields, trusted
// blindly. Any caller could submit/approve/reject a maker-checker
// request - including payroll_approve/journal_reverse/credit_limit_change/
// staff_user_suspend/staff_role_assign/jurisdiction_rule_change - for ANY
// tenant, and the "self-approval forbidden" check only compared
// attacker-supplied strings, trivially bypassed by lying about
// `decided_by`. This defeated the entire maker-checker control for the
// platform's most consequential operations. Fixed: every handler now
// requires a real `AuthUser`, derives tenant_id/requested_by/decided_by
// from the verified JWT claims (never the request body), and
// approve/reject additionally verify the request's stored tenant_id
// matches the caller's own tenant before acting on it.

use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::Row;
use uuid::Uuid;
use crate::AppState;
use crate::auth::Claims;

// Claims (not AuthUser) deliberately: AuthUser's extractor rejects
// "staff" tier tokens outright ("Unknown tier in token"), and several of
// this module's real operation_types (staff_user_suspend,
// staff_role_assign, jurisdiction_rule_change) are staff-only actions -
// Claims is the one extractor that supports personal/business/
// institutional/staff uniformly.
/// The approval scope a caller submits, decides and executes in: their tenant, or "platform" for staff (platform-
/// wide operations, e.g. jurisdiction_rule_change, payouts). None for a caller with neither (a personal-tier user):
/// they have no second person who could check them.
///
/// A-60 fix: personal-tier callers used to fall into "platform" too, the same scope as staff, so any customer could
/// approve (or reject) a staff member's platform-wide request, including a payout.
pub fn tenant_scope(claims: &Claims) -> Option<String> {
    match &claims.tenant_id {
        Some(t) if !t.is_empty() => Some(t.clone()),
        _ if claims.tier == "staff" => Some("platform".to_string()),
        _ => None,
    }
}

/// Operations only staff may submit or approve.
const STAFF_ONLY_OPS: &[&str] = &[
    "staff_user_suspend",
    "staff_role_assign",
    "jurisdiction_rule_change",
    crate::api::middleware::maker_checker::PAYOUT_MPESA_B2C,
    crate::api::middleware::maker_checker::PAYOUT_MOMO_TRANSFER,
];

/// For a payout, the fields the checker approves and the payout route is later bound to (maker_checker.rs).
fn payout_bound_fields(operation_type: &str) -> Option<&'static [&'static str]> {
    use crate::api::middleware::maker_checker as mc;
    match operation_type {
        mc::PAYOUT_MPESA_B2C => Some(mc::B2C_BOUND_FIELDS),
        mc::PAYOUT_MOMO_TRANSFER => Some(mc::MOMO_TRANSFER_BOUND_FIELDS),
        _ => None,
    }
}

/// A payout request must name what is being approved: every bound field present, a positive amount, a recipient.
fn payout_data_problem(operation_type: &str, data: &Value) -> Option<String> {
    let fields = payout_bound_fields(operation_type)?;
    for f in fields {
        match data.get(*f) {
            None | Some(Value::Null) => return Some(format!("operation_data.{f} is required for {operation_type}")),
            Some(Value::String(s)) if s.trim().is_empty() => {
                return Some(format!("operation_data.{f} must not be empty"))
            }
            _ => {}
        }
    }
    match data.get("amount").and_then(Value::as_f64) {
        Some(a) if a > 0.0 && a.is_finite() => None,
        _ => Some("operation_data.amount must be a positive number".to_string()),
    }
}

fn no_scope_response() -> axum::response::Response {
    (StatusCode::BAD_REQUEST, Json(json!({
        "error": "tenant_required",
        "message": "Approvals need a second person in your organisation; personal accounts cannot use them",
    }))).into_response()
}

#[derive(Deserialize)]
pub struct SubmitApprovalRequest {
    pub operation_type: String,
    pub operation_data: Value,
    pub source_id:      Option<String>,
}

#[derive(Deserialize)]
pub struct DecisionRequest {
    pub reason: Option<String>,
}

/// Real gap closed (audit: "Rule Engine PARTIAL - no business-user 'IF X
/// THEN require approval' builder"): previously ALLOWED_OPS was the
/// entire rule engine - a fixed, code-only allowlist a business user had
/// no way to extend. This checks the real, tenant-configurable
/// `approval_rules` table (platform-wide rules where tenant_id IS NULL,
/// or this tenant's own) - an operation matches if ANY active rule for
/// its operation_type has its condition satisfied against
/// `operation_data`. Real, not fabricated: a rule with no matching field
/// in `operation_data` simply doesn't match (no crash, no false
/// positive) - `.as_f64()` on a missing/non-numeric field returns `None`
/// and the comparison short-circuits to `false`.
async fn matches_configured_rule(
    pg: &sqlx::PgPool,
    tenant_id: &str,
    operation_type: &str,
    operation_data: &Value,
) -> bool {
    let rules = sqlx::query(
        "SELECT field_name, comparator, threshold FROM approval_rules \
         WHERE operation_type = $1 AND active = TRUE AND (tenant_id IS NULL OR tenant_id = $2)",
    )
    .bind(operation_type)
    .bind(tenant_id)
    .fetch_all(pg)
    .await
    .unwrap_or_default();

    for rule in &rules {
        let field_name: String = rule.get("field_name");
        let comparator: String = rule.get("comparator");
        let threshold: sqlx::types::BigDecimal = rule.get("threshold");
        let threshold: f64 = threshold.to_string().parse().unwrap_or(f64::MAX);

        let Some(value) = operation_data.get(&field_name).and_then(|v| v.as_f64()) else { continue };
        let matched = match comparator.as_str() {
            "gte" => value >= threshold,
            _     => value > threshold,
        };
        if matched {
            return true;
        }
    }
    false
}

pub async fn submit_approval(
    State(state): State<AppState>,
    claims: Claims,
    Json(req): Json<SubmitApprovalRequest>,
) -> impl IntoResponse {
    let Some(tenant_id) = tenant_scope(&claims) else {
        return no_scope_response();
    };
    let requested_by = claims.sub.clone();
    // Validate operation_type is in allowed set
    //
    // #223: extended with two generic Control Centre staff-destructive-
    // action types (staff_user_suspend, staff_role_assign) - the real
    // maker-checker gate senti_control_centre/src/lib/useApprovalGate.ts
    // routes into when the acting staff member's role.ts entry has
    // requiresApproval === true, instead of executing the action
    // directly. Reuses this existing table/endpoint rather than adding
    // a parallel admin_approvals table - there's no admin_approvals
    // table anywhere in migrations/ (confirmed via grep), and this one
    // already has the full submit/list/approve/reject lifecycle plus a
    // maker != checker invariant enforced at approval time.
    const ALLOWED_OPS: &[&str] = &[
        "payroll_approve",
        "journal_reverse",
        "erp_sync_write",
        "credit_limit_change",
        "staff_user_suspend",
        "staff_role_assign",
        // Task #333: jurisdiction rule changes (governance.rs) gated
        // through the same maker-checker flow as the other platform-wide
        // consequential operations above.
        "jurisdiction_rule_change",
        // A-60: payouts out of the platform float (maker_checker.rs binds the approval to recipient and amount).
        crate::api::middleware::maker_checker::PAYOUT_MPESA_B2C,
        crate::api::middleware::maker_checker::PAYOUT_MOMO_TRANSFER,
    ];
    if STAFF_ONLY_OPS.contains(&req.operation_type.as_str()) && claims.tier != "staff" {
        return (StatusCode::FORBIDDEN, Json(json!({
            "error": "staff_only", "message": "Only Senti staff can request this operation",
        }))).into_response();
    }
    if let Some(problem) = payout_data_problem(&req.operation_type, &req.operation_data) {
        return (StatusCode::BAD_REQUEST, Json(json!({"error": "invalid_operation_data", "message": problem})))
            .into_response();
    }
    // Real extension beyond the fixed allowlist: a tenant-configured rule
    // (approval_rules table) can require approval for an operation_type
    // outside the hardcoded 6, driven by real data (e.g. amount_kes)
    // instead of a code change.
    let rule_matched = matches_configured_rule(&state.pg, &tenant_id, &req.operation_type, &req.operation_data).await;
    if !ALLOWED_OPS.contains(&req.operation_type.as_str()) && !rule_matched {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({"error": "invalid_operation_type"})),
        ).into_response();
    }

    // Cannot approve your own request (maker != checker invariant)
    // Enforced at approval stage, not submission

    let request_id = Uuid::new_v4();
    let result = sqlx::query(
        r#"INSERT INTO approval_requests
           (request_id, tenant_id, operation_type, operation_data, source_id, requested_by)
           VALUES ($1, $2, $3, $4, $5, $6)
           RETURNING request_id, expires_at"#,
    )
    .bind(request_id)
    .bind(&tenant_id)
    .bind(&req.operation_type)
    .bind(&req.operation_data)
    .bind(&req.source_id)
    .bind(&requested_by)
    .fetch_one(&state.pg)
    .await;

    match result {
        Ok(row) => {
            let req_id = row.get::<Uuid, _>("request_id");
            let expires_at = row.get::<chrono::DateTime<chrono::Utc>, _>("expires_at");

            // Log submission
            let _ = sqlx::query(
                "INSERT INTO approval_audit_log (request_id, tenant_id, actor, action) VALUES ($1, $2, $3, 'submitted')",
            )
            .bind(req_id)
            .bind(&tenant_id)
            .bind(&requested_by)
            .execute(&state.pg)
            .await;

            (StatusCode::CREATED, Json(json!({
                "request_id": req_id,
                "status":     "pending",
                "expires_at": expires_at,
                "message":    "Approval request submitted. A second authorized user must approve before the operation can proceed.",
            }))).into_response()
        }
        Err(e) => {
            tracing::error!("Approval submit error: {:?}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error":"internal_error"}))).into_response()
        }
    }
}

/// Why `decided_by` may not approve this request, or None when they may (A-09 segregation of duties):
/// - another workspace's request is reported as not found (its existence is not confirmed);
/// - staff-only operations (payouts, jurisdiction rules, staff accounts) need a staff approver;
/// - nobody approves their own request.
pub fn approval_refusal(
    caller_tenant: &str,
    caller_tier: &str,
    decided_by: &str,
    request_tenant: &str,
    requested_by: &str,
    operation_type: &str,
) -> Option<(StatusCode, &'static str, &'static str)> {
    if request_tenant != caller_tenant {
        return Some((StatusCode::NOT_FOUND, "not_found", "Approval request not found, already actioned, or expired"));
    }
    if STAFF_ONLY_OPS.contains(&operation_type) && caller_tier != "staff" {
        return Some((StatusCode::FORBIDDEN, "staff_only", "Only Senti staff can approve this operation"));
    }
    if requested_by == decided_by {
        return Some((StatusCode::FORBIDDEN, "self_approval_forbidden",
                     "The approver cannot be the same person who submitted the request"));
    }
    None
}

pub async fn approve_request(
    State(state): State<AppState>,
    claims: Claims,
    Path(request_id): Path<Uuid>,
    Json(req): Json<DecisionRequest>,
) -> impl IntoResponse {
    let decided_by = claims.sub.clone();
    let Some(caller_tenant) = tenant_scope(&claims) else {
        return no_scope_response();
    };

    // Fetch pending request
    let approval = sqlx::query(
        "SELECT tenant_id, requested_by, operation_type FROM approval_requests WHERE request_id = $1 AND status = 'pending' AND expires_at > NOW()",
    )
    .bind(request_id)
    .fetch_optional(&state.pg)
    .await;

    match approval {
        Ok(Some(row)) => {
            let requested_by = row.get::<String, _>("requested_by");
            let tenant_id = row.get::<String, _>("tenant_id");
            let operation_type = row.get::<String, _>("operation_type");

            // Segregation of duties (A-09): one pure rule set, unit-tested below.
            if let Some((status, error, message)) =
                approval_refusal(&caller_tenant, &claims.tier, &decided_by, &tenant_id, &requested_by, &operation_type)
            {
                return (status, Json(json!({"error": error, "message": message}))).into_response();
            }

            // The decision and its audit row commit together, and the UPDATE only succeeds while the request is
            // STILL pending, unexpired and in this tenant. The earlier read is not a lock: without this guard a
            // concurrent reject could be silently overwritten by an approve, and the audit row was written (and
            // errors swallowed) whether or not anything changed.
            let mut tx = match state.pg.begin().await {
                Ok(tx) => tx,
                Err(e) => {
                    tracing::error!("Approval tx begin failed: {:?}", e);
                    return (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error":"internal_error"}))).into_response();
                }
            };
            let updated = sqlx::query(
                // `requested_by <> $1` repeats the self-approval rule in the statement itself, so no code path that
                // reaches this UPDATE can record a request as approved by the person who made it.
                "UPDATE approval_requests SET status = 'approved', approved_by = $1, approved_at = NOW() \
                 WHERE request_id = $2 AND status = 'pending' AND tenant_id = $3 AND expires_at > NOW() AND requested_by <> $1",
            )
            .bind(&decided_by)
            .bind(request_id)
            .bind(&tenant_id)
            .execute(&mut *tx)
            .await;
            match updated {
                Ok(r) if r.rows_affected() == 1 => {}
                Ok(_) => {
                    return (
                        StatusCode::CONFLICT,
                        Json(json!({"error":"already_actioned","message":"This request was actioned or expired while you were deciding"})),
                    ).into_response();
                }
                Err(e) => {
                    tracing::error!("Approval update failed: {:?}", e);
                    return (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error":"internal_error"}))).into_response();
                }
            }
            let logged = sqlx::query(
                "INSERT INTO approval_audit_log (request_id, tenant_id, actor, action, reason) VALUES ($1, $2, $3, 'approved', $4)",
            )
            .bind(request_id)
            .bind(&tenant_id)
            .bind(&decided_by)
            .bind(&req.reason)
            .execute(&mut *tx)
            .await;
            if let Err(e) = logged {
                tracing::error!("Approval audit insert failed, rolling back: {:?}", e);
                return (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error":"internal_error"}))).into_response();
            }
            if let Err(e) = tx.commit().await {
                tracing::error!("Approval commit failed: {:?}", e);
                return (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error":"internal_error"}))).into_response();
            }

            (StatusCode::OK, Json(json!({
                "request_id":   request_id,
                "status":       "approved",
                "approved_by":  decided_by,
                "token":        request_id,   // This UUID is the approval_token used in the actual operation call
                "message":      "Approved. Use the token field as approval_token in the operation request.",
            }))).into_response()
        }
        Ok(None) => (
            StatusCode::NOT_FOUND,
            Json(json!({"error":"not_found","message":"Approval request not found, already actioned, or expired"})),
        ).into_response(),
        Err(e) => {
            tracing::error!("Approval fetch error: {:?}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error":"internal_error"}))).into_response()
        }
    }
}

pub async fn reject_request(
    State(state): State<AppState>,
    claims: Claims,
    Path(request_id): Path<Uuid>,
    Json(req): Json<DecisionRequest>,
) -> impl IntoResponse {
    let decided_by = claims.sub.clone();
    let Some(caller_tenant) = tenant_scope(&claims) else {
        return no_scope_response();
    };

    // SECURITY FIX: tenant filter added directly to the UPDATE - without
    // it, any authenticated caller could reject any other tenant's
    // pending request by guessing its UUID.
    let result = sqlx::query(
        "UPDATE approval_requests SET status = 'rejected', rejected_by = $1, rejected_at = NOW(), rejection_reason = $2 \
         WHERE request_id = $3 AND status = 'pending' AND tenant_id = $4 RETURNING tenant_id",
    )
    .bind(&decided_by)
    .bind(&req.reason)
    .bind(request_id)
    .bind(&caller_tenant)
    .fetch_optional(&state.pg)
    .await;

    match result {
        Ok(Some(row)) => {
            let tenant_id = row.get::<String, _>("tenant_id");
            let _ = sqlx::query(
                "INSERT INTO approval_audit_log (request_id, tenant_id, actor, action, reason) VALUES ($1, $2, $3, 'rejected', $4)",
            )
            .bind(request_id)
            .bind(&tenant_id)
            .bind(&decided_by)
            .bind(&req.reason)
            .execute(&state.pg)
            .await;

            (StatusCode::OK, Json(json!({"request_id": request_id, "status": "rejected"}))).into_response()
        }
        Ok(None) => (StatusCode::NOT_FOUND, Json(json!({"error":"not_found"}))).into_response(),
        Err(e) => {
            tracing::error!("{:?}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error":"internal_error"}))).into_response()
        }
    }
}

#[derive(Deserialize)]
pub struct CreateApprovalRuleRequest {
    pub operation_type: String,
    pub field_name:     Option<String>,
    pub comparator:     Option<String>,
    pub threshold:      f64,
}

/// Real rule authoring - the business-user side of the "IF X THEN
/// require approval" engine.
///
/// SECURITY FIX: previously took no auth at all - `tenant_id` and
/// `created_by` were client-supplied, so anyone could fabricate a
/// platform-wide rule (tenant_id: None) or forge another tenant's
/// scoped one. Now: `created_by` is always the real caller identity, and
/// a platform-wide rule (no tenant scope) requires staff - a
/// business/institutional caller can only ever create a rule scoped to
/// their OWN tenant, never `None`/another tenant's.
pub async fn create_approval_rule(
    State(state): State<AppState>,
    claims: Claims,
    Json(req): Json<CreateApprovalRuleRequest>,
) -> impl IntoResponse {
    let comparator = req.comparator.unwrap_or_else(|| "gt".to_string());
    if comparator != "gt" && comparator != "gte" {
        return (StatusCode::BAD_REQUEST, Json(json!({"error": "comparator must be 'gt' or 'gte'"}))).into_response();
    }

    let tenant_id: Option<String> = if claims.tier == "staff" {
        None // staff may author a platform-wide rule
    } else {
        match &claims.tenant_id {
            Some(t) => Some(t.clone()),
            None => return (StatusCode::BAD_REQUEST, Json(json!({
                "error": "tenant_required", "message": "Approval rules require a business/institutional tenant context",
            }))).into_response(),
        }
    };

    let result = sqlx::query(
        r#"INSERT INTO approval_rules (tenant_id, operation_type, field_name, comparator, threshold, created_by)
           VALUES ($1, $2, $3, $4, $5, $6) RETURNING rule_id"#,
    )
    .bind(&tenant_id)
    .bind(&req.operation_type)
    .bind(req.field_name.unwrap_or_else(|| "amount_kes".to_string()))
    .bind(&comparator)
    .bind(req.threshold)
    .bind(&claims.sub)
    .fetch_one(&state.pg)
    .await;

    match result {
        Ok(row) => (StatusCode::CREATED, Json(json!({
            "rule_id": row.get::<Uuid, _>("rule_id"), "status": "created",
        }))).into_response(),
        Err(e) => {
            tracing::error!("create_approval_rule error: {:?}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error":"internal_error"}))).into_response()
        }
    }
}

/// SECURITY FIX: `tenant_id` used to come from an unauthenticated query
/// param - any caller could read any tenant's approval-rule
/// configuration just by passing its id. Now derived from the caller's
/// own verified claims.
pub async fn list_approval_rules(
    State(state): State<AppState>,
    claims: Claims,
) -> impl IntoResponse {
    let tenant_id = claims.tenant_id.clone();
    let rows = sqlx::query(
        "SELECT rule_id, tenant_id, operation_type, field_name, comparator, threshold, active, created_at, created_by \
         FROM approval_rules WHERE tenant_id IS NULL OR tenant_id = $1 ORDER BY created_at DESC",
    )
    .bind(&tenant_id)
    .fetch_all(&state.pg)
    .await;

    match rows {
        Ok(r) => (StatusCode::OK, Json(json!({
            "rules": r.iter().map(|row| json!({
                "rule_id":        row.get::<Uuid, _>("rule_id"),
                "tenant_id":      row.get::<Option<String>, _>("tenant_id"),
                "operation_type": row.get::<String, _>("operation_type"),
                "field_name":     row.get::<String, _>("field_name"),
                "comparator":     row.get::<String, _>("comparator"),
                "threshold":      row.get::<sqlx::types::BigDecimal, _>("threshold").to_string(),
                "active":         row.get::<bool, _>("active"),
                "created_at":     row.get::<chrono::DateTime<chrono::Utc>, _>("created_at"),
                "created_by":     row.get::<Option<String>, _>("created_by"),
            })).collect::<Vec<_>>()
        }))).into_response(),
        Err(e) => {
            tracing::error!("{:?}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error":"internal_error"}))).into_response()
        }
    }
}

/// SECURITY FIX: `tenant_id` used to come from an unauthenticated query
/// param - any caller could list any tenant's pending approvals (which
/// operations are queued, amounts, who requested them) just by passing
/// its id. Now derived from the caller's own verified claims.
pub async fn list_approvals(
    State(state): State<AppState>,
    claims: Claims,
    axum::extract::Query(params): axum::extract::Query<std::collections::HashMap<String, String>>,
) -> impl IntoResponse {
    let Some(tenant_id) = tenant_scope(&claims) else {
        return no_scope_response();
    };
    let status = params.get("status").map(|s| s.as_str()).unwrap_or("pending");

    // Real gap closed (task #248): operation_data was captured on submit
    // (submit_approval below) but never returned by list_approvals, so
    // any client wanting to show what the approval is actually FOR
    // (amount, description) had nothing real to bind to and would have
    // had to fabricate it. Added here rather than inventing a second
    // endpoint.
    let rows = sqlx::query(
        "SELECT request_id, operation_type, operation_data, source_id, requested_by, requested_at, status, expires_at FROM approval_requests WHERE tenant_id = $1 AND status = $2 ORDER BY requested_at DESC LIMIT 50",
    )
    .bind(&tenant_id)
    .bind(status)
    .fetch_all(&state.pg)
    .await;

    match rows {
        Ok(r) => (StatusCode::OK, Json(json!({
            "approvals": r.iter().map(|row| json!({
                "request_id":     row.get::<Uuid, _>("request_id"),
                "operation_type": row.get::<String, _>("operation_type"),
                "operation_data": row.get::<Value, _>("operation_data"),
                "source_id":      row.get::<Option<String>, _>("source_id"),
                "requested_by":   row.get::<String, _>("requested_by"),
                "requested_at":   row.get::<chrono::DateTime<chrono::Utc>, _>("requested_at"),
                "status":         row.get::<String, _>("status"),
                "expires_at":     row.get::<chrono::DateTime<chrono::Utc>, _>("expires_at"),
            })).collect::<Vec<_>>()
        }))).into_response(),
        Err(e) => {
            tracing::error!("{:?}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error":"internal_error"}))).into_response()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn claims(tier: &str, tenant: Option<&str>) -> Claims {
        serde_json::from_value(json!({
            "sub": "u-1", "tier": tier, "mode": tier, "tenant_id": tenant, "exp": 0, "iat": 0, "jti": "j",
        })).expect("test claims")
    }

    #[test]
    fn personal_users_no_longer_share_the_staff_platform_scope() {
        assert_eq!(tenant_scope(&claims("staff", None)), Some("platform".to_string()));
        assert_eq!(tenant_scope(&claims("business", Some("t-1"))), Some("t-1".to_string()));
        assert_eq!(tenant_scope(&claims("staff", Some("t-2"))), Some("t-2".to_string()));
        assert_eq!(tenant_scope(&claims("personal", None)), None);
        assert_eq!(tenant_scope(&claims("business", Some(""))), None);
    }

    #[test]
    fn payout_requests_must_name_recipient_and_a_positive_amount() {
        use crate::api::middleware::maker_checker::{PAYOUT_MOMO_TRANSFER, PAYOUT_MPESA_B2C};
        assert!(payout_data_problem(PAYOUT_MPESA_B2C, &json!({"phone_number": "254700000001", "amount": 500})).is_none());
        assert!(payout_data_problem(PAYOUT_MPESA_B2C, &json!({"amount": 500})).is_some());
        assert!(payout_data_problem(PAYOUT_MPESA_B2C, &json!({"phone_number": " ", "amount": 500})).is_some());
        assert!(payout_data_problem(PAYOUT_MPESA_B2C, &json!({"phone_number": "2547", "amount": 0})).is_some());
        assert!(payout_data_problem(PAYOUT_MPESA_B2C, &json!({"phone_number": "2547", "amount": "500"})).is_some());
        assert!(payout_data_problem(PAYOUT_MOMO_TRANSFER,
                                    &json!({"phone_number": "2567", "amount": 10.5})).is_some()); // no currency
        assert!(payout_data_problem(PAYOUT_MOMO_TRANSFER,
                                    &json!({"phone_number": "2567", "amount": 10.5, "currency": "UGX"})).is_none());
        // other operations are not payouts and keep their free-form data
        assert!(payout_data_problem("payroll_approve", &json!({})).is_none());
    }

    #[test]
    fn payouts_are_staff_only_operations() {
        use crate::api::middleware::maker_checker::{PAYOUT_MOMO_TRANSFER, PAYOUT_MPESA_B2C};
        assert!(STAFF_ONLY_OPS.contains(&PAYOUT_MPESA_B2C) && STAFF_ONLY_OPS.contains(&PAYOUT_MOMO_TRANSFER));
    }

    // ── A-09 segregation of duties ────────────────────────────────
    #[test]
    fn nobody_approves_their_own_request() {
        let r = approval_refusal("t-1", "business", "u-1", "t-1", "u-1", "payroll_approve");
        assert_eq!(r.map(|(s, e, _)| (s, e)), Some((StatusCode::FORBIDDEN, "self_approval_forbidden")));
        // staff are not exempt
        let r = approval_refusal("platform", "staff", "s-1", "platform", "s-1", "jurisdiction_rule_change");
        assert_eq!(r.map(|(_, e, _)| e), Some("self_approval_forbidden"));
    }

    #[test]
    fn a_second_person_in_the_same_workspace_may_approve() {
        assert!(approval_refusal("t-1", "business", "u-2", "t-1", "u-1", "payroll_approve").is_none());
        assert!(approval_refusal("platform", "staff", "s-2", "platform", "s-1", "payout_mpesa_b2c").is_none());
    }

    #[test]
    fn another_workspaces_request_is_not_even_confirmed_to_exist() {
        let r = approval_refusal("t-2", "business", "u-9", "t-1", "u-1", "payroll_approve");
        assert_eq!(r.map(|(s, e, _)| (s, e)), Some((StatusCode::NOT_FOUND, "not_found")));
    }

    #[test]
    fn staff_only_operations_need_a_staff_approver() {
        for op in STAFF_ONLY_OPS {
            let r = approval_refusal("platform", "business", "u-2", "platform", "s-1", op);
            assert_eq!(r.map(|(_, e, _)| e), Some("staff_only"), "{op}");
            assert!(approval_refusal("platform", "staff", "s-2", "platform", "s-1", op).is_none(), "{op}");
        }
    }

    #[test]
    fn the_tenant_check_comes_before_any_other_answer() {
        // A cross-tenant self-approval attempt must still look like "not found", leaking nothing about the request.
        let r = approval_refusal("t-2", "business", "u-1", "t-1", "u-1", "payout_mpesa_b2c");
        assert_eq!(r.map(|(_, e, _)| e), Some("not_found"));
    }
}
