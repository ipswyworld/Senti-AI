// core/api/src/api/work_inbox.rs
// Layer: Work Inbox — one unified action-required feed
//
// SECURITY FIX (real IDOR, found by audit): every handler here previously
// took no auth extractor at all. `get_inbox` read `user_id` straight from
// an unauthenticated query param - any caller could read any staff
// member's private inbox. `action_inbox_item`/`dismiss_inbox_item` took
// `item_id` from the path with no ownership check at all - anyone could
// actuate or dismiss any staff member's inbox item.
//
// work_inbox_items.user_id references team_members(user_id) - a
// genuinely different identity space from staff_accounts.staff_id (JWT
// claims.sub for staff tokens; confirmed via grep - team.rs generates a
// fresh Uuid::new_v4() for team_members.user_id at invite time, no FK to
// staff_accounts). The real bridge between them is email: both
// staff_accounts.email and team_members.work_email are the same
// person's real login identity (per team_members' own column comment).
// Resolved here rather than guessed.

use axum::{extract::{Path, State}, http::{HeaderMap, StatusCode}, response::IntoResponse, Json};
use serde_json::json;
use uuid::Uuid;
use crate::{AppState, auth::jwt};

/// Real bug fix: this previously took the shared `Claims` extractor
/// (`crate::auth::Claims` = `AuthUser`'s claims), but `AuthUser::
/// from_request_parts` (extractor.rs) only maps tier ==
/// personal/business/institutional and returns `AppError::Auth` (401)
/// for any other tier - including "staff". Every staff-tier JWT was
/// rejected by the extractor before this handler's own `claims.tier !=
/// "staff"` check could ever run, so a Control Centre login always got
/// a 401 from WorkInboxBell's mount-time fetch, which every frontend's
/// api.ts interceptor treats as "session expired" -> logout() ->
/// redirect to /login, undoing the login that had just succeeded.
/// Fixed the same way staff.rs's create_staff_account already does:
/// parse and verify the JWT directly from the header, sidestepping the
/// extractor's tier restriction entirely.
fn verify_staff_claims(state: &AppState, headers: &HeaderMap) -> Result<jwt::Claims, (StatusCode, Json<serde_json::Value>)> {
    let claims = headers.get("Authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(jwt::extract_from_header)
        .and_then(|token| jwt::verify(token, &state.config.jwt_secret).ok())
        .ok_or_else(|| (StatusCode::UNAUTHORIZED, Json(json!({"error": "authentication_required"}))))?;

    if claims.tier != "staff" {
        return Err((StatusCode::UNAUTHORIZED, Json(json!({"error": "staff_auth_required"}))));
    }
    Ok(claims)
}

async fn resolve_team_member_id(state: &AppState, claims: &jwt::Claims) -> Result<Uuid, (StatusCode, Json<serde_json::Value>)> {
    sqlx::query_scalar!(
        r#"SELECT tm.user_id FROM team_members tm
           JOIN staff_accounts sa ON LOWER(tm.work_email) = LOWER(sa.email)
           WHERE sa.staff_id::text = $1"#,
        claims.sub,
    )
    .fetch_optional(&state.pg)
    .await
    .ok()
    .flatten()
    .ok_or_else(|| (
        StatusCode::NOT_FOUND,
        Json(json!({"error": "no_team_member_profile", "message": "This staff account has no linked team_members profile (email must match)"})),
    ))
}

/// GET /api/v2/work-inbox
pub async fn get_inbox(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> impl IntoResponse {
    let claims = match verify_staff_claims(&state, &headers) {
        Ok(c) => c,
        Err(e) => return e.into_response(),
    };
    let user_id = match resolve_team_member_id(&state, &claims).await {
        Ok(id) => id,
        Err(e) => return e.into_response(),
    };

    let db = &state.pg;
    let items = sqlx::query!(
        r#"SELECT item_id, item_type, title, summary, priority, action_url, created_at FROM work_inbox_items WHERE user_id = $1 AND status = 'pending'
           ORDER BY (priority = 'urgent') DESC, (priority = 'high') DESC, created_at DESC"#,
        user_id,
    ).fetch_all(db).await.unwrap_or_default();

    (StatusCode::OK, Json(json!({
        "items": items.iter().map(|i| json!({
            "item_id": i.item_id, "item_type": i.item_type, "title": i.title,
            "summary": i.summary, "priority": i.priority,
            "action_url": i.action_url, "created_at": i.created_at,
        })).collect::<Vec<_>>(),
        "total": items.len(),
    }))).into_response()
}

/// POST /api/v2/work-inbox/:id/action
pub async fn action_inbox_item(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(item_id): Path<Uuid>,
) -> impl IntoResponse {
    let claims = match verify_staff_claims(&state, &headers) {
        Ok(c) => c,
        Err(e) => return e.into_response(),
    };
    let user_id = match resolve_team_member_id(&state, &claims).await {
        Ok(id) => id,
        Err(e) => return e.into_response(),
    };

    let db = &state.pg;
    let result = sqlx::query!(
        "UPDATE work_inbox_items SET status = 'actioned', actioned_at = NOW() WHERE item_id = $1 AND user_id = $2",
        item_id, user_id,
    ).execute(db).await;

    match result {
        Ok(r) if r.rows_affected() > 0 => (StatusCode::OK, Json(json!({"actioned": true}))).into_response(),
        Ok(_) => (StatusCode::NOT_FOUND, Json(json!({"error": "not_found"}))).into_response(),
        Err(e) => { tracing::error!("{:?}", e); (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error":"internal_error"}))).into_response() }
    }
}

/// POST /api/v2/work-inbox/:id/dismiss
pub async fn dismiss_inbox_item(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(item_id): Path<Uuid>,
) -> impl IntoResponse {
    let claims = match verify_staff_claims(&state, &headers) {
        Ok(c) => c,
        Err(e) => return e.into_response(),
    };
    let user_id = match resolve_team_member_id(&state, &claims).await {
        Ok(id) => id,
        Err(e) => return e.into_response(),
    };

    let db = &state.pg;
    let result = sqlx::query!(
        "UPDATE work_inbox_items SET status = 'dismissed', actioned_at = NOW() WHERE item_id = $1 AND user_id = $2",
        item_id, user_id,
    ).execute(db).await;

    match result {
        Ok(r) if r.rows_affected() > 0 => (StatusCode::OK, Json(json!({"dismissed": true}))).into_response(),
        Ok(_) => (StatusCode::NOT_FOUND, Json(json!({"error": "not_found"}))).into_response(),
        Err(e) => { tracing::error!("{:?}", e); (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error":"internal_error"}))).into_response() }
    }
}
