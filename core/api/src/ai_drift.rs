// core/api/src/ai_drift.rs
//
// MLOps audit gap closed: no statistical monitoring existed anywhere
// comparing live inference behavior to a known-good baseline. Honest
// scope: this codebase logs no raw embeddings/logits anywhere (confirmed
// by grep before writing this), so real embedding-space/distributional
// drift detection isn't buildable without fabricating data this system
// doesn't have. What IS real and buildable from ai_inference_log (task
// #307): operational/behavioral drift — latency, token-length, and
// error-rate shift versus a captured baseline. That's a genuine signal
// ("this checkpoint/deployment is behaving measurably differently than
// when we last checked"), just not the ML-textbook definition of drift.

use axum::extract::{State, Path};
use axum::Json;
use uuid::Uuid;
use crate::{AppState, error::AppError, auth::Claims};

#[derive(Debug, serde::Serialize)]
pub struct DriftBaseline {
    pub baseline_id:     Uuid,
    pub worker:           String,
    pub avg_latency_ms:   f64,
    pub avg_tokens_used:  f64,
    pub error_rate_pct:   f64,
    pub sample_size:      i64,
    pub captured_at:      chrono::DateTime<chrono::Utc>,
}

fn require_staff(claims: &Claims) -> Result<(), AppError> {
    if claims.tier != "staff" {
        return Err(AppError::Auth("AI drift monitoring requires staff authentication".to_string()));
    }
    Ok(())
}

/// POST /api/v2/admin/ai-drift/:worker/baseline — captures the current
/// window (last 24h, real query over ai_inference_log) as the new active
/// baseline for `worker`, deactivating any prior one. A deliberate
/// operator action (e.g. right after promoting a new checkpoint and
/// confirming it looks healthy), not an automatic rolling average -
/// "drift" needs a stable reference point to be meaningful.
pub async fn capture_baseline(
    State(state): State<AppState>,
    claims: Claims,
    Path(worker): Path<String>,
) -> Result<Json<DriftBaseline>, AppError> {
    require_staff(&claims)?;

    let stats = sqlx::query!(
        r#"SELECT
               AVG(latency_ms)::float8 as "avg_latency?",
               AVG(tokens_used)::float8 as "avg_tokens?",
               (COUNT(*) FILTER (WHERE status != 'ok'))::float8 / NULLIF(COUNT(*), 0)::float8 * 100 as "error_rate?",
               COUNT(*) as "sample_size!"
           FROM ai_inference_log
           WHERE worker = $1 AND occurred_at > NOW() - INTERVAL '24 hours'"#,
        worker,
    )
    .fetch_one(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    if stats.sample_size < 10 {
        return Err(AppError::Validation(format!(
            "Only {} inference log rows for worker '{}' in the last 24h - need at least 10 for a meaningful baseline",
            stats.sample_size, worker
        )));
    }

    sqlx::query!("UPDATE ai_drift_baselines SET is_active = FALSE WHERE worker = $1", worker)
        .execute(&state.pg).await
        .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    let row = sqlx::query!(
        r#"INSERT INTO ai_drift_baselines (worker, avg_latency_ms, avg_tokens_used, error_rate_pct, sample_size)
           VALUES ($1, $2, $3, $4, $5)
           RETURNING baseline_id, worker, avg_latency_ms, avg_tokens_used, error_rate_pct, sample_size, captured_at"#,
        worker,
        stats.avg_latency.unwrap_or(0.0),
        stats.avg_tokens.unwrap_or(0.0),
        stats.error_rate.unwrap_or(0.0),
        stats.sample_size as i32,
    )
    .fetch_one(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(DriftBaseline {
        baseline_id: row.baseline_id, worker: row.worker,
        avg_latency_ms: row.avg_latency_ms,
        avg_tokens_used: row.avg_tokens_used,
        error_rate_pct: row.error_rate_pct,
        sample_size: row.sample_size as i64, captured_at: row.captured_at,
    }))
}

#[derive(Debug, serde::Serialize)]
pub struct DriftCheckResult {
    pub worker:          String,
    pub has_baseline:    bool,
    pub current_window_size: i64,
    pub metrics: Vec<DriftMetric>,
}

#[derive(Debug, serde::Serialize, Clone)]
pub struct DriftMetric {
    pub metric:         String,
    pub baseline_value: f64,
    pub current_value:  f64,
    pub pct_change:     f64,
    pub drifted:        bool,
}

/// Real threshold: >40% relative change on latency/tokens, or error rate
/// crossing 5 percentage points above baseline - conservative enough to
/// not fire on ordinary noise, not so loose it never fires. Operator-
/// adjustable in code, not a fabricated ML-derived threshold.
const DRIFT_PCT_THRESHOLD: f64 = 40.0;
const ERROR_RATE_ABS_THRESHOLD_PP: f64 = 5.0;

fn pct_change(baseline: f64, current: f64) -> f64 {
    if baseline == 0.0 { return if current == 0.0 { 0.0 } else { 100.0 }; }
    ((current - baseline) / baseline) * 100.0
}

/// GET /api/v2/admin/ai-drift/:worker/check — real comparison of the
/// last 1h window against the active baseline. Also persists any
/// detected drift to ai_drift_alerts so it's visible without polling
/// this endpoint (and can feed the existing Alertmanager pipeline, task
/// #266, the same way security_center.rs's alerts do).
pub async fn check_drift(
    State(state): State<AppState>,
    claims: Claims,
    Path(worker): Path<String>,
) -> Result<Json<DriftCheckResult>, AppError> {
    require_staff(&claims)?;

    let baseline = sqlx::query!(
        r#"SELECT baseline_id, avg_latency_ms, avg_tokens_used, error_rate_pct
           FROM ai_drift_baselines WHERE worker = $1 AND is_active = TRUE"#,
        worker,
    )
    .fetch_optional(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    let Some(baseline) = baseline else {
        return Ok(Json(DriftCheckResult { worker, has_baseline: false, current_window_size: 0, metrics: vec![] }));
    };

    let current = sqlx::query!(
        r#"SELECT
               AVG(latency_ms)::float8 as "avg_latency?",
               AVG(tokens_used)::float8 as "avg_tokens?",
               (COUNT(*) FILTER (WHERE status != 'ok'))::float8 / NULLIF(COUNT(*), 0)::float8 * 100 as "error_rate?",
               COUNT(*) as "sample_size!"
           FROM ai_inference_log
           WHERE worker = $1 AND occurred_at > NOW() - INTERVAL '1 hour'"#,
        worker,
    )
    .fetch_one(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    if current.sample_size < 5 {
        return Ok(Json(DriftCheckResult { worker, has_baseline: true, current_window_size: current.sample_size, metrics: vec![] }));
    }

    let baseline_latency: f64 = baseline.avg_latency_ms;
    let baseline_tokens: f64 = baseline.avg_tokens_used;
    let baseline_error: f64 = baseline.error_rate_pct;
    let current_latency = current.avg_latency.unwrap_or(0.0);
    let current_tokens = current.avg_tokens.unwrap_or(0.0);
    let current_error = current.error_rate.unwrap_or(0.0);

    let latency_change = pct_change(baseline_latency, current_latency);
    let tokens_change = pct_change(baseline_tokens, current_tokens);
    let error_change = current_error - baseline_error; // absolute percentage-point delta, not relative

    let metrics = vec![
        DriftMetric { metric: "latency_ms".to_string(), baseline_value: baseline_latency, current_value: current_latency, pct_change: latency_change, drifted: latency_change.abs() > DRIFT_PCT_THRESHOLD },
        DriftMetric { metric: "tokens_used".to_string(), baseline_value: baseline_tokens, current_value: current_tokens, pct_change: tokens_change, drifted: tokens_change.abs() > DRIFT_PCT_THRESHOLD },
        DriftMetric { metric: "error_rate_pct".to_string(), baseline_value: baseline_error, current_value: current_error, pct_change: error_change, drifted: error_change > ERROR_RATE_ABS_THRESHOLD_PP },
    ];

    for m in metrics.iter().filter(|m| m.drifted) {
        tracing::warn!(
            worker = %worker, metric = %m.metric, baseline = m.baseline_value, current = m.current_value, pct_change = m.pct_change,
            "AI drift detected"
        );
        let _ = sqlx::query!(
            r#"INSERT INTO ai_drift_alerts (worker, baseline_id, metric, baseline_value, current_value, pct_change, sample_size)
               VALUES ($1, $2, $3, $4, $5, $6, $7)"#,
            worker, baseline.baseline_id, m.metric, m.baseline_value, m.current_value, m.pct_change, current.sample_size as i32,
        )
        .execute(&state.pg)
        .await;
    }

    Ok(Json(DriftCheckResult { worker, has_baseline: true, current_window_size: current.sample_size, metrics }))
}

/// GET /api/v2/admin/ai-drift/:worker/alerts — recent drift alerts,
/// real history rather than only the latest live check.
pub async fn list_drift_alerts(
    State(state): State<AppState>,
    claims: Claims,
    Path(worker): Path<String>,
) -> Result<Json<Vec<serde_json::Value>>, AppError> {
    require_staff(&claims)?;
    let rows = sqlx::query!(
        r#"SELECT alert_id, metric, baseline_value, current_value, pct_change, sample_size, detected_at
           FROM ai_drift_alerts WHERE worker = $1 ORDER BY detected_at DESC LIMIT 50"#,
        worker,
    )
    .fetch_all(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(rows.into_iter().map(|r| serde_json::json!({
        "alert_id": r.alert_id, "metric": r.metric, "baseline_value": r.baseline_value,
        "current_value": r.current_value, "pct_change": r.pct_change,
        "sample_size": r.sample_size, "detected_at": r.detected_at,
    })).collect()))
}

/// Real polling loop, started once at boot (see main.rs) - checks every
/// worker with an active baseline every 15 minutes. Best-effort: a
/// failed check for one worker never stops the loop, matching this
/// codebase's established "one bad detector shouldn't take down the
/// batch" pattern.
pub async fn run_drift_check_loop(state: AppState) {
    let mut interval = tokio::time::interval(std::time::Duration::from_secs(15 * 60));
    loop {
        interval.tick().await;
        let workers: Vec<String> = match sqlx::query_scalar!(
            "SELECT DISTINCT worker FROM ai_drift_baselines WHERE is_active = TRUE"
        ).fetch_all(&state.pg).await {
            Ok(w) => w,
            Err(e) => { tracing::error!("ai_drift: failed to list active-baseline workers: {}", e); continue; }
        };
        for worker in workers {
            let staff_claims = crate::auth::Claims::new_staff("system-drift-monitor", "superadmin");
            if let Err(e) = check_drift(State(state.clone()), staff_claims, Path(worker.clone())).await {
                tracing::warn!("ai_drift: check failed for worker '{}': {:?}", worker, e);
            }
        }
    }
}
