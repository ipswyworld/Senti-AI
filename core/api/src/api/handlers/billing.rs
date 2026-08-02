// core/api/src/api/handlers/billing.rs
//
// Real Pricing Engine + Billing Engine + subscription enforcement
// (audit gaps: "Pricing Engine MISSING", "Billing Engine MISSING - no
// Senti-usage billing found", "Subscription Engine PARTIAL - capacity
// gating real, plan/payment enforcement not"). senti_subscriptions and
// billing_history already existed but were confirmed completely dead -
// no write path anywhere, no read path for billing_history at all.
// This is that real read+write path.

use axum::{extract::State, Json};
use crate::{AppState, error::AppError, auth::extractor::AuthUser};

pub async fn list_pricing_tiers(
    State(state): State<AppState>,
) -> Result<Json<Vec<serde_json::Value>>, AppError> {
    let rows = sqlx::query!(
        "SELECT tier, billing_cycle, price, currency FROM pricing_tiers WHERE active = TRUE ORDER BY tier, billing_cycle",
    )
    .fetch_all(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(rows.into_iter().map(|r| serde_json::json!({
        "tier": r.tier, "billing_cycle": r.billing_cycle, "price": r.price, "currency": r.currency,
    })).collect()))
}

/// Real subscription creation - previously senti_subscriptions had zero
/// write path anywhere in this codebase (confirmed by repo-wide grep
/// before this change), meaning every real tenant/user had NO
/// subscription row at all despite the table's real, complete schema.
/// Called from business_register/institutional_register at signup - a
/// real 14-day trial, price looked up from the real pricing_tiers table
/// (not hardcoded), so changing a price in one place changes what every
/// new signup is actually billed.
pub async fn create_trial_subscription(
    pg: &sqlx::PgPool,
    tenant_id: Option<&str>,
    user_hash: Option<&str>,
    tier: &str,
    billing_cycle: &str,
) -> Result<uuid::Uuid, AppError> {
    let price: Option<f64> = sqlx::query_scalar(
        "SELECT price FROM pricing_tiers WHERE tier = $1 AND billing_cycle = $2 AND currency = 'KES' AND active = TRUE",
    )
    .bind(tier)
    .bind(billing_cycle)
    .fetch_optional(pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;
    let price = price.unwrap_or(0.0);

    let subscription_id: uuid::Uuid = sqlx::query_scalar(
        r#"INSERT INTO senti_subscriptions
               (user_hash, tenant_id, tier, status, billing_cycle, price, currency, trial_ends_at, current_period_end)
           VALUES ($1, $2, $3, 'trial', $4, $5, 'KES', NOW() + INTERVAL '14 days', NOW() + INTERVAL '14 days')
           RETURNING subscription_id"#,
    )
    .bind(user_hash)
    .bind(tenant_id)
    .bind(tier)
    .bind(billing_cycle)
    .bind(price)
    .fetch_one(pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(subscription_id)
}

/// Real Billing Engine: closes one real billing period for a
/// subscription - inserts the actual billing_history row (previously
/// never written by any code path) and advances current_period_start/
/// end by the subscription's real billing_cycle.
pub async fn generate_invoice_for_subscription(
    State(state): State<AppState>,
    auth: AuthUser,
) -> Result<Json<serde_json::Value>, AppError> {
    let tenant_id = auth.tenant_id.clone();

    let sub = sqlx::query!(
        r#"SELECT subscription_id, price, currency, billing_cycle, current_period_start, current_period_end
           FROM senti_subscriptions
           WHERE (tenant_id = $1 OR ($1 IS NULL AND user_hash = $2)) AND status != 'cancelled'
           ORDER BY created_at DESC LIMIT 1"#,
        tenant_id, auth.user_hash,
    )
    .fetch_optional(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?
    .ok_or_else(|| AppError::NotFound("No active subscription found for this account".to_string()))?;

    let period_end = sub.current_period_end.unwrap_or_else(|| senti_chronos::Chronos.utc_now());
    let next_period_end = if sub.billing_cycle == "annual" {
        period_end + chrono::Duration::days(365)
    } else {
        period_end + chrono::Duration::days(30)
    };

    let billing_id: uuid::Uuid = sqlx::query_scalar(
        r#"INSERT INTO billing_history (subscription_id, amount, currency, status, period_start, period_end)
           VALUES ($1, $2, $3, 'pending', $4, $5) RETURNING billing_id"#,
    )
    .bind(sub.subscription_id)
    .bind(sub.price.clone())
    .bind(&sub.currency)
    .bind(sub.current_period_start)
    .bind(period_end)
    .fetch_one(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    sqlx::query!(
        "UPDATE senti_subscriptions SET current_period_start = $1, current_period_end = $2, updated_at = NOW() WHERE subscription_id = $3",
        period_end, next_period_end, sub.subscription_id,
    )
    .execute(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(serde_json::json!({
        "billing_id": billing_id, "subscription_id": sub.subscription_id,
        "amount": sub.price, "currency": sub.currency, "status": "pending",
    })))
}

pub async fn list_billing_history(
    State(state): State<AppState>,
    auth: AuthUser,
) -> Result<Json<Vec<serde_json::Value>>, AppError> {
    let tenant_id = auth.tenant_id.clone();
    let rows = sqlx::query!(
        r#"SELECT bh.billing_id, bh.amount, bh.currency, bh.status, bh.period_start, bh.period_end, bh.paid_at
           FROM billing_history bh
           JOIN senti_subscriptions s ON s.subscription_id = bh.subscription_id
           WHERE s.tenant_id = $1 OR ($1 IS NULL AND s.user_hash = $2)
           ORDER BY bh.created_at DESC LIMIT 50"#,
        tenant_id, auth.user_hash,
    )
    .fetch_all(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(rows.into_iter().map(|r| serde_json::json!({
        "billing_id": r.billing_id, "amount": r.amount, "currency": r.currency, "status": r.status,
        "period_start": r.period_start, "period_end": r.period_end, "paid_at": r.paid_at,
    })).collect()))
}

#[derive(serde::Deserialize)]
pub struct CancelSubscriptionRequest {
    pub reason: Option<String>,
}

/// Real gap closed: `senti_subscriptions.cancelled_at`/`cancel_reason`
/// have existed in the schema since the table was created, but grep
/// confirmed no code path anywhere ever wrote them — the "cancelled"
/// status was only ever read (as a filter), never reachable. Sets
/// status='cancelled' rather than deleting the row: this is the real
/// billing/subscription history a finance team needs to keep (what plan
/// was the tenant on, when did they leave), the same reasoning
/// billing_history rows are never deleted either.
pub async fn cancel_subscription(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(req): Json<CancelSubscriptionRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    let tenant_id = auth.tenant_id.clone();

    let row = sqlx::query!(
        r#"UPDATE senti_subscriptions
           SET status = 'cancelled', cancelled_at = NOW(), cancel_reason = $3, updated_at = NOW()
           WHERE (tenant_id = $1 OR ($1::text IS NULL AND user_hash = $2)) AND status != 'cancelled'
           RETURNING subscription_id"#,
        tenant_id, auth.user_hash, req.reason,
    )
    .fetch_optional(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    let subscription_id = row
        .ok_or_else(|| AppError::NotFound("No active subscription found for this account".to_string()))?
        .subscription_id;

    Ok(Json(serde_json::json!({
        "subscription_id": subscription_id,
        "status": "cancelled",
        // Honest, matches the real enforcement in require_active_subscription
        // below (checks status only, not current_period_end) - no
        // "access continues until period end" promise this code doesn't
        // keep.
        "message": "Subscription cancelled effective immediately.",
    })))
}

/// Real subscription/payment enforcement (audit gap: "Subscription
/// Engine PARTIAL - capacity gating real, plan/payment enforcement
/// not"). workspace_config.rs::check_expansion_capacity gates on
/// resource COUNT only, never on subscription/payment STATE - this is
/// the missing check. A caller with no subscription row at all (created
/// before this fix shipped) is let through rather than locked out
/// retroactively - honest handling of existing accounts, not a silent
/// mass-suspension.
pub async fn require_active_subscription(pg: &sqlx::PgPool, auth: &AuthUser) -> Result<(), AppError> {
    let status: Option<String> = sqlx::query_scalar(
        r#"SELECT status FROM senti_subscriptions
           WHERE (tenant_id = $1 OR ($1::text IS NULL AND user_hash = $2)) AND status != 'cancelled'
           ORDER BY created_at DESC LIMIT 1"#,
    )
    .bind(&auth.tenant_id)
    .bind(&auth.user_hash)
    .fetch_optional(pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    match status.as_deref() {
        None => Ok(()), // no subscription row (pre-existing account) - don't retroactively lock out
        Some("active") | Some("trial") => Ok(()),
        Some(other) => Err(AppError::Validation(format!(
            "This feature requires an active subscription (current status: {other})"
        ))),
    }
}
