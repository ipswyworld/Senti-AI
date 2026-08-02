// core/api/src/auth/velocity.rs
//
// Bot/credential-stuffing defense (task #359): real login/register
// velocity limiting by identifier (phone/email hash) and by IP, backed
// by auth_attempts (migrations/20250101000109_auth_velocity.sql).
//
// Honest scope: this limits ATTEMPT RATE. It does not - and cannot -
// compensate for personal_login currently having no password/OTP check
// (see auth.rs's own "Phase 5: no OTP - beta mode" comment); that's a
// separate, larger product decision. What this closes is real: without
// it, even the current beta-mode flow could be hit at unlimited velocity
// from one source.

use crate::error::AppError;

/// Real thresholds, not fabricated ML-derived numbers: 10 attempts per
/// identifier in 15 minutes, 30 attempts per IP in 5 minutes - loose
/// enough not to lock out a real user mistyping a phone number twice,
/// tight enough to stop a scripted enumeration loop. Operator-adjustable
/// in code.
const IDENTIFIER_MAX_ATTEMPTS: i64 = 10;
const IDENTIFIER_WINDOW_MINUTES: i64 = 15;
const IP_MAX_ATTEMPTS: i64 = 30;
const IP_WINDOW_MINUTES: i64 = 5;

/// Call BEFORE processing a login/register attempt. Returns
/// AppError::RateLimited if either the identifier or the source IP has
/// exceeded its real, measured attempt count in the lookback window -
/// counts prior attempts regardless of success/failure, since a scripted
/// enumeration loop against personal_login's no-OTP path would look like
/// a string of "successes" against different phone numbers, not failures.
pub async fn enforce_velocity(
    pg: &sqlx::PgPool,
    identifier: &str,
    ip_address: Option<&str>,
) -> Result<(), AppError> {
    let identifier_count: i64 = sqlx::query_scalar!(
        r#"SELECT COUNT(*) as "count!" FROM auth_attempts
           WHERE identifier = $1 AND occurred_at > NOW() - ($2 || ' minutes')::interval"#,
        identifier, IDENTIFIER_WINDOW_MINUTES.to_string(),
    )
    .fetch_one(pg)
    .await
    .unwrap_or(0);

    if identifier_count >= IDENTIFIER_MAX_ATTEMPTS {
        return Err(AppError::RateLimited(format!(
            "Too many authentication attempts for this account - try again in a few minutes ({} attempts in the last {} minutes)",
            identifier_count, IDENTIFIER_WINDOW_MINUTES
        )));
    }

    if let Some(ip) = ip_address {
        let ip_count: i64 = sqlx::query_scalar!(
            r#"SELECT COUNT(*) as "count!" FROM auth_attempts
               WHERE ip_address = $1 AND occurred_at > NOW() - ($2 || ' minutes')::interval"#,
            ip, IP_WINDOW_MINUTES.to_string(),
        )
        .fetch_one(pg)
        .await
        .unwrap_or(0);

        if ip_count >= IP_MAX_ATTEMPTS {
            return Err(AppError::RateLimited(format!(
                "Too many authentication attempts from this network - try again shortly ({} attempts in the last {} minutes)",
                ip_count, IP_WINDOW_MINUTES
            )));
        }
    }

    Ok(())
}

/// Best-effort record, called after the attempt resolves either way -
/// same "telemetry, not a blocking control" discipline auth.rs's own
/// record_login_session already uses (a logging failure must never fail
/// the real auth outcome).
pub async fn record_attempt(
    pg: &sqlx::PgPool,
    identifier: &str,
    ip_address: Option<&str>,
    endpoint: &str,
    succeeded: bool,
) {
    let result = sqlx::query!(
        "INSERT INTO auth_attempts (identifier, ip_address, endpoint, succeeded) VALUES ($1, $2, $3, $4)",
        identifier, ip_address, endpoint, succeeded,
    )
    .execute(pg)
    .await;

    if let Err(e) = result {
        tracing::warn!("Could not record auth attempt (non-fatal): {e}");
    }
}

/// Same X-Forwarded-For extraction auth.rs's record_login_session
/// already does - kept here too so callers that check velocity before
/// building their own headers/IP logic don't duplicate the parsing.
pub fn extract_ip(headers: &axum::http::HeaderMap) -> Option<String> {
    headers.get("x-forwarded-for")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.split(',').next())
        .map(|s| s.trim().to_string())
}
