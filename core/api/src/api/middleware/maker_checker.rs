// backend/src/api/middleware/maker_checker.rs
// Maker-checker enforcement — blocks protected operations without a valid approval token

use axum::{
    extract::{Request, State},
    http::StatusCode,
    middleware::Next,
    response::{IntoResponse, Json, Response},
};
use serde_json::{json, Value};
use sqlx::Row;
use tracing::warn;
use crate::AppState;

// Operations that always require a prior approval record
const MAKER_CHECKER_ROUTES: &[(&str, &str)] = &[
    ("POST", "/api/v2/payroll/runs/:id/approve"),
    ("POST", "/api/v2/gl/journal/reverse"),
    ("POST", "/api/v2/erp/sync/:id"),
    ("POST", "/api/v2/credit/limit/:id"),
    // Real gap closed (task #333): jurisdiction rule changes affect
    // every tenant matching that jurisdiction, immediately - the same
    // blast radius as a credit-limit or journal-reversal change, but
    // previously had zero approval gate (governance::add_jurisdiction_rule
    // took a Claims param and never even read it).
    ("POST", "/api/v2/governance/jurisdiction-rules"),
];

fn requires_approval(method: &str, path: &str) -> bool {
    MAKER_CHECKER_ROUTES.iter().any(|(m, p)| {
        *m == method && route_pattern_matches(p, path)
    })
}

fn route_pattern_matches(pattern: &str, actual: &str) -> bool {
    let p: Vec<&str> = pattern.split('/').collect();
    let a: Vec<&str> = actual.split('/').collect();
    if p.len() != a.len() { return false; }
    p.iter().zip(a.iter()).all(|(ps, as_)| ps.starts_with(':') || ps == as_)
}

pub async fn maker_checker_middleware(
    State(state): State<AppState>,
    req: Request,
    next: Next,
) -> Response {
    let method = req.method().as_str().to_uppercase();
    let path   = req.uri().path().to_string();

    if !requires_approval(&method, &path) {
        return next.run(req).await;
    }

    // Extract approval_token from body
    let (parts, body) = req.into_parts();
    let bytes = match axum::body::to_bytes(body, 1024 * 1024).await {
        Ok(b)  => b,
        Err(_) => return (StatusCode::BAD_REQUEST, Json(json!({"error":"invalid_body"}))).into_response(),
    };

    let body_json: Value = match serde_json::from_slice(&bytes) {
        Ok(v)  => v,
        Err(_) => return (StatusCode::BAD_REQUEST, Json(json!({"error":"invalid_json"}))).into_response(),
    };

    let approval_token = match body_json.get("approval_token").and_then(|v| v.as_str()) {
        Some(t) => t.to_string(),
        None => {
            warn!(path=%path, "Maker-checker: approval_token missing");
            return (
                StatusCode::FORBIDDEN,
                Json(json!({
                    "error":   "approval_required",
                    "message": "This operation requires prior approval. Submit an approval request first.",
                    "path":    path,
                })),
            ).into_response();
        }
    };

    // Validate AND consume the approval in ONE atomic statement. It used to SELECT status='approved' and then
    // UPDATE to 'consumed' unconditionally, so two concurrent requests carrying the same token both passed the
    // SELECT and the approved operation (e.g. a payment) ran twice. Only one UPDATE can flip approved -> consumed.
    let approval = sqlx::query(
        r#"UPDATE approval_requests SET status = 'consumed'
           WHERE request_id::TEXT = $1
             AND status = 'approved'
             AND expires_at > NOW()
           RETURNING request_id, status, approved_by, expires_at, operation_type"#,
    )
    .bind(&approval_token)
    .fetch_optional(&state.pg)
    .await;

    match approval {
        Ok(Some(row)) => {
            let approved_by = row.get::<Option<String>, _>("approved_by").unwrap_or_default();
            let operation_type = row.get::<String, _>("operation_type");

            tracing::info!(
                path       = %path,
                approved_by = %approved_by,
                op_type    = %operation_type,
                "Maker-checker: approval consumed, proceeding"
            );

            let req = Request::from_parts(parts, axum::body::Body::from(bytes));
            next.run(req).await
        }
        Ok(None) => {
            warn!(path=%path, token=%approval_token, "Maker-checker: invalid or expired approval token");
            (
                StatusCode::FORBIDDEN,
                Json(json!({
                    "error":   "invalid_approval",
                    "message": "Approval token is invalid, expired, or already consumed",
                })),
            ).into_response()
        }
        Err(e) => {
            tracing::error!("Maker-checker DB error: {:?}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error":"internal_error"}))).into_response()
        }
    }
}
