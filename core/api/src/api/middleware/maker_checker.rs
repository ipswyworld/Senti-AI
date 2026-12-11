// backend/src/api/middleware/maker_checker.rs
// Maker-checker enforcement — blocks protected operations without a valid approval token.
//
// An approval token is a request_id from approval_requests that a SECOND person approved (approvals.rs enforces
// maker != checker). It unlocks exactly one call, and only the call it was approved for:
//
//   * operation type: the route's operation type must be the approved one (a payroll approval cannot unlock a payout);
//   * scope: the caller must be in the approval's tenant scope (approvals::tenant_scope);
//   * subject: on `/:id` routes the path id must be the approval's source_id;
//   * money: on payout routes the recipient and amount in the body must be the ones the checker approved
//     (operation_data must contain them), so an approval for KES 100 to one phone cannot send KES 1,000,000 to another;
//   * once: the token is consumed in the same UPDATE that checks all of the above.

use axum::{
    extract::{Request, State},
    http::StatusCode,
    middleware::Next,
    response::{IntoResponse, Json, Response},
};
use serde_json::{json, Map, Value};
use sqlx::Row;
use tracing::warn;
use crate::AppState;

/// What, besides the operation type and scope, an approval token is bound to on a route.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Binding {
    /// Nothing more (the operation's subject is in a body the approval does not describe field by field).
    OperationOnly,
    /// The `:id` path segment must equal the approval's source_id.
    PathId,
    /// Each of these body fields must equal the same field in the approved operation_data.
    BodyFields(&'static [&'static str]),
}

pub const PAYOUT_MPESA_B2C: &str = "payout_mpesa_b2c";
pub const PAYOUT_MOMO_TRANSFER: &str = "payout_momo_transfer";
pub const B2C_BOUND_FIELDS: &[&str] = &["phone_number", "amount"];
pub const MOMO_TRANSFER_BOUND_FIELDS: &[&str] = &["phone_number", "amount", "currency"];

/// Operations that always require a prior approval record: (method, route, operation type, binding).
const MAKER_CHECKER_ROUTES: &[(&str, &str, &str, Binding)] = &[
    ("POST", "/api/v2/payroll/runs/:id/approve", "payroll_approve", Binding::PathId),
    ("POST", "/api/v2/gl/journal/reverse", "journal_reverse", Binding::OperationOnly),
    ("POST", "/api/v2/erp/sync/:id", "erp_sync_write", Binding::PathId),
    ("POST", "/api/v2/credit/limit/:id", "credit_limit_change", Binding::PathId),
    // Real gap closed (task #333): jurisdiction rule changes affect
    // every tenant matching that jurisdiction, immediately - the same
    // blast radius as a credit-limit or journal-reversal change, but
    // previously had zero approval gate (governance::add_jurisdiction_rule
    // took a Claims param and never even read it).
    ("POST", "/api/v2/governance/jurisdiction-rules", "jurisdiction_rule_change", Binding::OperationOnly),
    // A-60: payouts send money out of the platform's own float to any phone number. Staff-only already
    // (middleware/staff_routes.rs); now also a second staff member must approve the exact recipient and amount.
    ("POST", "/api/v2/payments/b2c", PAYOUT_MPESA_B2C, Binding::BodyFields(B2C_BOUND_FIELDS)),
    ("POST", "/api/v2/momo/transfer", PAYOUT_MOMO_TRANSFER, Binding::BodyFields(MOMO_TRANSFER_BOUND_FIELDS)),
];

/// The protected route this request hits, if any: (operation type, binding, the `:id` value if the route has one).
fn protected_route<'a>(method: &str, path: &'a str) -> Option<(&'static str, Binding, Option<&'a str>)> {
    MAKER_CHECKER_ROUTES.iter().find_map(|(m, p, op, binding)| {
        if *m != method {
            return None;
        }
        match_route(p, path).map(|id| (*op, *binding, id))
    })
}

/// None when `actual` does not match `pattern`; Some(the `:id` segment, if the pattern has one) when it does.
fn match_route<'a>(pattern: &str, actual: &'a str) -> Option<Option<&'a str>> {
    let p: Vec<&str> = pattern.split('/').collect();
    let a: Vec<&'a str> = actual.split('/').collect();
    if p.len() != a.len() {
        return None;
    }
    let mut id = None;
    for (ps, as_) in p.iter().zip(a.iter()) {
        if ps.starts_with(':') {
            if as_.is_empty() {
                return None;
            }
            id = Some(*as_);
        } else if ps != as_ {
            return None;
        }
    }
    Some(id)
}

/// The JSON object operation_data must contain for a body-bound route: each bound field with the body's value
/// (null when the body lacks it, which no approved operation_data will contain).
fn bound_object(fields: &[&str], body: &Value) -> Value {
    let mut m = Map::new();
    for f in fields {
        m.insert((*f).to_string(), body.get(*f).cloned().unwrap_or(Value::Null));
    }
    Value::Object(m)
}

fn deny(status: StatusCode, error: &str, message: &str) -> Response {
    (status, Json(json!({"error": error, "message": message}))).into_response()
}

pub async fn maker_checker_middleware(
    State(state): State<AppState>,
    req: Request,
    next: Next,
) -> Response {
    let method = req.method().as_str().to_uppercase();
    let path   = req.uri().path().to_string();

    let Some((operation_type, binding, path_id)) = protected_route(&method, &path) else {
        return next.run(req).await;
    };
    let path_id = path_id.map(str::to_string);

    // This layer runs before rls_context_middleware, so the caller is read from the token here.
    let claims = req.headers()
        .get("Authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(crate::auth::jwt::extract_from_header)
        .and_then(|token| crate::auth::jwt::verify(token, &state.config.jwt_secret).ok());
    let Some(claims) = claims else {
        return deny(StatusCode::UNAUTHORIZED, "unauthorized", "Sign in to perform this operation");
    };
    let Some(scope) = crate::api::handlers::approvals::tenant_scope(&claims) else {
        return deny(StatusCode::FORBIDDEN, "tenant_required",
                    "This operation needs approval from a second person in your organisation");
    };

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
                    "operation_type": operation_type,
                    "path":    path,
                })),
            ).into_response();
        }
    };

    let (source_id, contains): (Option<String>, Value) = match binding {
        Binding::OperationOnly => (None, json!({})),
        Binding::PathId => (path_id, json!({})),
        Binding::BodyFields(fields) => (None, bound_object(fields, &body_json)),
    };

    // Validate AND consume the approval in ONE atomic statement. It used to SELECT status='approved' and then
    // UPDATE to 'consumed' unconditionally, so two concurrent requests carrying the same token both passed the
    // SELECT and the approved operation (e.g. a payment) ran twice. Only one UPDATE can flip approved -> consumed.
    // Every binding is part of the same WHERE, so a token that does not fit this call is left unconsumed.
    let approval = sqlx::query(
        r#"UPDATE approval_requests SET status = 'consumed'
           WHERE request_id::TEXT = $1
             AND status = 'approved'
             AND expires_at > NOW()
             AND operation_type = $2
             AND tenant_id = $3
             AND ($4::TEXT IS NULL OR source_id = $4)
             AND operation_data @> $5::JSONB
           RETURNING request_id, status, approved_by, requested_by, expires_at, operation_type"#,
    )
    .bind(&approval_token)
    .bind(operation_type)
    .bind(&scope)
    .bind(&source_id)
    .bind(&contains)
    .fetch_optional(&state.pg)
    .await;

    match approval {
        Ok(Some(row)) => {
            let approved_by = row.get::<Option<String>, _>("approved_by").unwrap_or_default();
            let requested_by = row.get::<String, _>("requested_by");

            tracing::info!(
                path         = %path,
                approved_by  = %approved_by,
                requested_by = %requested_by,
                executed_by  = %claims.sub,
                op_type      = %operation_type,
                "Maker-checker: approval consumed, proceeding"
            );

            let req = Request::from_parts(parts, axum::body::Body::from(bytes));
            next.run(req).await
        }
        Ok(None) => {
            warn!(path=%path, op_type=%operation_type, "Maker-checker: approval token does not fit this call");
            (
                StatusCode::FORBIDDEN,
                Json(json!({
                    "error":   "invalid_approval",
                    "message": "Approval token is invalid, expired, already used, or was approved for a different \
                                operation, subject or amount",
                })),
            ).into_response()
        }
        Err(e) => {
            tracing::error!("Maker-checker DB error: {:?}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error":"internal_error"}))).into_response()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn payout_routes_are_protected_and_bound_to_recipient_and_amount() {
        let (op, b, id) = protected_route("POST", "/api/v2/payments/b2c").expect("b2c protected");
        assert_eq!((op, b, id), (PAYOUT_MPESA_B2C, Binding::BodyFields(B2C_BOUND_FIELDS), None));
        let (op, b, _) = protected_route("POST", "/api/v2/momo/transfer").expect("momo protected");
        assert_eq!((op, b), (PAYOUT_MOMO_TRANSFER, Binding::BodyFields(MOMO_TRANSFER_BOUND_FIELDS)));
        // customer-facing neighbours are not
        assert!(protected_route("POST", "/api/v2/payments/stk-push").is_none());
        assert!(protected_route("POST", "/api/v2/momo/request-to-pay").is_none());
        assert!(protected_route("GET", "/api/v2/payments/b2c").is_none());
    }

    #[test]
    fn id_routes_bind_the_path_id() {
        assert_eq!(protected_route("POST", "/api/v2/payroll/runs/run-7/approve"),
                   Some(("payroll_approve", Binding::PathId, Some("run-7"))));
        assert_eq!(protected_route("POST", "/api/v2/credit/limit/c-1"),
                   Some(("credit_limit_change", Binding::PathId, Some("c-1"))));
        assert!(protected_route("POST", "/api/v2/payroll/runs//approve").is_none());
        assert!(protected_route("POST", "/api/v2/payroll/runs/a/b/approve").is_none());
    }

    #[test]
    fn bound_object_takes_the_body_values_and_nulls_what_is_missing() {
        let body = json!({"phone_number": "254700000001", "amount": 1000, "remarks": "x", "approval_token": "t"});
        assert_eq!(bound_object(B2C_BOUND_FIELDS, &body), json!({"phone_number": "254700000001", "amount": 1000}));
        assert_eq!(bound_object(MOMO_TRANSFER_BOUND_FIELDS, &body),
                   json!({"phone_number": "254700000001", "amount": 1000, "currency": null}));
    }
}
