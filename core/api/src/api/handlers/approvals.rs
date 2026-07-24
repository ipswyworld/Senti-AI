// backend/src/api/handlers/approvals.rs
// Approval request lifecycle — submit, list, approve, reject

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

#[derive(Deserialize)]
pub struct SubmitApprovalRequest {
    pub tenant_id:      String,
    pub operation_type: String,
    pub operation_data: Value,
    pub source_id:      Option<String>,
    pub requested_by:   String,
}

#[derive(Deserialize)]
pub struct DecisionRequest {
    pub decided_by: String,
    pub reason:     Option<String>,
}

pub async fn submit_approval(
    State(state): State<AppState>,
    Json(req): Json<SubmitApprovalRequest>,
) -> impl IntoResponse {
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
    ];
    if !ALLOWED_OPS.contains(&req.operation_type.as_str()) {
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
    .bind(&req.tenant_id)
    .bind(&req.operation_type)
    .bind(&req.operation_data)
    .bind(&req.source_id)
    .bind(&req.requested_by)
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
            .bind(&req.tenant_id)
            .bind(&req.requested_by)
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

pub async fn approve_request(
    State(state): State<AppState>,
    Path(request_id): Path<Uuid>,
    Json(req): Json<DecisionRequest>,
) -> impl IntoResponse {
    // Fetch pending request
    let approval = sqlx::query(
        "SELECT tenant_id, requested_by FROM approval_requests WHERE request_id = $1 AND status = 'pending' AND expires_at > NOW()",
    )
    .bind(request_id)
    .fetch_optional(&state.pg)
    .await;

    match approval {
        Ok(Some(row)) => {
            let requested_by = row.get::<String, _>("requested_by");
            let tenant_id = row.get::<String, _>("tenant_id");

            // Maker-checker invariant: approver cannot be the same as requester
            if requested_by == req.decided_by {
                return (
                    StatusCode::FORBIDDEN,
                    Json(json!({
                        "error":   "self_approval_forbidden",
                        "message": "The approver cannot be the same person who submitted the request",
                    })),
                ).into_response();
            }

            let _ = sqlx::query(
                "UPDATE approval_requests SET status = 'approved', approved_by = $1, approved_at = NOW() WHERE request_id = $2",
            )
            .bind(&req.decided_by)
            .bind(request_id)
            .execute(&state.pg)
            .await;

            let _ = sqlx::query(
                "INSERT INTO approval_audit_log (request_id, tenant_id, actor, action, reason) VALUES ($1, $2, $3, 'approved', $4)",
            )
            .bind(request_id)
            .bind(&tenant_id)
            .bind(&req.decided_by)
            .bind(&req.reason)
            .execute(&state.pg)
            .await;

            (StatusCode::OK, Json(json!({
                "request_id":   request_id,
                "status":       "approved",
                "approved_by":  req.decided_by,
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
    Path(request_id): Path<Uuid>,
    Json(req): Json<DecisionRequest>,
) -> impl IntoResponse {
    let result = sqlx::query(
        "UPDATE approval_requests SET status = 'rejected', rejected_by = $1, rejected_at = NOW(), rejection_reason = $2 WHERE request_id = $3 AND status = 'pending' RETURNING tenant_id",
    )
    .bind(&req.decided_by)
    .bind(&req.reason)
    .bind(request_id)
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
            .bind(&req.decided_by)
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

pub async fn list_approvals(
    State(state): State<AppState>,
    axum::extract::Query(params): axum::extract::Query<std::collections::HashMap<String, String>>,
) -> impl IntoResponse {
    let tenant_id = match params.get("tenant_id") {
        Some(t) => t.clone(),
        None    => return (StatusCode::BAD_REQUEST, Json(json!({"error":"tenant_id required"}))).into_response(),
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
