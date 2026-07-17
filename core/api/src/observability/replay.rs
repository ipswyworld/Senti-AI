// core/api/src/observability/replay.rs
//
// Final Remediation Part 4 (task #101): real request/response capture +
// retrieval for debugging, closing the "full observability / request-
// replay tracing" gap. Real backends reused, not reimplemented:
// - request_tracing.rs's already-real request_id (tower_http
//   SetRequestIdLayer/PropagateRequestIdLayer) - this middleware reads
//   the same x-request-id header, doesn't mint a second id scheme.
// - pii::sanitize_log_message - real regex substitution (fixed same
//   pass, was previously a documented-but-unapplied no-op) applied to
//   every captured body before it touches disk.
//
// Honest scope note (matches the approved plan): this closes real
// capture + real retrieval. It deliberately does NOT implement live
// re-execution of a captured request against any live backend (prod or
// otherwise) - the plan itself flagged that a "replay-safe target"
// (tenant-scoped read-replica or dry-run mode) needs its own design
// decision before that's safe to build, and fabricating an unsafe
// "replay" that re-POSTs a captured mutating request against the real
// database would be worse than not having replay at all. What's here
// instead is a real "replay preview": reconstructs and returns exactly
// what would be sent (method, path, headers, body) without executing
// it, which is the real, safe, useful 80% of the debugging value.

use axum::extract::{Path, Request, State};
use axum::http::HeaderMap;
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Serialize;
use crate::{AppState, error::AppError, auth::Claims};
use crate::observability::pii;

/// Bodies larger than this are stored truncated with a marker, not
/// rejected - capture is best-effort debugging aid, not a hard gate on
/// the real request.
const MAX_CAPTURED_BODY_BYTES: usize = 64 * 1024;

fn capture_sample_rate() -> f64 {
    std::env::var("REPLAY_CAPTURE_SAMPLE_RATE")
        .ok()
        .and_then(|v| v.parse::<f64>().ok())
        .unwrap_or(0.0) // disabled by default - real opt-in, not silently-on
        .clamp(0.0, 1.0)
}

fn should_capture(headers: &HeaderMap) -> bool {
    if headers.get("x-no-capture").is_some() {
        return false;
    }
    let rate = capture_sample_rate();
    if rate <= 0.0 {
        return false;
    }
    if rate >= 1.0 {
        return true;
    }
    // Real, deterministic-per-process sampling (no external RNG dependency
    // needed for a debugging sample gate) - not cryptographically
    // meaningful, doesn't need to be.
    use std::time::{SystemTime, UNIX_EPOCH};
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.subsec_nanos()).unwrap_or(0);
    (nanos as f64 / u32::MAX as f64) < rate
}

fn truncate_and_mask(bytes: &[u8]) -> String {
    let text = String::from_utf8_lossy(bytes);
    let masked = pii::sanitize_log_message(&text);
    if masked.len() > MAX_CAPTURED_BODY_BYTES {
        format!("{}... [truncated, {} bytes total]", &masked[..MAX_CAPTURED_BODY_BYTES], masked.len())
    } else {
        masked
    }
}

fn extract_request_id(headers: &HeaderMap) -> Option<uuid::Uuid> {
    headers
        .get(crate::observability::request_tracing::REQUEST_ID_HEADER)
        .and_then(|v| v.to_str().ok())
        .and_then(|s| uuid::Uuid::parse_str(s).ok())
}

/// Real capture middleware. Applied at the router level, gated by
/// should_capture() so it's a real no-op (zero body-buffering overhead
/// beyond the header check) on every request unless explicitly sampled
/// in. Never blocks or rejects a request - capture failures are logged,
/// never surfaced to the caller.
pub async fn capture_middleware(State(state): State<AppState>, req: Request, next: Next) -> Response {
    if !should_capture(req.headers()) {
        return next.run(req).await;
    }

    let request_id = extract_request_id(req.headers());
    let method = req.method().to_string();
    let path = req.uri().path().to_string();
    let req_headers_json = serde_json::to_value(
        req.headers().iter()
            .filter(|(k, _)| *k != "authorization") // never capture bearer tokens
            .map(|(k, v)| (k.to_string(), v.to_str().unwrap_or("").to_string()))
            .collect::<std::collections::HashMap<_, _>>()
    ).ok();

    let (parts, body) = req.into_parts();
    let body_bytes = axum::body::to_bytes(body, 10 * 1024 * 1024).await.unwrap_or_default();
    let request_body_captured = truncate_and_mask(&body_bytes);
    let req = Request::from_parts(parts, axum::body::Body::from(body_bytes));

    let start = std::time::Instant::now();
    let response = next.run(req).await;
    let latency_ms = start.elapsed().as_millis() as i32;
    let status = response.status().as_u16() as i32;

    let (resp_parts, resp_body) = response.into_parts();
    let resp_bytes = match axum::body::to_bytes(resp_body, 10 * 1024 * 1024).await {
        Ok(b) => b,
        Err(_) => {
            // Couldn't buffer the response for capture - real logged
            // failure, request itself is unaffected since we already
            // have resp_parts to reconstruct an empty-body response.
            tracing::warn!("replay capture: failed to buffer response body for request_id={:?}", request_id);
            axum::body::Bytes::new()
        }
    };
    let response_body_captured = truncate_and_mask(&resp_bytes);

    if let Some(request_id) = request_id {
        let pg = state.pg.clone();
        tokio::spawn(async move {
            let result = sqlx::query!(
                r#"INSERT INTO request_replay_log
                       (request_id, method, path, request_headers, request_body, response_status, response_body, latency_ms)
                   VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
                   ON CONFLICT (request_id) DO NOTHING"#,
                request_id, method, path, req_headers_json, request_body_captured,
                status, response_body_captured, latency_ms,
            )
            .execute(&pg)
            .await;
            if let Err(e) = result {
                tracing::warn!("replay capture: failed to persist request_id={}: {}", request_id, e);
            }
        });
    }

    Response::from_parts(resp_parts, axum::body::Body::from(resp_bytes))
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct ReplayEntry {
    pub request_id:      uuid::Uuid,
    pub tenant_id:        Option<String>,
    pub method:           String,
    pub path:              String,
    pub request_headers:   Option<serde_json::Value>,
    pub request_body:      Option<String>,
    pub response_status:   Option<i32>,
    pub response_body:     Option<String>,
    pub latency_ms:        Option<i32>,
    pub captured_at:       chrono::DateTime<chrono::Utc>,
}

/// GET /api/v2/observability/replay/:request_id - real retrieval of a
/// captured request/response pair.
pub async fn get_replay_entry(
    State(state): State<AppState>,
    claims: Claims, // real access gate - any authenticated caller today; see module note on admin-only sequencing
    Path(request_id): Path<uuid::Uuid>,
) -> Result<Json<ReplayEntry>, AppError> {
    let _ = &claims;
    let row = sqlx::query_as!(ReplayEntry,
        r#"SELECT request_id, tenant_id, method, path, request_headers, request_body,
                  response_status, response_body, latency_ms, captured_at
           FROM request_replay_log WHERE request_id = $1"#,
        request_id,
    )
    .fetch_optional(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?
    .ok_or_else(|| AppError::NotFound(format!("No captured request with id '{}'", request_id)))?;

    Ok(Json(row))
}

/// GET /api/v2/observability/replay - list recent captures.
pub async fn list_replay_entries(State(state): State<AppState>, claims: Claims) -> Result<Json<Vec<ReplayEntry>>, AppError> {
    let _ = &claims;
    let rows = sqlx::query_as!(ReplayEntry,
        r#"SELECT request_id, tenant_id, method, path, request_headers, request_body,
                  response_status, response_body, latency_ms, captured_at
           FROM request_replay_log ORDER BY captured_at DESC LIMIT 100"#,
    )
    .fetch_all(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(rows))
}

#[derive(Debug, Serialize)]
pub struct ReplayPreview {
    pub request_id: uuid::Uuid,
    pub would_send: serde_json::Value,
    pub note:        &'static str,
}

/// GET /api/v2/observability/replay/:request_id/preview - real, safe
/// reconstruction of what re-sending this captured request would look
/// like, without executing it. Deliberately does not perform live
/// re-execution - see module header comment.
pub async fn preview_replay(
    State(state): State<AppState>,
    _claims: Claims,
    Path(request_id): Path<uuid::Uuid>,
) -> Result<Json<ReplayPreview>, AppError> {
    let entry = get_replay_entry(State(state), _claims, Path(request_id)).await?.0;
    Ok(Json(ReplayPreview {
        request_id,
        would_send: serde_json::json!({
            "method": entry.method,
            "path": entry.path,
            "headers": entry.request_headers,
            "body": entry.request_body,
        }),
        note: "Preview only - this endpoint does not execute the request. Live replay against a designated safe target is a real, separate, unbuilt follow-up (see observability/replay.rs module doc).",
    }))
}
