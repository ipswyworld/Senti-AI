// core/api/src/idempotency.rs
//
// Generic idempotency-key protection for HTTP-triggered actions with real external side
// effects (payment-gateway calls, loan submissions) where a client retry (timeout, dropped
// connection, double-tap) must not repeat the action.
//
// Real gap this closes: an audit of every mutating endpoint in core/api/src/api/handlers/
// found `ledger_widgets.rs`'s `post_journal` already had a per-tenant, single-purpose version
// of this (checking gl_journal_entries.reference), but no generic, reusable mechanism existed,
// and the outbound payment-initiation endpoints (M-Pesa STK push/B2C, MTN MoMo
// request-to-pay/transfer) and loan application submission had none at all - a retried STK push
// could double-charge a customer, a retried B2C/transfer could double-pay a recipient.
//
// Pattern (same shape as Stripe's Idempotency-Key header): caller supplies an
// `Idempotency-Key` header. The first request for a given (endpoint, key) reserves a row in
// `idempotency_keys` (migrations/20250101000071_idempotency_keys.sql) and proceeds. A
// concurrent second request for the same key while the first is still running is rejected
// with 409 rather than racing a second external call. Once the first request finishes, its
// response is stored and status becomes 'completed'; a later retry with the same key replays
// that stored response without re-executing anything. If the handler fails, it should call
// `abandon()` so a legitimate retry isn't blocked forever by a dead reservation.

use axum::http::{HeaderMap, StatusCode};
use serde::Serialize;
use sqlx::{PgPool, Row};

pub const HEADER_NAME: &str = "idempotency-key";

pub enum Outcome {
    /// No prior attempt for this (endpoint, key) - proceed, then call `complete()` on success
    /// or `abandon()` on failure so a legitimate retry isn't permanently blocked.
    Proceed,
    /// A prior attempt already completed - replay its stored response instead of re-executing.
    Replay(StatusCode, serde_json::Value),
    /// A prior attempt is still in flight (or this request lost a race to insert the
    /// reservation) - reject rather than fire a second external call concurrently.
    Conflict,
}

/// Reads the `Idempotency-Key` header. Returns an error message (not an `AppError` directly -
/// this module deliberately stays independent of the crate's error type so it's easy to reuse)
/// when the header is missing or blank, since every call site here has a real external side
/// effect where an anonymous/unkeyed request can't be safely deduplicated.
pub fn extract_key(headers: &HeaderMap) -> Result<String, String> {
    headers
        .get(HEADER_NAME)
        .and_then(|v| v.to_str().ok())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .ok_or_else(|| format!(
            "Missing required '{}' header - this action has a real external side effect \
             (money movement or an irreversible submission); a client retry without an \
             idempotency key could repeat it.",
            HEADER_NAME
        ))
}

/// The key as stored: a caller's key belongs to its workspace (or user), so another workspace that sends the same one
/// neither collides with it nor gets its stored response (A-71). The separator cannot occur in a header value.
pub fn scoped(owner: &str, key: &str) -> String {
    format!("{owner}\u{1f}{key}")
}

pub async fn begin(pool: &PgPool, endpoint: &str, key: &str) -> Result<Outcome, String> {
    let existing = sqlx::query(
        "SELECT status, response_status, response_body FROM idempotency_keys WHERE endpoint = $1 AND key = $2"
    )
    .bind(endpoint)
    .bind(key)
    .fetch_optional(pool)
    .await
    .map_err(|e| e.to_string())?;

    if let Some(row) = existing {
        let status: String = row.try_get("status").map_err(|e| e.to_string())?;
        if status == "completed" {
            let response_status: Option<i32> = row.try_get("response_status").map_err(|e| e.to_string())?;
            let response_body: Option<serde_json::Value> = row.try_get("response_body").map_err(|e| e.to_string())?;
            let code = response_status
                .and_then(|s| StatusCode::from_u16(s as u16).ok())
                .unwrap_or(StatusCode::OK);
            return Ok(Outcome::Replay(code, response_body.unwrap_or(serde_json::Value::Null)));
        }
        // status == 'in_progress': another request (or a crashed prior attempt still holding
        // the reservation) - either way, don't fire a second external call concurrently.
        return Ok(Outcome::Conflict);
    }

    let inserted = sqlx::query(
        "INSERT INTO idempotency_keys (endpoint, key, status) VALUES ($1, $2, 'in_progress') \
         ON CONFLICT (endpoint, key) DO NOTHING"
    )
    .bind(endpoint)
    .bind(key)
    .execute(pool)
    .await
    .map_err(|e| e.to_string())?;

    if inserted.rows_affected() == 0 {
        // Lost a race against a concurrent request that inserted between our SELECT and INSERT.
        return Ok(Outcome::Conflict);
    }

    Ok(Outcome::Proceed)
}

/// Persist the successful response so a later retry with the same key replays it. Logs rather
/// than fails the request if the write itself fails - the handler's real work already
/// succeeded, and losing the replay-cache entry only means a *future* retry might double-fire,
/// not that this request's own effect is wrong.
pub async fn complete(pool: &PgPool, endpoint: &str, key: &str, status: StatusCode, body: &impl Serialize) {
    let body_json = serde_json::to_value(body).unwrap_or(serde_json::Value::Null);
    if let Err(e) = sqlx::query(
        "UPDATE idempotency_keys SET status = 'completed', response_status = $3, response_body = $4, completed_at = NOW() \
         WHERE endpoint = $1 AND key = $2"
    )
    .bind(endpoint)
    .bind(key)
    .bind(status.as_u16() as i32)
    .bind(&body_json)
    .execute(pool)
    .await
    {
        tracing::error!(error = %e, endpoint = %endpoint, key = %key, "Failed to persist idempotency-key completion");
    }
}

/// Clears a reservation after the guarded action itself failed (e.g. the upstream payment
/// gateway rejected the request), so a legitimate client retry with the same key can proceed
/// instead of being stuck behind a dead 'in_progress' row.
pub async fn abandon(pool: &PgPool, endpoint: &str, key: &str) {
    if let Err(e) = sqlx::query(
        "DELETE FROM idempotency_keys WHERE endpoint = $1 AND key = $2 AND status = 'in_progress'"
    )
    .bind(endpoint)
    .bind(key)
    .execute(pool)
    .await
    {
        tracing::error!(error = %e, endpoint = %endpoint, key = %key, "Failed to clean up abandoned idempotency-key reservation");
    }
}

#[cfg(test)]
mod tests {
    use super::scoped;

    #[test]
    fn the_same_key_from_two_workspaces_is_two_keys() {
        assert_ne!(scoped("shop-a", "k1"), scoped("shop-b", "k1"));
        assert_ne!(scoped("shop", "a:k1"), scoped("shop:a", "k1"));
    }
}
