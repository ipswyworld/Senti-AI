// core/api/src/api/handlers/settlement.rs
//
// Real Settlement Engine (audit gap: "Settlement Engine MISSING - no
// netting/batch settlement"). Real batch netting over real
// canonical_payments rows - groups unbatched payments by (tenant,
// method, date) into one settlement_batches row per group, the actual
// figure an operator reconciles against the real M-Pesa/bank settlement
// report for that business day.

use axum::{extract::{State, Query}, Json};
use serde::Deserialize;
use crate::{AppState, error::AppError, auth::Claims};

#[derive(Debug, Deserialize)]
pub struct RunSettlementQuery {
    pub batch_date: chrono::NaiveDate,
}

/// Real batch netting: finds every real canonical_payments row for this
/// tenant on `batch_date` with status='settled' and no
/// settlement_batch_id yet, groups by method, creates one
/// settlement_batches row per group (idempotent via the table's own
/// UNIQUE(tenant_id, method, batch_date, currency) - a re-run just skips
/// groups already batched), and links each payment to its batch.
pub async fn run_settlement_batch(
    State(state): State<AppState>,
    claims: Claims,
    Query(q): Query<RunSettlementQuery>,
) -> Result<Json<serde_json::Value>, AppError> {
    let tenant_id = claims.tenant_id.clone()
        .ok_or_else(|| AppError::Validation("Settlement requires a business or institutional workspace".to_string()))?;

    let groups = sqlx::query!(
        r#"SELECT method, currency, COUNT(*) as "count!", SUM(amount) as "gross!"
           FROM canonical_payments
           WHERE tenant_id = $1 AND date = $2 AND status = 'settled' AND settlement_batch_id IS NULL
           GROUP BY method, currency"#,
        tenant_id, q.batch_date,
    )
    .fetch_all(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    let mut batches = Vec::new();
    for g in &groups {
        let batch_id: uuid::Uuid = sqlx::query_scalar(
            r#"INSERT INTO settlement_batches (tenant_id, method, batch_date, transaction_count, gross_amount, currency)
               VALUES ($1, $2, $3, $4, $5, $6)
               ON CONFLICT (tenant_id, method, batch_date, currency) DO UPDATE SET tenant_id = EXCLUDED.tenant_id
               RETURNING batch_id"#,
        )
        .bind(&tenant_id)
        .bind(&g.method)
        .bind(q.batch_date)
        .bind(g.count as i32)
        .bind(g.gross)
        .bind(&g.currency)
        .fetch_one(&state.pg)
        .await
        .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

        sqlx::query(
            "UPDATE canonical_payments SET settlement_batch_id = $1
             WHERE tenant_id = $2 AND date = $3 AND method = $4 AND currency = $5
               AND status = 'settled' AND settlement_batch_id IS NULL",
        )
        .bind(batch_id)
        .bind(&tenant_id)
        .bind(q.batch_date)
        .bind(&g.method)
        .bind(&g.currency)
        .execute(&state.pg)
        .await
        .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

        batches.push(serde_json::json!({
            "batch_id": batch_id, "method": g.method, "currency": g.currency,
            "transaction_count": g.count, "gross_amount": g.gross,
        }));
    }

    Ok(Json(serde_json::json!({ "batch_date": q.batch_date, "batches_created_or_updated": batches })))
}

pub async fn list_settlement_batches(
    State(state): State<AppState>,
    claims: Claims,
) -> Result<Json<Vec<serde_json::Value>>, AppError> {
    let tenant_id = claims.tenant_id.clone()
        .ok_or_else(|| AppError::Validation("Settlement requires a business or institutional workspace".to_string()))?;

    let rows = sqlx::query!(
        r#"SELECT batch_id, method, batch_date, transaction_count, gross_amount, currency, status, created_at, reconciled_at
           FROM settlement_batches WHERE tenant_id = $1 ORDER BY batch_date DESC LIMIT 100"#,
        tenant_id,
    )
    .fetch_all(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(rows.into_iter().map(|r| serde_json::json!({
        "batch_id": r.batch_id, "method": r.method, "batch_date": r.batch_date,
        "transaction_count": r.transaction_count, "gross_amount": r.gross_amount, "currency": r.currency,
        "status": r.status, "created_at": r.created_at, "reconciled_at": r.reconciled_at,
    })).collect()))
}

/// SECURITY FIX (real IDOR, found by audit): no tenant_id filter, and
/// `reconciled_by` was a client-supplied string, not real identity - any
/// authenticated user of any tenant could mark another tenant's
/// settlement batch reconciled with a forged name.
pub async fn reconcile_settlement_batch(
    State(state): State<AppState>,
    claims: Claims,
    axum::extract::Path(batch_id): axum::extract::Path<uuid::Uuid>,
) -> Result<Json<serde_json::Value>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());
    let result = sqlx::query!(
        "UPDATE settlement_batches SET status = 'reconciled', reconciled_at = NOW(), reconciled_by = $1 \
         WHERE batch_id = $2 AND tenant_id = $3 AND status <> 'reconciled'",
        claims.sub, batch_id, tenant_id,
    )
    .execute(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    if result.rows_affected() == 0 {
        // Either it is not in this workspace, or it was already reconciled: re-reconciling would overwrite who
        // reconciled it and when, so that is refused rather than silently repeated.
        let exists = sqlx::query!(
            "SELECT 1 AS one FROM settlement_batches WHERE batch_id = $1 AND tenant_id = $2",
            batch_id, tenant_id,
        )
        .fetch_optional(&state.pg)
        .await
        .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;
        return Err(if exists.is_some() {
            AppError::Conflict("Settlement batch is already reconciled".to_string())
        } else {
            AppError::NotFound("Settlement batch not found in this workspace".to_string())
        });
    }
    Ok(Json(serde_json::json!({ "batch_id": batch_id, "status": "reconciled" })))
}
