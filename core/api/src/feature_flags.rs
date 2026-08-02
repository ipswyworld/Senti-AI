// core/api/src/feature_flags.rs
//
// Track 2 Wave 2.14: Feature Flags system — the evaluation half.
// `global_feature_flags` (rollout_percent/tenant_overrides/tier_overrides)
// and its admin CRUD (`api::admin::list_flags`/`update_flag`) already
// existed — confirmed nothing anywhere actually *evaluated* a flag for a
// specific request. An admin could toggle `rollout_percent` to 50 in the
// Control Centre and nothing in the live path would ever act on it. This
// adds the resolution function plus a small helper for the live request
// path to call.

use axum::extract::{State, Path, Query};
use axum::Json;
use serde::Deserialize;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use crate::{AppState, error::AppError, auth::Claims};

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct GlobalFeatureFlag {
    pub key:              String,
    pub enabled_global:   bool,
    pub rollout_percent:  i32,
    pub tenant_overrides: serde_json::Value,
    pub tier_overrides:   serde_json::Value,
}

/// Deterministic 0-99 bucket for (flag_key, subject) — the same subject
/// always lands in the same bucket for a given flag, so a rollout
/// percentage change doesn't randomly flip already-enrolled
/// tenants/users in and out on every evaluation (that's what makes a
/// percentage rollout usable at all — otherwise "50% rollout" would mean
/// a different random half every single request).
fn deterministic_bucket(flag_key: &str, subject: &str) -> u32 {
    let mut hasher = DefaultHasher::new();
    flag_key.hash(&mut hasher);
    subject.hash(&mut hasher);
    (hasher.finish() % 100) as u32
}

/// Resolution order: tenant override > tier override > global kill switch
/// > percentage rollout. An explicit `false` tenant override can turn a
/// flag off even for a tenant inside the rollout percentage, and an
/// explicit `true` tenant override can turn it on even for a tenant
/// outside it — overrides are meant to be absolute, not just another vote.
pub fn resolve_flag(flag: &GlobalFeatureFlag, tenant_id: Option<&str>, tier: Option<&str>) -> bool {
    if let Some(tid) = tenant_id {
        if let Some(v) = flag.tenant_overrides.get(tid).and_then(|v| v.as_bool()) {
            return v;
        }
    }
    if let Some(t) = tier {
        if let Some(v) = flag.tier_overrides.get(t).and_then(|v| v.as_bool()) {
            return v;
        }
    }
    if !flag.enabled_global {
        return false;
    }
    if flag.rollout_percent >= 100 {
        return true;
    }
    if flag.rollout_percent <= 0 {
        return false;
    }
    let subject = tenant_id.unwrap_or("anonymous");
    deterministic_bucket(&flag.key, subject) < flag.rollout_percent as u32
}

/// Load a flag by key and resolve it for a specific tenant/tier. Returns
/// `false` (fail-closed) if the flag doesn't exist at all — an
/// unrecognized flag key should never silently enable something.
pub async fn is_enabled(
    key: &str,
    tenant_id: Option<&str>,
    tier: Option<&str>,
    pg: &sqlx::PgPool,
) -> bool {
    let flag = sqlx::query_as!(GlobalFeatureFlag,
        r#"SELECT key, enabled_global, rollout_percent, tenant_overrides, tier_overrides
           FROM global_feature_flags WHERE key = $1"#,
        key,
    )
    .fetch_optional(pg)
    .await
    .unwrap_or(None);

    let enabled = match &flag {
        Some(f) => resolve_flag(f, tenant_id, tier),
        None => false,
    };

    // Real gap closed (task #331): logged after resolution so `enabled`
    // reflects the real outcome, not a guess. Fire-and-forget — an
    // evaluation must never block or fail the caller's real request over
    // a logging write. Logs even for an unrecognized flag key (enabled =
    // false) — that's itself a real signal (someone checking a flag that
    // doesn't exist, e.g. after a typo or a flag that was deleted).
    let (fk, tid, t) = (key.to_string(), tenant_id.map(String::from), tier.map(String::from));
    let pg2 = pg.clone();
    tokio::spawn(async move {
        let _ = sqlx::query!(
            r#"INSERT INTO flag_evaluations (flag_key, tenant_id, tier, enabled) VALUES ($1, $2, $3, $4)"#,
            fk, tid, t, enabled,
        )
        .execute(&pg2)
        .await;
    });

    enabled
}

#[derive(Debug, serde::Serialize)]
pub struct FlagUsageStat {
    pub flag_key:        String,
    pub total_evaluations: i64,
    pub enabled_count:     i64,
    pub distinct_tenants:  i64,
    pub last_evaluated_at: chrono::DateTime<chrono::Utc>,
}

/// GET /api/v2/admin/feature-flags/usage — real per-flag evaluation
/// rollup over the last 30 days, closing the "which flags are actually
/// being checked, by whom, how often" gap. Staff-only (this spans every
/// tenant, not just the caller's own).
pub async fn flag_usage_stats(
    State(state): State<AppState>,
    claims: Claims,
) -> Result<Json<Vec<FlagUsageStat>>, AppError> {
    if claims.tier != "staff" {
        return Err(AppError::Auth("Feature-flag usage stats require staff authentication".to_string()));
    }

    let rows = sqlx::query!(
        r#"SELECT flag_key,
                  COUNT(*) as "total!",
                  COUNT(*) FILTER (WHERE enabled) as "enabled_count!",
                  COUNT(DISTINCT tenant_id) as "distinct_tenants!",
                  MAX(evaluated_at) as "last_evaluated_at!"
           FROM flag_evaluations
           WHERE evaluated_at > NOW() - INTERVAL '30 days'
           GROUP BY flag_key ORDER BY "total!" DESC"#
    )
    .fetch_all(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(rows.into_iter().map(|r| FlagUsageStat {
        flag_key: r.flag_key, total_evaluations: r.total, enabled_count: r.enabled_count,
        distinct_tenants: r.distinct_tenants, last_evaluated_at: r.last_evaluated_at,
    }).collect()))
}

#[derive(Debug, Deserialize)]
pub struct EvaluateQuery {
    pub tier: Option<String>,
}

pub async fn evaluate_flag(
    State(state): State<AppState>,
    claims: Claims,
    Path(key): Path<String>,
    Query(q): Query<EvaluateQuery>,
) -> Result<Json<serde_json::Value>, AppError> {
    let enabled = is_enabled(&key, claims.tenant_id.as_deref(), q.tier.as_deref(), &state.pg).await;
    Ok(Json(serde_json::json!({ "key": key, "enabled": enabled })))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flag(enabled_global: bool, rollout: i32, tenant_overrides: serde_json::Value, tier_overrides: serde_json::Value) -> GlobalFeatureFlag {
        GlobalFeatureFlag { key: "new_ui".to_string(), enabled_global, rollout_percent: rollout, tenant_overrides, tier_overrides }
    }

    #[test]
    fn global_off_means_off_regardless_of_rollout() {
        let f = flag(false, 100, serde_json::json!({}), serde_json::json!({}));
        assert!(!resolve_flag(&f, Some("tenant_a"), None));
    }

    #[test]
    fn tenant_override_wins_over_rollout() {
        let f = flag(true, 0, serde_json::json!({"tenant_a": true}), serde_json::json!({}));
        assert!(resolve_flag(&f, Some("tenant_a"), None));

        let f2 = flag(true, 100, serde_json::json!({"tenant_a": false}), serde_json::json!({}));
        assert!(!resolve_flag(&f2, Some("tenant_a"), None));
    }

    #[test]
    fn same_subject_always_lands_in_same_bucket() {
        let b1 = deterministic_bucket("new_ui", "tenant_a");
        let b2 = deterministic_bucket("new_ui", "tenant_a");
        assert_eq!(b1, b2);
    }

    #[test]
    fn hundred_percent_rollout_always_on() {
        let f = flag(true, 100, serde_json::json!({}), serde_json::json!({}));
        for i in 0..20 {
            assert!(resolve_flag(&f, Some(&format!("tenant_{}", i)), None));
        }
    }

    #[test]
    fn zero_percent_rollout_always_off() {
        let f = flag(true, 0, serde_json::json!({}), serde_json::json!({}));
        for i in 0..20 {
            assert!(!resolve_flag(&f, Some(&format!("tenant_{}", i)), None));
        }
    }
}
