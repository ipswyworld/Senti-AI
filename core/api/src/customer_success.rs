// core/api/src/customer_success.rs
// Track 2 Wave 6: Customer Success Platform — Senti monitoring its own
// tenants' adoption/churn-risk, built on Activity Timeline (exists) +
// Company Memory (Wave 3.22). First slice: one real signal
// (login_frequency_drop, computed from activity_timeline) plus manual
// signal recording for the others (feature_unused/support_escalation/
// training_gap need data sources — usage analytics, support ticketing —
// that don't exist yet in this codebase).
use axum::extract::{State, Path};
use axum::Json;
use serde::Deserialize;
use crate::{AppState, error::AppError, auth::Claims};

/// Real signal: tenants with login events (session_audit_trail,
/// event_type='login' — Track 1) in the prior 30-day window but none in
/// the last 7 days — an actual per-tenant adoption-risk computation.
/// (Not `activity_timeline`, which is staff/internal Control Centre
/// activity with no tenant scoping at all — the wrong data source for
/// "is this customer tenant still logging in.")
pub async fn detect_login_frequency_drops(
    State(state): State<AppState>,
    _claims: Claims,
) -> Result<Json<Vec<serde_json::Value>>, AppError> {
    let rows = sqlx::query!(
        r#"SELECT t.tenant_id,
                  COUNT(*) FILTER (WHERE sat.created_at > NOW() - INTERVAL '30 days') as prior_month_activity,
                  COUNT(*) FILTER (WHERE sat.created_at > NOW() - INTERVAL '7 days') as last_week_activity
           FROM tenants t
           LEFT JOIN session_audit_trail sat ON sat.tenant_id = t.tenant_id AND sat.event_type = 'login'
           WHERE t.is_active = TRUE
           GROUP BY t.tenant_id"#,
    )
    .fetch_all(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    let mut signals = Vec::new();
    for row in rows {
        let prior = row.prior_month_activity.unwrap_or(0);
        let recent = row.last_week_activity.unwrap_or(0);
        if prior > 0 && recent == 0 {
            let signal_id = uuid::Uuid::new_v4();
            let details = serde_json::json!({ "prior_month_activity": prior, "last_week_activity": recent });
            sqlx::query!(
                r#"INSERT INTO customer_success_signals (signal_id, tenant_id, signal_type, severity, details)
                   VALUES ($1, $2, 'login_frequency_drop', 'high', $3)"#,
                signal_id, row.tenant_id, details,
            ).execute(&state.pg).await.map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;
            signals.push(serde_json::json!({ "signal_id": signal_id, "tenant_id": row.tenant_id, "signal_type": "login_frequency_drop" }));
        }
    }
    Ok(Json(signals))
}

#[derive(Debug, Deserialize)]
pub struct RecordSignalPayload {
    pub signal_type: String,
    pub severity:    Option<String>,
    pub details:     Option<serde_json::Value>,
}

pub async fn record_signal(
    State(state): State<AppState>,
    claims: Claims,
    Json(payload): Json<RecordSignalPayload>,
) -> Result<Json<serde_json::Value>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());
    let signal_id = uuid::Uuid::new_v4();
    let severity = payload.severity.unwrap_or_else(|| "medium".to_string());
    let details = payload.details.unwrap_or_else(|| serde_json::json!({}));

    sqlx::query!(
        r#"INSERT INTO customer_success_signals (signal_id, tenant_id, signal_type, severity, details)
           VALUES ($1, $2, $3, $4, $5)"#,
        signal_id, tenant_id, payload.signal_type, severity, details,
    )
    .execute(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(serde_json::json!({ "signal_id": signal_id, "status": "recorded" })))
}

pub async fn list_signals(
    State(state): State<AppState>,
    claims: Claims,
) -> Result<Json<Vec<serde_json::Value>>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());
    let rows = sqlx::query!(
        r#"SELECT signal_id, signal_type, severity, detected_at, resolved_at
           FROM customer_success_signals WHERE tenant_id = $1 ORDER BY detected_at DESC LIMIT 50"#,
        tenant_id,
    )
    .fetch_all(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(rows.into_iter().map(|r| serde_json::json!({
        "signal_id": r.signal_id, "signal_type": r.signal_type, "severity": r.severity,
        "detected_at": r.detected_at, "resolved_at": r.resolved_at,
    })).collect()))
}

pub async fn resolve_signal(
    State(state): State<AppState>,
    _claims: Claims,
    Path(signal_id): Path<uuid::Uuid>,
) -> Result<Json<serde_json::Value>, AppError> {
    sqlx::query!("UPDATE customer_success_signals SET resolved_at = NOW() WHERE signal_id = $1", signal_id)
        .execute(&state.pg).await.map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;
    Ok(Json(serde_json::json!({ "signal_id": signal_id, "status": "resolved" })))
}
