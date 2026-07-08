// core/api/src/chronos_policy.rs
//
// Track 2 Wave 0.4: OrganizationTimePolicy + UserTimeProfile.
//
// `platform/chronos` is a deliberately pure, DB-free crate (see its own
// Cargo.toml: "no dependency on tokio, sqlx, or any network stack") —
// `senti_chronos::OrganizationClock` already has the real business-hours/
// cutoff-time/timezone logic, it just has nowhere to persist a *specific*
// organization's configuration or look one up by tenant. That's what this
// module adds: DB-backed storage for one `OrganizationClock` config per
// tenant, and a lighter per-user time-preference record, both living in
// core/api (which already owns the DB pool) rather than in the pure
// chronos crate itself.

use axum::extract::State;
use axum::Json;
use chrono::NaiveTime;
use serde::{Deserialize, Serialize};
use senti_chronos::OrganizationClock;
use crate::{AppState, error::AppError, auth::Claims};

#[derive(Debug, Serialize)]
pub struct OrganizationTimePolicyRow {
    pub tenant_id:            String,
    pub timezone:             String,
    pub business_hours_start: NaiveTime,
    pub business_hours_end:   NaiveTime,
    pub cutoff_time:          NaiveTime,
    pub calendar_code:        String,
}

impl OrganizationTimePolicyRow {
    /// Build the live `senti_chronos::OrganizationClock` this row describes.
    /// Used by any handler that needs to know "is it business hours right
    /// now for this tenant" or "what's the processing date for a
    /// transaction submitted at this instant" (e.g. M-Pesa reconciliation,
    /// SACCO loan disbursement cutoffs).
    pub fn to_clock(&self) -> Result<OrganizationClock, senti_chronos::ChronosError> {
        OrganizationClock::new(
            &self.timezone,
            self.business_hours_start,
            self.business_hours_end,
            self.cutoff_time,
        )
    }
}

/// Load a tenant's time policy, falling back to the table's own defaults
/// (Africa/Nairobi, 08:00-17:00, 15:30 cutoff, KE calendar — the same
/// defaults `organization_time_policies` itself declares) if the tenant
/// has never configured one explicitly.
pub async fn load_org_time_policy(
    tenant_id: &str,
    pg: &sqlx::PgPool,
) -> Result<OrganizationTimePolicyRow, AppError> {
    let row = sqlx::query_as!(OrganizationTimePolicyRow,
        r#"SELECT tenant_id, timezone, business_hours_start, business_hours_end, cutoff_time, calendar_code
           FROM organization_time_policies WHERE tenant_id = $1"#,
        tenant_id,
    )
    .fetch_optional(pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    match row {
        Some(r) => Ok(r),
        None => Ok(OrganizationTimePolicyRow {
            tenant_id:            tenant_id.to_string(),
            timezone:             "Africa/Nairobi".to_string(),
            business_hours_start: NaiveTime::from_hms_opt(8, 0, 0).unwrap_or_default(),
            business_hours_end:   NaiveTime::from_hms_opt(17, 0, 0).unwrap_or_default(),
            cutoff_time:          NaiveTime::from_hms_opt(15, 30, 0).unwrap_or_default(),
            calendar_code:        "KE".to_string(),
        }),
    }
}

pub async fn get_org_time_policy(
    State(state): State<AppState>,
    claims: Claims,
) -> Result<Json<OrganizationTimePolicyRow>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());
    let policy = load_org_time_policy(&tenant_id, &state.pg).await?;
    Ok(Json(policy))
}

#[derive(Debug, Deserialize)]
pub struct SetOrgTimePolicyPayload {
    pub timezone:             String,
    pub business_hours_start: NaiveTime,
    pub business_hours_end:   NaiveTime,
    pub cutoff_time:          NaiveTime,
    pub calendar_code:        String,
}

pub async fn set_org_time_policy(
    State(state): State<AppState>,
    claims: Claims,
    Json(payload): Json<SetOrgTimePolicyPayload>,
) -> Result<Json<serde_json::Value>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());
    let updated_by = claims.sub.clone();

    // Validate the config actually builds into a real OrganizationClock
    // (invalid timezone strings, etc.) before persisting it.
    OrganizationClock::new(&payload.timezone, payload.business_hours_start, payload.business_hours_end, payload.cutoff_time)
        .map_err(|e| AppError::Validation(format!("Invalid time policy: {}", e)))?;

    sqlx::query!(
        r#"INSERT INTO organization_time_policies
               (tenant_id, timezone, business_hours_start, business_hours_end, cutoff_time, calendar_code, updated_by)
           VALUES ($1, $2, $3, $4, $5, $6, $7)
           ON CONFLICT (tenant_id) DO UPDATE SET
               timezone = EXCLUDED.timezone,
               business_hours_start = EXCLUDED.business_hours_start,
               business_hours_end = EXCLUDED.business_hours_end,
               cutoff_time = EXCLUDED.cutoff_time,
               calendar_code = EXCLUDED.calendar_code,
               updated_by = EXCLUDED.updated_by,
               updated_at = NOW()"#,
        tenant_id, payload.timezone, payload.business_hours_start, payload.business_hours_end,
        payload.cutoff_time, payload.calendar_code, updated_by,
    )
    .execute(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(serde_json::json!({ "tenant_id": tenant_id, "status": "saved" })))
}

#[derive(Debug, Serialize)]
pub struct UserTimeProfileRow {
    pub user_hash:        String,
    pub tenant_id:         String,
    pub timezone:          String,
    pub locale:            String,
    pub quiet_hours_start: Option<NaiveTime>,
    pub quiet_hours_end:   Option<NaiveTime>,
}

/// Whether `utc_now` falls inside this user's configured quiet hours, in
/// their own local timezone. Returns `false` (never quiet) if the user
/// hasn't set quiet hours — matches the sensible default of "notify
/// normally until the user opts into quiet hours."  Handles the
/// overnight-wrap case (e.g. 22:00-06:00) the same way
/// `OrganizationClock` doesn't need to (it only deals with same-day
/// business hours), so this is genuinely new logic, not a copy of
/// `is_business_hours`.
pub fn is_within_quiet_hours(
    profile: &UserTimeProfileRow,
    utc_now: chrono::DateTime<chrono::Utc>,
) -> bool {
    let (Some(start), Some(end)) = (profile.quiet_hours_start, profile.quiet_hours_end) else {
        return false;
    };

    let local = match senti_chronos::Chronos.convert_timezone(utc_now, &profile.timezone) {
        Ok(l) => l,
        Err(_) => return false, // unknown timezone — fail open, don't block notifications
    };
    let local_time = local.time();

    if start <= end {
        local_time >= start && local_time < end
    } else {
        // Wraps past midnight, e.g. 22:00-06:00
        local_time >= start || local_time < end
    }
}

pub async fn get_user_time_profile(
    State(state): State<AppState>,
    claims: Claims,
) -> Result<Json<UserTimeProfileRow>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());
    let user_hash = claims.sub.clone();

    let row = sqlx::query_as!(UserTimeProfileRow,
        r#"SELECT user_hash, tenant_id, timezone, locale, quiet_hours_start, quiet_hours_end
           FROM user_time_profiles WHERE user_hash = $1"#,
        user_hash,
    )
    .fetch_optional(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(row.unwrap_or(UserTimeProfileRow {
        user_hash, tenant_id,
        timezone: "Africa/Nairobi".to_string(),
        locale: "en-KE".to_string(),
        quiet_hours_start: None,
        quiet_hours_end: None,
    })))
}

#[derive(Debug, Deserialize)]
pub struct SetUserTimeProfilePayload {
    pub timezone:          String,
    pub locale:            String,
    pub quiet_hours_start: Option<NaiveTime>,
    pub quiet_hours_end:   Option<NaiveTime>,
}

pub async fn set_user_time_profile(
    State(state): State<AppState>,
    claims: Claims,
    Json(payload): Json<SetUserTimeProfilePayload>,
) -> Result<Json<serde_json::Value>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());
    let user_hash = claims.sub.clone();

    // Validate the timezone is real before persisting.
    senti_chronos::Chronos.convert_timezone(senti_chronos::Chronos.utc_now(), &payload.timezone)
        .map_err(|e| AppError::Validation(format!("Invalid timezone: {}", e)))?;

    sqlx::query!(
        r#"INSERT INTO user_time_profiles (user_hash, tenant_id, timezone, locale, quiet_hours_start, quiet_hours_end)
           VALUES ($1, $2, $3, $4, $5, $6)
           ON CONFLICT (user_hash) DO UPDATE SET
               timezone = EXCLUDED.timezone,
               locale = EXCLUDED.locale,
               quiet_hours_start = EXCLUDED.quiet_hours_start,
               quiet_hours_end = EXCLUDED.quiet_hours_end,
               updated_at = NOW()"#,
        user_hash, tenant_id, payload.timezone, payload.locale,
        payload.quiet_hours_start, payload.quiet_hours_end,
    )
    .execute(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(serde_json::json!({ "user_hash": user_hash, "status": "saved" })))
}
