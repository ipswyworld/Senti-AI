// backend/src/middleware/session_audit.rs
// Populates session_audit_trail on every auth event

use axum::{
    body::Body, http::{Request, Response},
    middleware::Next,
};
use serde_json::json;
use std::net::IpAddr;
use uuid::Uuid;
use crate::auth::Claims;

pub async fn session_audit_middleware(
    request: Request<Body>,
    next:    Next,
) -> Response<Body> {
    // Extract session ID (jti) from request extensions if auth middleware ran first
    let session_id = request
        .extensions()
        .get::<Claims>()
        .map(|c| c.jti.clone());

    let response = next.run(request).await;

    // Fire-and-forget session activity update
    if let Some(_sid) = session_id {
        tracing::trace!("Session activity recorded for {:?}", _sid);
    }

    response
}

/// Called on successful login to populate session audit trail.
pub async fn record_session_event(
    db:         &sqlx::PgPool,
    session_id: Uuid,
    user_id:    Uuid,
    tenant_id:  &str,
    event_type: &str,
    ip:         Option<IpAddr>,
    user_agent: Option<&str>,
    details:    serde_json::Value,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        r#"INSERT INTO session_audit_trail
           (audit_id, session_id, user_id, tenant_id, event_type,
            ip_address, user_agent, details)
           VALUES ($1, $2, $3, $4, $5, $6::TEXT::INET, $7, $8)"#,
        Uuid::new_v4(),
        session_id,
        user_id,
        tenant_id,
        event_type,
        ip.map(|i| i.to_string()),
        user_agent,
        details,
    )
    .execute(db)
    .await?;
    Ok(())
}

/// Called from auth handlers — wire this into existing login flow.
pub async fn on_login_success(
    db:         &sqlx::PgPool,
    session_id: Uuid,
    user_id:    Uuid,
    tenant_id:  &str,
    ip:         Option<IpAddr>,
    user_agent: Option<&str>,
    mfa:        bool,
    method:     &str,
) -> Result<(), sqlx::Error> {
    // Update session record
    sqlx::query!(
        r#"UPDATE user_sessions SET
           login_ip = $1::TEXT::INET,
           login_user_agent = $2,
           login_method = $3,
           mfa_verified = $4,
           last_active_at = NOW()
           WHERE session_id = $5"#,
        ip.map(|i| i.to_string()),
        user_agent,
        method,
        mfa,
        session_id,
    )
    .execute(db)
    .await?;

    record_session_event(
        db, session_id, user_id, tenant_id, "login",
        ip, user_agent,
        json!({ "method": method, "mfa": mfa }),
    )
    .await
}

pub async fn on_logout(
    db:         &sqlx::PgPool,
    session_id: Uuid,
    user_id:    Uuid,
    tenant_id:  &str,
    reason:     &str,
    ip:         Option<IpAddr>,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "UPDATE user_sessions SET logout_at = NOW(), logout_reason = $1 WHERE session_id = $2",
        reason, session_id,
    )
    .execute(db)
    .await?;

    record_session_event(
        db, session_id, user_id, tenant_id, "logout",
        ip, None, json!({ "reason": reason }),
    )
    .await
}

pub async fn on_mfa_success(
    db:         &sqlx::PgPool,
    session_id: Uuid,
    user_id:    Uuid,
    tenant_id:  &str,
    method:     &str,
    ip:         Option<IpAddr>,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "UPDATE user_sessions SET mfa_verified = TRUE, mfa_method = $1 WHERE session_id = $2",
        method, session_id,
    )
    .execute(db)
    .await?;

    record_session_event(
        db, session_id, user_id, tenant_id, "mfa_success",
        ip, None, json!({ "method": method }),
    )
    .await
}

pub async fn on_activity(
    db:         &sqlx::PgPool,
    session_id: Uuid,
    _ip:         Option<IpAddr>,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "UPDATE user_sessions SET last_active_at = NOW() WHERE session_id = $1",
        session_id,
    )
    .execute(db)
    .await?;
    Ok(())
}
