// core/api/src/trust/mod.rs
//
// Phase 13: customer trust score and abuse prevention.
//
// Every account has a score from 0 to 100, starting at 50, made only of recorded signals (account_trust_events,
// migration 129). The thresholds and weights are in rules.rs. What a low score does:
//   sign-up     a human check (Cloudflare Turnstile) before the account is created
//   AI          a smaller daily request allowance
//   below 20    listed for staff to look at. Nothing here suspends an account by itself.
//
// Shadow by default: scores and signals are always recorded, and refusals are only logged until TRUST_ENFORCE=1.
//   TRUST_ENFORCE            1 to act on scores
//   TRUST_AI_DAILY_LIMIT     AI requests a day for a normal account (default 500)
//   TURNSTILE_SECRET_KEY     without it there is no human check to ask for, so low-trust sign-ups go through
//   TRUST_COUNTRY_HEADER     header in which our own CDN puts the caller's country (e.g. cf-ipcountry). Leave it
//                            unset unless a proxy we run sets it: a caller could otherwise send any country.
//
// Staff routes (tier gated by the /api/v2/admin/ prefix):
//   GET  /api/v2/admin/trust/accounts            lowest scores first
//   GET  /api/v2/admin/trust/accounts/:user      one account with the signals behind its score
//   POST /api/v2/admin/trust/accounts/:user/adjust   correct a score, with a reason

pub mod rules;

use axum::extract::{Path, Query, Request, State};
use axum::http::{HeaderMap, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::{PgPool, Row};

use crate::auth::{jwt, velocity, Claims};
use crate::error::AppError;
use crate::AppState;
use rules::Signal;

fn enforcing() -> bool {
    std::env::var("TRUST_ENFORCE").is_ok_and(|v| v == "1" || v == "true")
}

fn normal_ai_limit() -> i64 {
    std::env::var("TRUST_AI_DAILY_LIMIT").ok().and_then(|v| v.parse().ok()).filter(|n| *n > 0).unwrap_or(500)
}

fn db(e: sqlx::Error) -> AppError {
    AppError::Internal(e.to_string())
}

// ── recording ─────────────────────────────────────────────────

/// Record a signal and recompute the score from all of the account's signals. Returns the new score.
async fn record(
    pg: &PgPool,
    user_hash: &str,
    signal: &str,
    delta: i32,
    dedupe_key: &str,
    note: Option<&str>,
    by: &str,
) -> Result<i32, sqlx::Error> {
    let mut tx = pg.begin().await?;
    // Taking the score row first makes concurrent signals for one account wait for each other.
    sqlx::query("INSERT INTO account_trust_scores (user_hash) VALUES ($1) ON CONFLICT (user_hash) DO UPDATE SET updated_at = NOW()")
        .bind(user_hash)
        .execute(&mut *tx)
        .await?;
    sqlx::query(
        "INSERT INTO account_trust_events (user_hash, signal, delta, dedupe_key, note, recorded_by)
         VALUES ($1, $2, $3, $4, $5, $6) ON CONFLICT (user_hash, dedupe_key) DO NOTHING",
    )
    .bind(user_hash)
    .bind(signal)
    .bind(delta)
    .bind(dedupe_key)
    .bind(note)
    .bind(by)
    .execute(&mut *tx)
    .await?;
    let total: i64 = sqlx::query_scalar("SELECT COALESCE(SUM(delta), 0)::BIGINT FROM account_trust_events WHERE user_hash = $1")
        .bind(user_hash)
        .fetch_one(&mut *tx)
        .await?;
    let score = rules::score(total);
    sqlx::query("UPDATE account_trust_scores SET score = $2, updated_at = NOW() WHERE user_hash = $1")
        .bind(user_hash)
        .bind(score)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(score)
}

async fn record_signal(pg: &PgPool, user_hash: &str, signal: Signal, dedupe_key: &str) {
    if let Err(e) = record(pg, user_hash, signal.name(), signal.delta(), dedupe_key, None, "system").await {
        tracing::warn!(error = %e, signal = signal.name(), "trust: could not record a signal");
    }
}

async fn score_of(pg: &PgPool, user_hash: &str) -> Result<i32, sqlx::Error> {
    let s: Option<i32> = sqlx::query_scalar("SELECT score FROM account_trust_scores WHERE user_hash = $1")
        .bind(user_hash)
        .fetch_optional(pg)
        .await?;
    Ok(s.unwrap_or(rules::START_SCORE))
}

// ── sign-up ───────────────────────────────────────────────────

/// Extra fields a sign-up form may send. All optional, so existing clients keep working.
#[derive(Debug, Default, Deserialize)]
pub struct SignupProof {
    /// Honeypot: the form hides this field, so only a script fills it in.
    #[serde(default)]
    pub website: Option<String>,
    #[serde(default)]
    pub turnstile_token: Option<String>,
}

/// What the screen saw, recorded against the account once it exists.
pub struct SignupScreen {
    signals: Vec<Signal>,
    fingerprint: Option<String>,
}

/// Look at a sign-up before anything is created. Errs only for a filled honeypot, or when enforcing and a low-trust
/// sign-up has not passed the human check.
pub async fn screen_signup(
    pg: &PgPool,
    headers: &HeaderMap,
    email: Option<&str>,
    proof: &SignupProof,
) -> Result<SignupScreen, AppError> {
    if proof.website.as_deref().is_some_and(|w| !w.trim().is_empty()) {
        tracing::info!("trust: sign-up refused, honeypot field filled");
        return Err(AppError::Validation("Registration could not be completed.".into()));
    }

    let ip = velocity::extract_ip(headers);
    let user_agent = headers.get("user-agent").and_then(|v| v.to_str().ok());
    // Without an address every sign-up would share one "unknown" device, so there is nothing to compare.
    let fingerprint = ip.as_deref().map(|ip| crate::auth::staff::compute_device_fingerprint(user_agent, Some(ip)));

    let mut signals = email.map(rules::email_signals).unwrap_or_default();
    if let Some(fp) = &fingerprint {
        let recent: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM signup_devices WHERE fingerprint = $1 AND created_at > NOW() - INTERVAL '24 hours'",
        )
        .bind(fp)
        .fetch_one(pg)
        .await
        .unwrap_or_else(|e| {
            tracing::warn!(error = %e, "trust: device lookup failed");
            0
        });
        if recent >= rules::SHARED_DEVICE_ACCOUNTS {
            signals.push(Signal::SharedDevice);
        }
    }

    let score = rules::score(signals.iter().map(|s| i64::from(s.delta())).sum());
    if rules::needs_challenge(rules::band(score)) {
        match std::env::var("TURNSTILE_SECRET_KEY").ok().filter(|s| !s.is_empty()) {
            None => tracing::warn!(score, "trust: low-trust sign-up, but no human check is configured"),
            Some(secret) => {
                let passed = match proof.turnstile_token.as_deref() {
                    Some(token) => turnstile_ok(&secret, token, ip.as_deref()).await,
                    None => false,
                };
                if !passed && enforcing() {
                    return Err(AppError::Forbidden("Please complete the human check to finish signing up.".into()));
                }
                if !passed {
                    tracing::info!(score, "trust (shadow): this sign-up would need a human check");
                }
            }
        }
    }
    Ok(SignupScreen { signals, fingerprint })
}

async fn turnstile_ok(secret: &str, token: &str, ip: Option<&str>) -> bool {
    let client = match reqwest::Client::builder().timeout(std::time::Duration::from_secs(5)).build() {
        Ok(c) => c,
        Err(_) => return false,
    };
    let reply = client
        .post("https://challenges.cloudflare.com/turnstile/v0/siteverify")
        .json(&json!({ "secret": secret, "response": token, "remoteip": ip }))
        .send()
        .await;
    match reply {
        Ok(r) => r.json::<Value>().await.ok().and_then(|v| v["success"].as_bool()).unwrap_or(false),
        Err(e) => {
            tracing::warn!("trust: Turnstile unreachable: {}", e.without_url());
            false
        }
    }
}

/// Store what the screen saw. Best effort: an account that was created stays created.
pub async fn record_signup(pg: &PgPool, user_hash: &str, screen: SignupScreen) {
    for s in screen.signals {
        record_signal(pg, user_hash, s, s.name()).await;
    }
    if let Some(fp) = screen.fingerprint {
        if let Err(e) = sqlx::query("INSERT INTO signup_devices (fingerprint, user_hash) VALUES ($1, $2) ON CONFLICT DO NOTHING")
            .bind(fp)
            .bind(user_hash)
            .execute(pg)
            .await
        {
            tracing::warn!(error = %e, "trust: could not record the sign-up device");
        }
    }
}

// ── sign-in location ──────────────────────────────────────────

/// Compare the caller's country with the last one seen for this account. Best effort.
pub async fn observe_login(pg: &PgPool, user_hash: &str, headers: &HeaderMap) {
    let Some(header) = std::env::var("TRUST_COUNTRY_HEADER").ok().filter(|h| !h.is_empty()) else { return };
    let Some(now) = headers.get(header.as_str()).and_then(|v| v.to_str().ok()).and_then(rules::country) else { return };

    let previous = sqlx::query(
        "SELECT last_country, (EXTRACT(EPOCH FROM NOW() - last_country_at) / 60)::BIGINT AS minutes
           FROM account_trust_scores WHERE user_hash = $1 AND last_country IS NOT NULL",
    )
    .bind(user_hash)
    .fetch_optional(pg)
    .await
    .ok()
    .flatten();
    if let Some(row) = previous {
        let last: Option<String> = row.try_get("last_country").ok();
        let minutes: i64 = row.try_get("minutes").unwrap_or(i64::MAX);
        if rules::impossible_travel(last.as_deref(), minutes, &now) {
            // At most one a day: someone switching a VPN on and off is one fact, not twenty.
            let key = format!("impossible_travel:{}", chrono::Utc::now().date_naive());
            record_signal(pg, user_hash, Signal::ImpossibleTravel, &key).await;
        }
    }
    let _ = sqlx::query(
        "INSERT INTO account_trust_scores (user_hash, last_country, last_country_at) VALUES ($1, $2, NOW())
         ON CONFLICT (user_hash) DO UPDATE SET last_country = EXCLUDED.last_country, last_country_at = NOW()",
    )
    .bind(user_hash)
    .bind(&now)
    .execute(pg)
    .await;
}

// ── AI allowance ──────────────────────────────────────────────

fn is_ai_request(method: &str, path: &str) -> bool {
    method == "POST"
        && (matches!(
            path,
            "/api/v2/personal/process" | "/api/v2/business/process" | "/api/v2/institutional/process" | "/api/v2/chat/message"
        ) || (path.starts_with("/api/v2/chat/thread/") && path.ends_with("/regenerate")))
}

/// Counts AI requests per account per day and, when enforcing, refuses those over the account's allowance. A
/// database error lets the request through: this protects cost, it is not an authorization check.
pub async fn ai_allowance_middleware(State(state): State<AppState>, req: Request, next: Next) -> Response {
    if !is_ai_request(req.method().as_str(), req.uri().path()) {
        return next.run(req).await;
    }
    let claims = req
        .headers()
        .get("Authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(jwt::extract_from_header)
        .and_then(|t| jwt::verify(t, &state.config.jwt_secret).ok());
    let Some(claims) = claims.filter(|c| c.tier != "staff") else { return next.run(req).await };

    match over_allowance(&state.pg_owner, &claims.sub).await {
        Ok(Some((used, limit))) if enforcing() => {
            tracing::info!(used, limit, "trust: daily AI allowance reached");
            (
                StatusCode::TOO_MANY_REQUESTS,
                Json(json!({
                    "error": "ai_daily_limit",
                    "message": format!("You have used today's {limit} AI requests. The allowance resets at midnight UTC."),
                    "limit": limit,
                })),
            )
                .into_response()
        }
        Ok(over) => {
            if let Some((used, limit)) = over {
                tracing::info!(used, limit, "trust (shadow): over the daily AI allowance");
            }
            next.run(req).await
        }
        Err(e) => {
            tracing::warn!(error = %e, "trust: could not count AI use");
            next.run(req).await
        }
    }
}

async fn over_allowance(pg: &PgPool, user_hash: &str) -> Result<Option<(i64, i64)>, sqlx::Error> {
    let used: i32 = sqlx::query_scalar(
        "INSERT INTO ai_usage_daily (user_hash, day, requests) VALUES ($1, (NOW() AT TIME ZONE 'UTC')::DATE, 1)
         ON CONFLICT (user_hash, day) DO UPDATE SET requests = ai_usage_daily.requests + 1
         RETURNING requests",
    )
    .bind(user_hash)
    .fetch_one(pg)
    .await?;
    let limit = rules::daily_ai_limit(rules::band(score_of(pg, user_hash).await?), normal_ai_limit());
    Ok((i64::from(used) > limit).then_some((i64::from(used), limit)))
}

// ── slow signals ──────────────────────────────────────────────

/// Daily: credit completed KYC, and each month of use without a negative signal. Also trims old usage counters.
pub async fn run_trust_loop(pg: PgPool) {
    let mut interval = tokio::time::interval(std::time::Duration::from_secs(24 * 60 * 60));
    loop {
        interval.tick().await;
        if let Err(e) = daily(&pg).await {
            tracing::error!("trust: daily pass failed: {e}");
        }
    }
}

async fn daily(pg: &PgPool) -> Result<(), sqlx::Error> {
    let verified: Vec<String> = sqlx::query_scalar(
        "SELECT DISTINCT u.user_hash FROM customer_onboarding o JOIN users u ON u.user_hash = o.customer_ref
          WHERE o.status = 'approved'
            AND NOT EXISTS (SELECT 1 FROM account_trust_events e WHERE e.user_hash = u.user_hash AND e.dedupe_key = 'kyc_completed')",
    )
    .fetch_all(pg)
    .await?;
    for user in &verified {
        record_signal(pg, user, Signal::KycCompleted, "kyc_completed").await;
    }

    let month = chrono::Utc::now().format("%Y-%m").to_string();
    let key = format!("good_month:{month}");
    let steady: Vec<String> = sqlx::query_scalar(
        "SELECT u.user_hash FROM users u
          WHERE u.is_active AND u.created_at < NOW() - INTERVAL '30 days'
            AND EXISTS (SELECT 1 FROM ai_usage_daily a WHERE a.user_hash = u.user_hash AND a.day > CURRENT_DATE - 30)
            AND NOT EXISTS (SELECT 1 FROM account_trust_events e WHERE e.user_hash = u.user_hash
                              AND (e.dedupe_key = $1 OR (e.delta < 0 AND e.occurred_at > NOW() - INTERVAL '30 days')))
          LIMIT 10000",
    )
    .bind(&key)
    .fetch_all(pg)
    .await?;
    for user in &steady {
        record_signal(pg, user, Signal::GoodMonth, &key).await;
    }

    sqlx::query("DELETE FROM ai_usage_daily WHERE day < CURRENT_DATE - 90").execute(pg).await?;
    sqlx::query("DELETE FROM signup_devices WHERE created_at < NOW() - INTERVAL '90 days'").execute(pg).await?;
    tracing::info!("trust: {} KYC credit(s), {} good month(s)", verified.len(), steady.len());
    Ok(())
}

// ── staff ─────────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct ListQuery {
    pub max_score: Option<i32>,
    pub limit: Option<i64>,
}

pub async fn list_accounts(State(state): State<AppState>, _claims: Claims, Query(q): Query<ListQuery>) -> Result<Json<Value>, AppError> {
    let rows = sqlx::query(
        "SELECT s.user_hash, s.score, s.updated_at::TEXT AS updated_at,
                (SELECT COUNT(*) FROM account_trust_events e WHERE e.user_hash = s.user_hash) AS signals
           FROM account_trust_scores s WHERE s.score <= $1 ORDER BY s.score, s.updated_at DESC LIMIT $2",
    )
    .bind(q.max_score.unwrap_or(39))
    .bind(q.limit.unwrap_or(100).clamp(1, 500))
    .fetch_all(&state.pg_owner)
    .await
    .map_err(db)?;
    let accounts = rows
        .iter()
        .map(|r| {
            let score: i32 = r.try_get("score")?;
            Ok(json!({ "user_hash": r.try_get::<String, _>("user_hash")?, "score": score, "band": rules::band(score),
                       "signals": r.try_get::<i64, _>("signals")?, "updated_at": r.try_get::<String, _>("updated_at")? }))
        })
        .collect::<Result<Vec<_>, sqlx::Error>>()
        .map_err(db)?;
    Ok(Json(json!({ "accounts": accounts, "enforcing": enforcing() })))
}

pub async fn get_account(State(state): State<AppState>, _claims: Claims, Path(user): Path<String>) -> Result<Json<Value>, AppError> {
    let exists: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM users WHERE user_hash = $1)")
        .bind(&user)
        .fetch_one(&state.pg_owner)
        .await
        .map_err(db)?;
    if !exists {
        return Err(AppError::NotFound("Account not found".into()));
    }
    let score = score_of(&state.pg_owner, &user).await.map_err(db)?;
    let rows = sqlx::query(
        "SELECT signal, delta, note, recorded_by, occurred_at::TEXT AS occurred_at FROM account_trust_events
          WHERE user_hash = $1 ORDER BY account_trust_events.occurred_at DESC LIMIT 200",
    )
    .bind(&user)
    .fetch_all(&state.pg_owner)
    .await
    .map_err(db)?;
    let events = rows
        .iter()
        .map(|r| {
            Ok(json!({ "signal": r.try_get::<String, _>("signal")?, "delta": r.try_get::<i32, _>("delta")?,
                       "note": r.try_get::<Option<String>, _>("note")?, "recorded_by": r.try_get::<String, _>("recorded_by")?,
                       "occurred_at": r.try_get::<String, _>("occurred_at")? }))
        })
        .collect::<Result<Vec<_>, sqlx::Error>>()
        .map_err(db)?;
    Ok(Json(json!({ "user_hash": user, "score": score, "band": rules::band(score), "events": events })))
}

#[derive(Debug, Deserialize)]
pub struct Adjust {
    pub delta: i32,
    pub reason: String,
}

pub async fn adjust_account(
    State(state): State<AppState>,
    claims: Claims,
    Path(user): Path<String>,
    Json(body): Json<Adjust>,
) -> Result<Json<Value>, AppError> {
    let reason = body.reason.trim();
    if reason.is_empty() || body.delta == 0 || !(-100..=100).contains(&body.delta) {
        return Err(AppError::Validation("Give a reason and a change between -100 and 100.".into()));
    }
    let exists: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM users WHERE user_hash = $1)")
        .bind(&user)
        .fetch_one(&state.pg_owner)
        .await
        .map_err(db)?;
    if !exists {
        return Err(AppError::NotFound("Account not found".into()));
    }
    let key = format!("adjust:{}", uuid::Uuid::new_v4());
    let score = record(&state.pg_owner, &user, "staff_adjustment", body.delta, &key, Some(reason), &claims.sub).await.map_err(db)?;
    Ok(Json(json!({ "user_hash": user, "score": score, "band": rules::band(score) })))
}

#[cfg(test)]
mod tests {
    use super::is_ai_request;

    #[test]
    fn only_ai_posts_are_counted() {
        assert!(is_ai_request("POST", "/api/v2/chat/message"));
        assert!(is_ai_request("POST", "/api/v2/chat/thread/abc/regenerate"));
        assert!(!is_ai_request("GET", "/api/v2/chat/message"));
        assert!(!is_ai_request("POST", "/api/v2/chat/thread"));
        assert!(!is_ai_request("POST", "/api/v2/business/invoices"));
    }
}
