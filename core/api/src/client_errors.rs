// core/api/src/client_errors.rs
//
// A-20: errors and crashes reported by the mobile apps (apps/mobile/*/src/lib/reportError.ts).
//
//   POST /api/v2/client-errors          any signed-in customer
//   GET  /api/v2/admin/client-errors    staff (by prefix), grouped, last 30 days
//
// Each distinct problem is one counted row per app and release. New rows stop at MAX_NEW_PER_DAY, so a client that
// invents messages cannot fill the table; repeats of known problems are still counted.

use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;
use serde::Deserialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::sync::OnceLock;
use std::time::Duration;

use crate::api::middleware::rate_limit::RateLimiter;
use crate::auth::{extractor::AuthUser, Claims};
use crate::error::AppError;
use crate::AppState;

const APPS: &[&str] = &["senti-mobile-personal", "senti-mobile-business"];
const MAX_NEW_PER_DAY: i64 = 2000;

fn limiter() -> &'static RateLimiter {
    static LIMITER: OnceLock<RateLimiter> = OnceLock::new();
    LIMITER.get_or_init(RateLimiter::new)
}

#[derive(Debug, Deserialize)]
pub struct ClientError {
    pub app: String,
    pub release: Option<String>,
    pub level: Option<String>,
    pub name: Option<String>,
    pub message: Option<String>,
    pub stack: Option<String>,
}

/// Removes what a client may have missed: runs of 9 or more digits (phones, accounts, cards) and token-like words.
fn scrub(text: &str, max_chars: usize) -> String {
    let mut out = String::new();
    let mut digits = String::new();
    let flush = |digits: &mut String, out: &mut String| {
        if digits.len() >= 9 {
            out.push_str("[number]");
        } else {
            out.push_str(digits);
        }
        digits.clear();
    };
    for piece in text.split_inclusive(char::is_whitespace) {
        let word = piece.trim_end();
        // A JWT: "eyJ" followed by dot-separated base64url parts.
        if word.contains("eyJ") && word.matches('.').count() >= 2 && word.len() > 40 {
            out.push_str("[token]");
            out.push_str(&piece[word.len()..]);
            continue;
        }
        for c in piece.chars() {
            if c.is_ascii_digit() {
                digits.push(c);
            } else {
                flush(&mut digits, &mut out);
                out.push(c);
            }
        }
        flush(&mut digits, &mut out);
    }
    out.chars().filter(|c| *c != '\0').take(max_chars).collect()
}

fn fingerprint(app: &str, name: &str, message: &str, stack: Option<&str>) -> String {
    let frame = stack
        .and_then(|s| s.lines().map(str::trim).find(|l| l.starts_with("at ")))
        .unwrap_or_default();
    let mut h = Sha256::new();
    for part in [app, name, message, frame] {
        h.update(part.as_bytes());
        h.update([0u8]);
    }
    hex::encode(h.finalize())
}

pub async fn report(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(e): Json<ClientError>,
) -> Result<StatusCode, AppError> {
    if !limiter().check(&auth.user_hash, 30, Duration::from_secs(60)).await {
        return Err(AppError::RateLimited("Too many error reports.".into()));
    }
    if !APPS.contains(&e.app.as_str()) {
        return Err(AppError::Validation("Unknown app.".into()));
    }
    let level = match e.level.as_deref() {
        Some("fatal") => "fatal",
        Some("warning") => "warning",
        _ => "error",
    };
    let release = scrub(e.release.as_deref().unwrap_or_default().trim(), 40);
    let name = scrub(e.name.as_deref().unwrap_or("Error"), 100);
    let message = scrub(e.message.as_deref().unwrap_or_default(), 500);
    let stack = e.stack.as_deref().map(|s| scrub(s, 6000));
    let fp = fingerprint(&e.app, &name, &message, stack.as_deref());

    // pg_owner: a staff-only table that a customer's own connection cannot see.
    sqlx::query(
        "WITH seen AS (
             UPDATE client_errors
                SET seen_count = seen_count + 1, last_seen_at = NOW(),
                    level = CASE WHEN $4 = 'fatal' THEN 'fatal' ELSE level END
              WHERE app = $1 AND release = $2 AND fingerprint = $3
              RETURNING 1)
         INSERT INTO client_errors (app, release, fingerprint, level, name, message, stack)
         SELECT $1, $2, $3, $4, $5, $6, $7
          WHERE NOT EXISTS (SELECT 1 FROM seen)
            AND (SELECT COUNT(*) FROM client_errors WHERE first_seen_at > NOW() - INTERVAL '1 day') < $8
         ON CONFLICT (app, release, fingerprint)
         DO UPDATE SET seen_count = client_errors.seen_count + 1, last_seen_at = NOW()",
    )
    .bind(&e.app)
    .bind(&release)
    .bind(&fp)
    .bind(level)
    .bind(&name)
    .bind(&message)
    .bind(stack.as_deref())
    .bind(MAX_NEW_PER_DAY)
    .execute(&state.pg_owner)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(StatusCode::ACCEPTED)
}

pub async fn list(State(state): State<AppState>, _claims: Claims) -> Result<Json<Value>, AppError> {
    let errors: Value = sqlx::query_scalar(
        "SELECT COALESCE(jsonb_agg(to_jsonb(t)), '[]'::jsonb) FROM (
             SELECT app, release, fingerprint, level, name, message, stack, seen_count, first_seen_at, last_seen_at
               FROM client_errors WHERE last_seen_at > NOW() - INTERVAL '30 days'
              ORDER BY (level = 'fatal') DESC, seen_count DESC, last_seen_at DESC LIMIT 200) t",
    )
    .fetch_one(&state.pg_owner)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(Json(json!({ "errors": errors })))
}

#[cfg(test)]
mod tests {
    use super::{fingerprint, scrub};

    #[test]
    fn numbers_and_tokens_are_removed() {
        assert_eq!(scrub("call 254712345678 now", 100), "call [number] now");
        assert_eq!(scrub("line 1234:56 of 12", 100), "line 1234:56 of 12");
        // A made-up token, joined here so the secret scan does not take this line for a real one.
        let jwt = ["eyJhbGciOiJIUzI1NiJ9", "eyJzdWIiOiJhYmMifQ", "c2lnbmF0dXJlLWhlcmU"].join(".");
        assert_eq!(scrub(&format!("Bearer {jwt} done"), 100), "Bearer [token] done");
        assert_eq!(scrub("a\0b", 10), "ab");
        assert_eq!(scrub("abcdef", 3), "abc");
    }

    #[test]
    fn same_problem_same_fingerprint() {
        let stack = Some("TypeError: x\n    at load (App.tsx:10)\n    at run (index.js:1)");
        let a = fingerprint("app", "TypeError", "x", stack);
        assert_eq!(a, fingerprint("app", "TypeError", "x", Some("at load (App.tsx:10)\nat other (y.js:2)")));
        assert_ne!(a, fingerprint("app", "TypeError", "y", stack));
        assert_ne!(a, fingerprint("other", "TypeError", "x", stack));
    }
}
