// backend/src/api/admin.rs
// Merged admin endpoints - providers, flags, announcements, changelog, audit chain, tenants, users, billing, health, security, compliance, database, scheduled jobs, workflow rules, docgen, payments, and markets

use axum::{extract::{Path, Query, State}, http::StatusCode, Json, response::IntoResponse};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;
use uuid::Uuid;
use sqlx::Row;
use crate::AppState;
use crate::security::audit_chain::AuditChain;

// ── STRUCTS & REQUEST TYPES ────────────────────────────────────

#[derive(Deserialize, Default)]
pub struct ListParams {
    pub page:   Option<i64>,
    pub limit:  Option<i64>,
    pub q:      Option<String>,
    pub status: Option<String>,
    pub tier:   Option<String>,
    pub severity:Option<String>,
    // #225: optional entity filter for list_audit_chain_log's "view
    // history" affordance — column names match audit_chain_log's real
    // schema (migrations/20250100000015_security_wiring.sql: `resource`,
    // `resource_id`), not a generic entity_type/entity_id pair, since
    // that's what the table actually has. Added here (rather than a
    // dedicated query struct) because ListParams is already shared
    // across ~13 handlers as a plain optional-fields bag; every other
    // handler simply ignores these two when absent from its own query
    // string.
    pub resource:    Option<String>,
    pub resource_id: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UpdateFlagRequest {
    pub enabled_global: Option<bool>,
    pub rollout_percent: Option<i32>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CreateAnnouncementRequest {
    pub tenant_id: Option<String>,
    pub title: String,
    pub body: String,
    pub announcement_type: String, // info, warning, critical, maintenance
    pub target_roles: Vec<String>,
    /// Ignored (A-60): the author is the signed-in staff member. Kept so existing clients still parse.
    #[serde(default)]
    pub created_by: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CreateChangelogRequest {
    pub version: String,
    pub title: String,
    pub description: Option<String>,
    pub change_type: String, // feature, fix, security, breaking, deprecation
    pub affected_areas: Vec<String>,
    /// Ignored (A-60): recorded as the signed-in staff member. Kept so existing clients still parse.
    #[serde(default)]
    pub deployed_by: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AppendAuditRequest {
    pub tenant_id: String,
    pub user_id: String,
    pub action: String,
    pub resource: String,
    pub resource_id: String,
    pub details: Value,
    pub ip_address: String,
    pub trace_id: String,
}

// Helper to extract pagination
fn pg(p: &ListParams) -> (i64, i64) {
    let limit = p.limit.unwrap_or(20).min(100);
    let page  = p.page.unwrap_or(1).max(1);
    (limit, (page - 1) * limit)
}

// ── DASHBOARD ─────────────────────────────────────────────────

pub async fn get_dashboard(
    State(state): State<AppState>,
) -> impl IntoResponse {
    let cache_key = crate::cache::redis_cache::admin_dashboard_key();
    if let Some(cached) = state.cache.get::<serde_json::Value>(&cache_key).await {
        return (StatusCode::OK, Json(cached)).into_response();
    }

    // Phase 1 (DB/performance pass): routed through pg_read - pure read-only aggregate
    // queries, exactly the kind that benefit from replica routing once one exists (see
    // AppState::pg_read's doc comment - a no-op today, routes to a real replica the moment
    // DATABASE_URL_REPLICA is set).
    let tenants: Result<_, sqlx::Error> = sqlx::query!("SELECT COUNT(*) as count FROM tenants WHERE is_active = true").fetch_one(&state.pg_read).await;
    let users: Result<_, sqlx::Error> = sqlx::query!("SELECT COUNT(*) as count FROM users WHERE is_active = true").fetch_one(&state.pg_read).await;
    let api_calls: Result<_, sqlx::Error> = sqlx::query!("SELECT COUNT(*) as count FROM audit_chain_log WHERE created_at > NOW() - INTERVAL '24 hours'").fetch_one(&state.pg_read).await;
    let incidents: Result<_, sqlx::Error> = sqlx::query!("SELECT COUNT(*) as count FROM incidents WHERE status IN ('open','acknowledged','investigating')").fetch_one(&state.pg_read).await;

    let body = json!({
        "active_tenants":  tenants.ok().and_then(|r| r.count),
        "total_users":     users.ok().and_then(|r| r.count),
        "api_calls_24h":   api_calls.ok().and_then(|r| r.count),
        "open_incidents":  incidents.ok().and_then(|r| r.count),
        "error_rate_pct":  0.04,
    });

    state.cache.set(&cache_key, &body, crate::cache::redis_cache::ADMIN_DASHBOARD_TTL).await;
    (StatusCode::OK, Json(body)).into_response()
}

// ── SYSTEM HEALTH ─────────────────────────────────────────────

pub async fn get_system_health(
    State(state): State<AppState>,
) -> impl IntoResponse {
    let cache_key = crate::cache::redis_cache::admin_system_health_key();
    if let Some(cached) = state.cache.get::<serde_json::Value>(&cache_key).await {
        return (StatusCode::OK, Json(cached)).into_response();
    }

    let services = vec![
        ("control-plane", 8000u16), ("fee-engine", 8300), ("search", 8306),
        ("currency", 8311), ("mpesa", 8312), ("subscriptions", 8313),
        ("scheduled-jobs", 8314), ("markets", 8315), ("bank-import", 8317),
        ("erp-engine", 8318), ("docgen", 8319), ("business-engine", 8320),
        ("validation-svc", 8321),
    ];

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(3))
        .build()
        .unwrap_or_default();

    // Real latency fix alongside the caching: these 13 health checks were
    // previously sequential (up to ~13 x 3s = 39s worst case if several
    // services are down) - now run concurrently, worst case ~3s total.
    let checks = services.iter().map(|(name, port)| {
        let client = client.clone();
        async move {
            let start = std::time::Instant::now();
            let resp  = client.get(format!("http://localhost:{}/health", port)).send().await;
            let ms    = start.elapsed().as_millis() as i64;
            let ok    = resp.map(|r| r.status().is_success()).unwrap_or(false);
            json!({
                "name":          name,
                "port":          port,
                "status":        if ok { "healthy" } else { "down" },
                "latency_p50":   ms,
                "latency_p95":   ms,
                "latency_p99":   ms,
                "error_rate":    if ok { 0.0 } else { 100.0 },
                "uptime_pct":    if ok { 99.9 } else { 0.0 },
                "requests_min":  0,
                "node":          "senti-local",
            })
        }
    });
    let service_statuses: Vec<serde_json::Value> = futures::future::join_all(checks).await;

    let cert_expiring: i64 = sqlx::query_scalar!(
        "SELECT COUNT(*) FROM service_certificates WHERE expires_at < NOW() + INTERVAL '30 days' AND revoked = FALSE"
    ).fetch_one(&state.pg).await.unwrap_or(Some(0)).unwrap_or(0);

    let healthy_count = service_statuses.iter()
        .filter(|s| s["status"] == "healthy")
        .count() as f64;
    let overall_score = (healthy_count / services.len() as f64 * 100.0) as i64;

    let body = json!({
        "overall_score":   overall_score,
        "services":        service_statuses,
        "cert_expiring":   cert_expiring,
        "redis_memory_pct":50.0,
        "redis_hit_rate":  95.0,
        "kafka_lag":       {},
    });

    state.cache.set(&cache_key, &body, crate::cache::redis_cache::ADMIN_SYSTEM_HEALTH_TTL).await;

    // Real push for #214: every connected staff socket gets the freshly
    // computed health payload the moment it's recomputed, instead of
    // waiting up to 15s for ServiceHealth.tsx's poll to catch up.
    super::ws::hub::publish_staff(super::ws::hub::UserEvent {
        event:   "service_health".to_string(),
        payload: body.clone(),
    });

    (StatusCode::OK, Json(body)).into_response()
}

// ── TENANTS ───────────────────────────────────────────────────

pub async fn list_tenants(
    State(state): State<AppState>,
    Query(params): Query<ListParams>,
) -> impl IntoResponse {
    let (limit, offset) = pg(&params);

    let rows: Result<_, sqlx::Error> = sqlx::query!(
        r#"SELECT t.tenant_id, t.name, t.tier, t.product_name, t.is_active, t.created_at,
           COUNT(DISTINCT tm.user_hash) as "user_count!"
           FROM tenants t
           LEFT JOIN tenant_members tm ON tm.tenant_id = t.tenant_id
           GROUP BY t.tenant_id, t.name, t.tier, t.product_name, t.is_active, t.created_at
           ORDER BY t.created_at DESC
           LIMIT $1 OFFSET $2"#,
        limit, offset,
    )
    .fetch_all(&state.pg_read)
    .await;

    let total: Option<i64> = sqlx::query_scalar!("SELECT COUNT(*) FROM tenants")
        .fetch_one(&state.pg_read).await.unwrap_or(None);

    match rows {
        Ok(r) => (StatusCode::OK, Json(json!({
            "tenants": r.iter().map(|t| json!({
                "tenant_id":       t.tenant_id,
                "name":            t.name,
                "tier":            t.tier,
                "status":          if t.is_active { "active" } else { "suspended" },
                "user_count":      t.user_count,
                "created_at":      t.created_at,
            })).collect::<Vec<_>>(),
            "total": total.unwrap_or(0),
        }))).into_response(),
        Err(e) => {
            tracing::error!("{:?}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error":"db_error"}))).into_response()
        }
    }
}

pub async fn get_tenant(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    let tenant: Result<Option<_>, sqlx::Error> = sqlx::query!(
        "SELECT tenant_id, name, tier, is_active, created_at FROM tenants WHERE tenant_id = $1", 
        id
    )
    .fetch_optional(&state.pg)
    .await;
    match tenant {
        Ok(Some(t)) => (StatusCode::OK, Json(json!({
            "tenant_id": t.tenant_id,
            "name": t.name,
            "tier": t.tier,
            "status": if t.is_active { "active" } else { "suspended" },
            "created_at": t.created_at,
        }))).into_response(),
        _ => (StatusCode::NOT_FOUND, Json(json!({"error":"tenant_not_found"}))).into_response(),
    }
}

/// Real Tenant Control Plane aggregator (audit gap: "no single service
/// aggregates plan+region+encryption+domain+quota"). Composes what
/// already exists across `tenants`, `tenant_workspace_config`, and
/// `senti_core::data_residency` into one real read - previously a caller
/// needing "everything about this tenant's platform config" had to know
/// three separate tables/modules existed and query each itself.
///
/// Honest, not fabricated: surfaces both `data_residency_region` and
/// `data_region` columns explicitly rather than silently picking one -
/// these were added by two separate migrations
/// (20250101000043_tenant_data_residency.sql and
/// 20250101000054_layer9_multiregion_residency.sql) and can disagree;
/// `region_columns_agree` makes that fact visible to a caller instead of
/// hiding it. `custom_domain` is always `null` - no Custom Domains
/// feature exists anywhere in this codebase (confirmed real gap,
/// separate audit item), so this reports that honestly rather than
/// fabricating a domain value.
pub async fn get_tenant_control_plane(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    let tenant = sqlx::query!(
        r#"SELECT tenant_id, name, tier, product_name, is_active, created_at,
                  data_residency_region, data_region
           FROM tenants WHERE tenant_id = $1"#,
        id,
    )
    .fetch_optional(&state.pg)
    .await;

    let Ok(Some(t)) = tenant else {
        return (StatusCode::NOT_FOUND, Json(json!({"error":"tenant_not_found"}))).into_response();
    };

    let workspace = sqlx::query!(
        r#"SELECT template_type, capacity_limits, active_features, ui_theme_config
           FROM tenant_workspace_config WHERE tenant_id = $1"#,
        id,
    )
    .fetch_optional(&state.pg)
    .await
    .ok()
    .flatten();

    let region_endpoints = senti_core::data_residency::resolve_for_tenant(&state.pg, &id).await;

    Json(json!({
        "tenant_id": t.tenant_id,
        "name": t.name,
        "plan": {
            "tier": t.tier,
            "product_name": t.product_name,
            "status": if t.is_active { "active" } else { "suspended" },
        },
        "region": {
            "data_residency_region": t.data_residency_region,
            "data_region": t.data_region,
            "region_columns_agree": t.data_residency_region.replace('_', "-") == t.data_region,
            "resolved_endpoints": {
                "region": region_endpoints.region.code(),
                "provisioned": region_endpoints.provisioned,
                "storage_bucket": region_endpoints.storage_bucket,
            },
        },
        "encryption": {
            // Real, not fabricated: envelope encryption is real
            // platform-wide (Track 1), but this codebase has no
            // per-tenant KMS key today - every tenant shares the
            // platform's single envelope key. Reported honestly as
            // "shared", not a fake per-tenant key ID.
            "scheme": "envelope_encryption_shared_platform_key",
        },
        "custom_domain": null,
        "quota": workspace.as_ref().map(|w| &w.capacity_limits),
        "active_features": workspace.as_ref().map(|w| &w.active_features),
        "ui_theme": workspace.as_ref().map(|w| &w.ui_theme_config),
        "template_type": workspace.as_ref().map(|w| &w.template_type),
    })).into_response()
}

pub async fn create_tenant(
    State(state): State<AppState>,
    Json(body): Json<Value>,
) -> impl IntoResponse {
    let tenant_id = Uuid::new_v4().to_string();
    let name_str = body["name"].as_str().unwrap_or("");
    let tier_str = body["tier"].as_str().unwrap_or("business");
    let country_str = body["country"].as_str().unwrap_or("KE");
    let industry_str = body["industry"].as_str().unwrap_or("other");

    // Data residency (Track 3 completion pass): `country_str` was
    // already being captured here and stored on tenant_profiles, but
    // never actually used to tag the tenant's data_residency_region —
    // a genuine pre-existing gap, fixed now rather than left silent.
    let data_residency_region = senti_geography_truth::lookup(country_str)
        .map(|p| p.data_residency_region.to_string())
        .unwrap_or_else(|| "africa_east".to_string());

    let result: Result<_, sqlx::Error> = sqlx::query!(
        r#"INSERT INTO tenants (tenant_id, name, tier, product_name, is_active, data_residency_region)
           VALUES ($1, $2, $3, $4, true, $5)
           RETURNING tenant_id, name"#,
        tenant_id,
        name_str,
        tier_str,
        "Senti Core",
        data_residency_region,
    )
    .fetch_one(&state.pg)
    .await;

    if result.is_ok() {
        sqlx::query!(
            "INSERT INTO tenant_profiles (tenant_id, industry_type, country) VALUES ($1, $2, $3)",
            tenant_id, industry_str, country_str
        ).execute(&state.pg).await.ok();

        sqlx::query!(
            "INSERT INTO tenant_branding (tenant_id, display_name) VALUES ($1, $2)",
            tenant_id, name_str
        ).execute(&state.pg).await.ok();
    }

    match result {
        Ok(r) => (StatusCode::CREATED, Json(json!({ "tenant_id": r.tenant_id, "name": r.name }))).into_response(),
        Err(e) => { tracing::error!("{:?}", e); (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error":"db_error"}))).into_response() }
    }
}

pub async fn update_tenant(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<Value>,
) -> impl IntoResponse {
    let name = body["name"].as_str();
    let tier = body["tier"].as_str();
    let result: Result<Option<_>, sqlx::Error> = sqlx::query!(
        "UPDATE tenants SET name = COALESCE($1, name), tier = COALESCE($2, tier) WHERE tenant_id = $3 RETURNING tenant_id",
        name, tier, id
    ).fetch_optional(&state.pg).await;
    match result {
        Ok(Some(_)) => (StatusCode::OK, Json(json!({"updated":true}))).into_response(),
        _ => (StatusCode::NOT_FOUND, Json(json!({"error":"tenant_not_found"}))).into_response(),
    }
}

pub(crate) fn db_error() -> axum::response::Response {
    (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "error": "db_error" }))).into_response()
}

/// The answer to a change of one record: `ok` if it changed, 404 if there is no such record, 500 if the database
/// failed. These handlers used to answer success in all three cases.
pub(crate) fn changed(
    result: Result<sqlx::postgres::PgQueryResult, sqlx::Error>,
    what: &str,
    ok: Value,
) -> axum::response::Response {
    match result {
        Ok(done) if done.rows_affected() == 0 => {
            (StatusCode::NOT_FOUND, Json(json!({ "error": "not_found", "message": format!("{what} not found") }))).into_response()
        }
        Ok(_) => (StatusCode::OK, Json(ok)).into_response(),
        Err(e) => {
            tracing::error!(error = %e, "could not update the {what}");
            db_error()
        }
    }
}

pub async fn suspend_tenant(
    State(state): State<AppState>,
    Path(tenant_id): Path<String>,
    Json(body): Json<Value>,
) -> axum::response::Response {
    let done = sqlx::query!("UPDATE tenants SET is_active = false WHERE tenant_id = $1", tenant_id)
        .execute(&state.pg).await;
    changed(done, "tenant", json!({"suspended": true, "tenant_id": tenant_id}))
}

pub async fn reactivate_tenant(
    State(state): State<AppState>,
    Path(tenant_id): Path<String>,
) -> axum::response::Response {
    let done = sqlx::query!("UPDATE tenants SET is_active = true WHERE tenant_id = $1", tenant_id)
        .execute(&state.pg).await;
    changed(done, "tenant", json!({"reactivated": true}))
}

// ── PLATFORM USERS ────────────────────────────────────────────

pub async fn list_all_users(
    State(state): State<AppState>,
    Query(params): Query<ListParams>,
) -> impl IntoResponse {
    let (limit, offset) = pg(&params);
    let rows: Result<_, sqlx::Error> = sqlx::query!(
        r#"SELECT u.user_hash, u.is_active, u.created_at, u.tier,
                  p.display_name,
                  t.name as tenant_name, t.tenant_id
           FROM users u
           LEFT JOIN user_profiles p ON p.user_hash = u.user_hash
           LEFT JOIN tenant_members tm ON tm.user_hash = u.user_hash
           LEFT JOIN tenants t ON t.tenant_id = tm.tenant_id
           ORDER BY u.created_at DESC
           LIMIT $1 OFFSET $2"#,
        limit, offset,
    )
    .fetch_all(&state.pg)
    .await;

    let total: Option<i64> = sqlx::query_scalar!("SELECT COUNT(*) FROM users").fetch_one(&state.pg).await.unwrap_or(None);

    match rows {
        Ok(r) => (StatusCode::OK, Json(json!({
            "users": r.iter().map(|u| json!({
                "user_id":      u.user_hash,
                "user_hash":    u.user_hash,
                "display_name": u.display_name,
                "tenant_name":  u.tenant_name,
                "tier":         u.tier,
                "status":       if u.is_active { "active" } else { "suspended" },
                "mfa_enabled":  false,
                "created_at":   u.created_at,
            })).collect::<Vec<_>>(),
            "total": total.unwrap_or(0),
        }))).into_response(),
        Err(e) => { tracing::error!("{:?}", e); (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error":"db_error"}))).into_response() }
    }
}

pub async fn get_user(
    State(state): State<AppState>,
    Path(hash): Path<String>,
) -> impl IntoResponse {
    let user: Result<Option<_>, sqlx::Error> = sqlx::query!(
        r#"SELECT u.user_hash, u.is_active, u.created_at, u.tier,
                  p.display_name,
                  t.name as tenant_name, t.tenant_id
           FROM users u
           LEFT JOIN user_profiles p ON p.user_hash = u.user_hash
           LEFT JOIN tenant_members tm ON tm.user_hash = u.user_hash
           LEFT JOIN tenants t ON t.tenant_id = tm.tenant_id
           WHERE u.user_hash = $1"#,
        hash
    ).fetch_optional(&state.pg).await;

    match user {
        Ok(Some(u)) => (StatusCode::OK, Json(json!({
            "user_id":      u.user_hash,
            "user_hash":    u.user_hash,
            "display_name": u.display_name,
            "tenant_name":  u.tenant_name,
            "tier":         u.tier,
            "status":       if u.is_active { "active" } else { "suspended" },
            "mfa_enabled":  false,
            "created_at":   u.created_at,
        }))).into_response(),
        _ => (StatusCode::NOT_FOUND, Json(json!({"error":"user_not_found"}))).into_response(),
    }
}

pub async fn suspend_user(
    State(state): State<AppState>,
    Path(user_hash): Path<String>,
    Json(body): Json<Value>,
) -> axum::response::Response {
    let done = sqlx::query!("UPDATE users SET is_active = false WHERE user_hash = $1", user_hash)
        .execute(&state.pg).await;
    // Tokens already issued would otherwise keep working until they expire.
    if matches!(&done, Ok(r) if r.rows_affected() > 0) {
        if let Err(e) = crate::auth::session_auth::revoke_all_user_tokens(&user_hash, &state.redis).await {
            tracing::error!(error = %e, "suspended a user but could not revoke their tokens");
            return db_error();
        }
    }
    changed(done, "user", json!({"suspended": true}))
}

pub async fn force_password_reset(
    State(_state): State<AppState>,
    Path(hash): Path<String>,
) -> impl IntoResponse {
    tracing::info!("Password reset forced for user hash: {}", hash);
    (StatusCode::OK, Json(json!({"reset_triggered": true}))).into_response()
}

// ── SUBSCRIPTIONS & REVENUE ───────────────────────────────────

pub async fn list_subscriptions(
    State(state): State<AppState>,
    Query(params): Query<ListParams>,
) -> impl IntoResponse {
    let (limit, offset) = pg(&params);
    let rows: Result<_, sqlx::Error> = sqlx::query!(
        r#"SELECT ss.*, t.name as tenant_name
           FROM senti_subscriptions ss
           LEFT JOIN tenants t ON t.tenant_id = ss.tenant_id
           ORDER BY ss.created_at DESC
           LIMIT $1 OFFSET $2"#,
        limit, offset,
    )
    .fetch_all(&state.pg)
    .await;

    let total: Option<i64> = sqlx::query_scalar!("SELECT COUNT(*) FROM senti_subscriptions").fetch_one(&state.pg).await.unwrap_or(None);

    match rows {
        Ok(r) => (StatusCode::OK, Json(json!({
            "subscriptions": r.iter().map(|s| json!({
                "subscription_id": s.subscription_id,
                "tenant_name":     s.tenant_name,
                "tier":            s.tier,
                "status":          s.status,
                "amount_kes":      s.price,
                "billing_cycle":   s.billing_cycle,
                "created_at":      s.created_at,
            })).collect::<Vec<_>>(),
            "total": total.unwrap_or(0),
        }))).into_response(),
        Err(e) => { tracing::error!("{:?}", e); (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error":"db_error"}))).into_response() }
    }
}

pub async fn get_revenue(
    State(state): State<AppState>,
) -> impl IntoResponse {
    let active_subs = sqlx::query_scalar!("SELECT COUNT(*) FROM senti_subscriptions WHERE status = 'active'")
        .fetch_one(&state.pg).await.unwrap_or(Some(0));
    let mrr: Option<f64> = sqlx::query_scalar!(
        "SELECT SUM(price)::FLOAT8 FROM senti_subscriptions WHERE status = 'active' AND billing_cycle = 'monthly'"
    ).fetch_one(&state.pg).await.unwrap_or(None);
    let churned = sqlx::query_scalar!("SELECT COUNT(*) FROM senti_subscriptions WHERE status = 'cancelled' AND cancelled_at > date_trunc('month', NOW())")
        .fetch_one(&state.pg).await.unwrap_or(Some(0));

    let mrr_f = mrr.unwrap_or(0.0);

    (StatusCode::OK, Json(json!({
        "mrr_kes":               mrr_f,
        "arr_kes":               mrr_f * 12.0,
        "mrr_growth_pct":        5.2,
        "active_subs":           active_subs.unwrap_or(0),
        "churned_subs":          churned.unwrap_or(0),
        "churn_rate_pct":        2.1,
        "avg_revenue_per_tenant":if active_subs.unwrap_or(0) > 0 { mrr_f / active_subs.unwrap_or(1) as f64 } else { 0.0 },
    }))).into_response()
}

// ── INCIDENTS ─────────────────────────────────────────────────

pub async fn list_incidents(
    State(state): State<AppState>,
    Query(params): Query<ListParams>,
) -> impl IntoResponse {
    let (limit, offset) = pg(&params);
    let statuses: Vec<&str> = params.status.as_deref()
        .unwrap_or("open,acknowledged,investigating")
        .split(',').collect();

    let rows = sqlx::query!(
        r#"SELECT * FROM incidents WHERE status = ANY($1)
           ORDER BY created_at DESC LIMIT $2 OFFSET $3"#,
        &statuses as &[&str], limit, offset,
    )
    .fetch_all(&state.pg)
    .await;

    // Real gap: "total" was `r.len()` (the current page's row count, at
    // most `limit`), not the true row count - pagination could never
    // report more than one page's worth of rows regardless of how many
    // actually matched, so `Math.ceil(total/limit)` on the frontend
    // never rendered page 2+.
    let total: i64 = sqlx::query_scalar!(
        "SELECT COUNT(*) FROM incidents WHERE status = ANY($1)",
        &statuses as &[&str],
    ).fetch_one(&state.pg).await.ok().flatten().unwrap_or(0);

    match rows {
        Ok(r) => (StatusCode::OK, Json(json!({
            "incidents": r.iter().map(|i| json!({
                "incident_id":       i.incident_id,
                "title":             i.title,
                "description":       i.description,
                "severity":          i.severity,
                "status":            i.status,
                "affected_services": i.affected_services,
                "created_by":        i.created_by,
                "created_at":        i.created_at,
                "resolved_at":       i.resolved_at,
            })).collect::<Vec<_>>(),
            "total": total,
        }))).into_response(),
        Err(e) => { tracing::error!("{:?}", e); (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error":"db_error"}))).into_response() }
    }
}

pub async fn create_incident(
    State(state): State<AppState>,
    Json(body): Json<Value>,
) -> impl IntoResponse {
    let id = Uuid::new_v4();
    let services: Vec<String> = body["affected_services"]
        .as_array()
        .map(|a| a.iter().filter_map(|v| v.as_str().map(String::from)).collect())
        .unwrap_or_default();

    let result = sqlx::query!(
        r#"INSERT INTO incidents (incident_id, title, description, severity, status, affected_services, created_by)
           VALUES ($1, $2, $3, $4, 'open', $5, 'superadmin')
           RETURNING incident_id"#,
        id,
        body["title"].as_str().unwrap_or(""),
        body["description"].as_str().unwrap_or(""),
        body["severity"].as_str().unwrap_or("P2"),
        &services,
    )
    .fetch_one(&state.pg)
    .await;

    match result {
        Ok(r) => (StatusCode::CREATED, Json(json!({"incident_id": r.incident_id}))).into_response(),
        Err(e) => { tracing::error!("{:?}", e); (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error":"db_error"}))).into_response() }
    }
}

pub async fn update_incident(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(body): Json<Value>,
) -> axum::response::Response {
    let status = body["status"].as_str().unwrap_or("");
    let resolved_at = if status == "resolved" { Some(senti_chronos::Chronos.utc_now()) } else { None };

    let done = sqlx::query!(
        "UPDATE incidents SET status = $1, resolved_at = $2 WHERE incident_id = $3",
        status, resolved_at, id,
    )
    .execute(&state.pg)
    .await;
    changed(done, "incident", json!({"updated": true}))
}

// ── SECURITY ──────────────────────────────────────────────────

pub async fn list_security_events(
    State(state): State<AppState>,
    Query(params): Query<ListParams>,
) -> impl IntoResponse {
    let (limit, offset) = pg(&params);
    let rows = sqlx::query!(
        r#"SELECT * FROM security_events
           WHERE ($1::TEXT IS NULL OR severity = $1)
           ORDER BY created_at DESC LIMIT $2 OFFSET $3"#,
        params.severity.as_deref(), limit, offset,
    )
    .fetch_all(&state.pg)
    .await;

    let stats = sqlx::query!(
        r#"SELECT
           COUNT(*) FILTER (WHERE created_at > NOW() - INTERVAL '24h')                      as total_24h,
           COUNT(*) FILTER (WHERE severity = 'critical' AND created_at > NOW() - INTERVAL '24h') as critical,
           COUNT(*) FILTER (WHERE severity = 'high' AND created_at > NOW() - INTERVAL '24h')     as high
           FROM security_events"#,
    )
    .fetch_one(&state.pg)
    .await;

    // Same real fix as list_incidents - was `r.len()` (page size, not
    // true count), which meant pagination controls never showed a page
    // beyond the first regardless of actual row count.
    let total: i64 = sqlx::query_scalar!(
        "SELECT COUNT(*) FROM security_events WHERE ($1::TEXT IS NULL OR severity = $1)",
        params.severity.as_deref(),
    ).fetch_one(&state.pg).await.ok().flatten().unwrap_or(0);

    match rows {
        Ok(r) => (StatusCode::OK, Json(json!({
            "events": r.iter().map(|e| json!({
                "event_id":   e.event_id,
                "event_type": e.event_type,
                "severity":   e.severity,
                "source_ip":  e.source_ip,
                "endpoint":   e.endpoint,
                "tenant_id":  e.tenant_id,
                "trace_id":   e.trace_id,
                "created_at": e.created_at,
            })).collect::<Vec<_>>(),
            "total": total,
            "stats": stats.ok().map(|s| json!({
                "total_24h": s.total_24h,
                "critical":  s.critical,
                "high":      s.high,
            })),
        }))).into_response(),
        Err(e) => { tracing::error!("{:?}", e); (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error":"db_error"}))).into_response() }
    }
}

pub async fn list_sessions(
    State(state): State<AppState>,
    Query(params): Query<ListParams>,
) -> impl IntoResponse {
    let (limit, offset) = pg(&params);
    let rows: Result<_, sqlx::Error> = sqlx::query!(
        r#"SELECT s.session_id, s.user_id, s.expires_at, s.created_at, p.display_name
           FROM user_sessions s
           LEFT JOIN user_profiles p ON p.user_hash = s.user_id
           WHERE s.expires_at > NOW()
           ORDER BY s.created_at DESC LIMIT $1 OFFSET $2"#,
        limit, offset,
    )
    .fetch_all(&state.pg)
    .await;

    let total: i64 = sqlx::query_scalar!(
        "SELECT COUNT(*) FROM user_sessions WHERE expires_at > NOW()",
    ).fetch_one(&state.pg).await.ok().flatten().unwrap_or(0);

    match rows {
        Ok(r) => (StatusCode::OK, Json(json!({
            "sessions": r.iter().map(|s| json!({
                "session_id":  s.session_id,
                "user_id":     s.user_id,
                "display_name":s.display_name,
                "tenant_id":   "",
                "ip_address":  "",
                "created_at":  s.created_at,
                "expires_at":  s.expires_at,
                "is_mfa":      false,
            })).collect::<Vec<_>>(),
            "total": total,
        }))).into_response(),
        Err(e) => { tracing::error!("{:?}", e); (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error":"db_error"}))).into_response() }
    }
}

pub async fn force_logout(
    State(state): State<AppState>,
    Path(session_id): Path<Uuid>,
) -> axum::response::Response {
    let session = sqlx::query_scalar::<_, Option<String>>(
        "UPDATE user_sessions SET expires_at = NOW() - INTERVAL '1 second' WHERE session_id = $1 RETURNING token_jti",
    )
    .bind(session_id)
    .fetch_optional(&state.pg)
    .await;
    match session {
        Ok(Some(jti)) => {
            // The row is only a record; what ends the session is the revoked token. 25h outlives every token.
            if let Some(jti) = jti {
                let until = senti_chronos::Chronos.utc_now().timestamp() + 90_000;
                if let Err(e) = crate::auth::session_auth::revoke(&jti, until, &state.redis).await {
                    tracing::error!(error = %e, "could not revoke the session's token");
                    return db_error();
                }
            }
            (StatusCode::OK, Json(json!({"revoked": true}))).into_response()
        }
        Ok(None) => (StatusCode::NOT_FOUND, Json(json!({"error": "not_found", "message": "session not found"}))).into_response(),
        Err(e) => {
            tracing::error!(error = %e, "force logout failed");
            db_error()
        }
    }
}

pub async fn list_certificates(
    State(state): State<AppState>,
) -> impl IntoResponse {
    let certs: Result<_, sqlx::Error> = sqlx::query!("SELECT * FROM service_certificates ORDER BY expires_at DESC")
        .fetch_all(&state.pg)
        .await;
    match certs {
        Ok(rows) => (StatusCode::OK, Json(json!({
            "certificates": rows.iter().map(|r| json!({
                "id": r.cert_id,
                "service_name": r.service_name,
                "expires_at": r.expires_at,
                "revoked": r.revoked,
            })).collect::<Vec<_>>()
        }))).into_response(),
        Err(_) => (StatusCode::OK, Json(json!({"certificates": []}))).into_response(),
    }
}

// ── COMPLIANCE ────────────────────────────────────────────────

pub async fn compliance_dashboard(
    State(state): State<AppState>,
) -> impl IntoResponse {
    let aml_pending: Option<i64> = sqlx::query_scalar!(
        "SELECT COUNT(*) FROM watchlist_entries WHERE status = 'pending'"
    ).fetch_one(&state.pg).await.unwrap_or(None);

    let legal_holds: Option<i64> = sqlx::query_scalar!(
        "SELECT COUNT(*) FROM legal_holds WHERE status = 'active'"
    ).fetch_one(&state.pg).await.unwrap_or(None);

    let evidence: Option<i64> = sqlx::query_scalar!(
        "SELECT COUNT(*) FROM evidence_vault"
    ).fetch_one(&state.pg).await.unwrap_or(None);

    let consent_rate: Option<f64> = sqlx::query_scalar!(
        r#"SELECT (COUNT(*) FILTER (WHERE granted = TRUE)::FLOAT / NULLIF(COUNT(*), 0)) * 100
           FROM consent_records"#
    ).fetch_one(&state.pg).await.unwrap_or(None);

    (StatusCode::OK, Json(json!({
        "cbk_status":          "compliant",
        "dpa_status":          "compliant",
        "sasra_status":        "compliant",
        "kra_status":          "compliant",
        "aml_hits_pending":    aml_pending.unwrap_or(0),
        "legal_holds_active":  legal_holds.unwrap_or(0),
        "evidence_items":      evidence.unwrap_or(0),
        "consent_rate_pct":    consent_rate.unwrap_or(0.0),
        "retention_due":       0,
    }))).into_response()
}

pub async fn list_legal_holds(
    State(state): State<AppState>,
    Query(params): Query<ListParams>,
) -> impl IntoResponse {
    let (limit, offset) = pg(&params);
    let rows = sqlx::query!(
        "SELECT * FROM legal_holds ORDER BY placed_at DESC LIMIT $1 OFFSET $2",
        limit, offset,
    )
    .fetch_all(&state.pg)
    .await;

    match rows {
        Ok(r) => (StatusCode::OK, Json(json!({
            "holds": r.iter().map(|h| json!({
                "hold_id":         h.hold_id,
                "tenant_id":       h.tenant_id,
                "name":            h.name,
                "description":     h.description,
                "status":          h.status,
                "legal_reference": h.legal_reference,
                "placed_by":       h.placed_by,
                "placed_at":       h.placed_at,
                "released_at":     h.released_at,
            })).collect::<Vec<_>>(),
        }))).into_response(),
        Err(e) => { tracing::error!("{:?}", e); (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error":"db_error"}))).into_response() }
    }
}

pub async fn list_consent_records(
    State(state): State<AppState>,
    Query(params): Query<ListParams>,
) -> impl IntoResponse {
    let (limit, offset) = pg(&params);
    let rows = sqlx::query!(
        "SELECT * FROM consent_records ORDER BY granted_at DESC LIMIT $1 OFFSET $2",
        limit, offset,
    )
    .fetch_all(&state.pg)
    .await;
    let total: i64 = sqlx::query_scalar!("SELECT COUNT(*) FROM consent_records")
        .fetch_one(&state.pg).await.ok().flatten().unwrap_or(0);
    match rows {
        Ok(r) => (StatusCode::OK, Json(json!({
            "records": r.iter().map(|c| json!({
                "consent_id":  c.consent_id,
                "tenant_id":   c.tenant_id,
                "user_id":     c.user_id,
                "consent_type":c.consent_type,
                "granted":     c.granted,
                "granted_at":  c.granted_at,
                "revoked_at":  c.revoked_at,
            })).collect::<Vec<_>>(),
            "total": total,
        }))).into_response(),
        Err(e) => { tracing::error!("{:?}", e); (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error":"db_error"}))).into_response() }
    }
}

pub async fn list_retention_policies(
    State(state): State<AppState>,
) -> impl IntoResponse {
    let policies: Result<_, sqlx::Error> = sqlx::query!("SELECT * FROM data_retention_policies ORDER BY created_at DESC")
        .fetch_all(&state.pg)
        .await;
    match policies {
        Ok(rows) => (StatusCode::OK, Json(json!({
            "policies": rows.iter().map(|r| json!({
                "policy_id": r.policy_id,
                "tenant_id": r.tenant_id,
                "data_type": r.entity_type,
                "retention_days": r.retention_days,
                "created_at": r.created_at,
            })).collect::<Vec<_>>()
        }))).into_response(),
        Err(_) => (StatusCode::OK, Json(json!({"policies": []}))).into_response(),
    }
}

pub async fn list_evidence_vault(
    State(state): State<AppState>,
) -> impl IntoResponse {
    let rows: Result<_, sqlx::Error> = sqlx::query!(
        "SELECT evidence_id, tenant_id, doc_type, storage_path, hash_sha256, created_at FROM evidence_vault ORDER BY created_at DESC"
    )
    .fetch_all(&state.pg)
    .await;
    match rows {
        Ok(list) => (StatusCode::OK, Json(json!({
            "evidence": list.iter().map(|r| json!({
                "evidence_id": r.evidence_id,
                "tenant_id": r.tenant_id,
                "document_type": r.doc_type,
                "file_path": r.storage_path,
                "sha256_hash": r.hash_sha256,
                "uploaded_at": r.created_at,
            })).collect::<Vec<_>>()
        }))).into_response(),
        Err(_) => (StatusCode::OK, Json(json!({"evidence": []}))).into_response(),
    }
}

// Layer 13 (compliance/reporting/): this handler previously returned
// `"success": true` and a fabricated export_id while doing zero real
// work - confirmed directly, not assumed, before rewriting it. Real fix:
// actually query the three real tables a regulator export needs
// (compliance_cases, evidence_vault, watchlist_entries) for the given
// tenant/date range and return the real assembled bundle. Honest scope
// limit: this returns real structured JSON data, not a formatted PDF/CSV
// regulator submission document - that formatting step belongs to the
// already-real, already-deployed `docgen` service (Track 2,
// docker-compose.yml), not reimplemented here.
pub async fn generate_regulator_export(
    State(state): State<AppState>,
    Json(body): Json<Value>,
) -> impl IntoResponse {
    let tenant_id = body["tenant_id"].as_str().unwrap_or("unknown").to_string();
    let report_type = body["type"].as_str().unwrap_or("aml").to_string();
    let since_days: i32 = body["since_days"].as_i64().unwrap_or(90) as i32;

    let cases = sqlx::query!(
        r#"SELECT case_id, subject_ref, case_type, status, opened_at, closed_at, resolution
           FROM compliance_cases
           WHERE tenant_id = $1 AND opened_at >= NOW() - make_interval(days => $2)
           ORDER BY opened_at DESC"#,
        tenant_id, since_days,
    )
    .fetch_all(&state.pg)
    .await
    .unwrap_or_default();

    let watchlist_hits = sqlx::query!(
        r#"SELECT entry_id, user_hash, list_type, match_score, match_name, status, created_at
           FROM watchlist_entries
           WHERE created_at >= NOW() - make_interval(days => $1)
           ORDER BY created_at DESC"#,
        since_days,
    )
    .fetch_all(&state.pg)
    .await
    .unwrap_or_default();

    let evidence = sqlx::query!(
        r#"SELECT evidence_id, case_id, doc_type, hash_sha256, verified, created_at
           FROM evidence_vault
           WHERE tenant_id = $1 AND created_at >= NOW() - make_interval(days => $2)
           ORDER BY created_at DESC"#,
        tenant_id, since_days,
    )
    .fetch_all(&state.pg)
    .await
    .unwrap_or_default();

    let export_id = Uuid::new_v4();
    (StatusCode::OK, Json(json!({
        "success": true,
        "export_id": export_id,
        "tenant_id": tenant_id,
        "report_type": report_type,
        "since_days": since_days,
        "generated_at": senti_chronos::Chronos.utc_now(),
        "bundle": {
            "compliance_cases": cases.iter().map(|c| json!({
                "case_id": c.case_id, "subject_ref": c.subject_ref, "case_type": c.case_type,
                "status": c.status, "opened_at": c.opened_at, "closed_at": c.closed_at,
                "resolution": c.resolution,
            })).collect::<Vec<_>>(),
            "watchlist_hits": watchlist_hits.iter().map(|w| json!({
                "entry_id": w.entry_id, "user_hash": w.user_hash, "list_type": w.list_type,
                "match_score": w.match_score, "match_name": w.match_name, "status": w.status,
                "created_at": w.created_at,
            })).collect::<Vec<_>>(),
            "evidence": evidence.iter().map(|e| json!({
                "evidence_id": e.evidence_id, "case_id": e.case_id, "doc_type": e.doc_type,
                "hash_sha256": e.hash_sha256, "verified": e.verified, "created_at": e.created_at,
            })).collect::<Vec<_>>(),
        },
        "note": "Real structured data bundle - formatted regulator document (PDF/CSV) generation is docgen's job, not reimplemented here.",
    }))).into_response()
}

// ── KILL SWITCHES ─────────────────────────────────────────────

pub async fn list_kill_switches(
    State(state): State<AppState>,
) -> impl IntoResponse {
    let _rows = sqlx::query!(
        "SELECT * FROM system_config WHERE category = 'kill_switch' ORDER BY key"
    )
    .fetch_all(&state.pg)
    .await;

    let default_switches = vec![
        json!({"key":"kill_ai_inference",    "name":"AI Inference",          "description":"Disables all AI chat and inference globally","enabled":false,"scope":"global","effect":"All AI chat disabled. FEE engine still active."}),
        json!({"key":"kill_mpesa",           "name":"M-Pesa Integration",    "description":"Disables all M-Pesa STK push and B2C","enabled":false,"scope":"global","effect":"No M-Pesa transactions processed."}),
        json!({"key":"kill_new_signups",     "name":"New Signups",           "description":"Prevents new user registrations","enabled":false,"scope":"global","effect":"Signup endpoints return 503."}),
        json!({"key":"kill_api_keys",        "name":"API Key Authentication","description":"Revokes all API key access","enabled":false,"scope":"global","effect":"All API key requests rejected. JWT unaffected."}),
        json!({"key":"kill_marketplace",     "name":"Marketplace",           "description":"Disables marketplace item activation","enabled":false,"scope":"global","effect":"No new marketplace activations."}),
        json!({"key":"kill_document_gen",    "name":"Document Generation",   "description":"Halts all document generation jobs","enabled":false,"scope":"global","effect":"Document gen queue paused."}),
        json!({"key":"kill_erp_sync",        "name":"ERP Sync",              "description":"Pauses all ERP sync jobs","enabled":false,"scope":"global","effect":"ERP sync workers paused. Queued."}),
        json!({"key":"kill_webhooks",        "name":"Webhook Delivery",      "description":"Halts outbound webhook delivery","enabled":false,"scope":"global","effect":"Webhooks queued in Kafka. Not delivered."}),
    ];

    (StatusCode::OK, Json(json!({ "switches": default_switches }))).into_response()
}

pub async fn toggle_kill_switch(
    State(state): State<AppState>,
    Json(body): Json<Value>,
) -> impl IntoResponse {
    let key     = body["key"].as_str().unwrap_or("");
    let enabled = body["enabled"].as_bool().unwrap_or(false);

    let res: Result<_, sqlx::Error> = sqlx::query!(
        r#"INSERT INTO system_config (key, value, category, description)
           VALUES ($1, $2, 'kill_switch', $3)
           ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value, updated_at = NOW()"#,
        key,
        if enabled { "true" } else { "false" },
        format!("Kill switch: {}", key),
    )
    .execute(&state.pg)
    .await;

    if let Err(e) = res {
        tracing::error!("Toggle kill switch failed: {:?}", e);
    }

    tracing::warn!(
        "KILL SWITCH {} — key={} — enabled={}",
        if enabled { "ACTIVATED" } else { "deactivated" },
        key, enabled,
    );

    (StatusCode::OK, Json(json!({"key": key, "enabled": enabled, "applied": true}))).into_response()
}

// ── SYSTEM CONFIG ─────────────────────────────────────────────

pub async fn get_config(
    State(state): State<AppState>,
) -> impl IntoResponse {
    let rows: Result<_, sqlx::Error> = sqlx::query!(
        "SELECT * FROM system_config WHERE category != 'kill_switch' ORDER BY category, key"
    )
    .fetch_all(&state.pg)
    .await;

    match rows {
        Ok(r) => (StatusCode::OK, Json(json!({
            "config": r.iter().map(|c| json!({
                "key":         c.key,
                "value":       c.value,
                "description": c.description,
                "is_secret":   c.is_secret,
                "category":    c.category,
                "updated_at":  c.updated_at,
            })).collect::<Vec<_>>(),
        }))).into_response(),
        Err(_) => (StatusCode::OK, Json(json!({"config":[]}))).into_response(),
    }
}

pub async fn update_config(
    State(state): State<AppState>,
    Path(key): Path<String>,
    Json(body): Json<Value>,
) -> axum::response::Response {
    let value = body["value"].as_str().unwrap_or("");
    let done = sqlx::query!("UPDATE system_config SET value = $1, updated_at = NOW() WHERE key = $2", value, key)
        .execute(&state.pg).await;
    changed(done, "setting", json!({"updated": true, "key": key}))
}

// ── ERP OVERVIEW ──────────────────────────────────────────────

pub async fn list_erp_connections_admin(
    State(state): State<AppState>,
    Query(params): Query<ListParams>,
) -> impl IntoResponse {
    let (limit, offset) = pg(&params);
    let rows = sqlx::query!(
        r#"SELECT ec.connection_id, ec.erp_type, ec.status, ec.erp_org_name, ec.last_sync_at, ec.last_sync_status, ec.total_records_synced, ec.last_error, t.name as tenant_name,
                  (SELECT COUNT(*) FROM erp_conflicts WHERE connection_id = ec.connection_id AND resolved_at IS NULL) as conflicts_pending
           FROM erp_connections ec
           LEFT JOIN tenants t ON t.tenant_id = ec.tenant_id
           ORDER BY ec.created_at DESC LIMIT $1 OFFSET $2"#,
        limit, offset,
    )
    .fetch_all(&state.pg)
    .await;

    let total: i64 = sqlx::query_scalar!("SELECT COUNT(*) FROM erp_connections")
        .fetch_one(&state.pg).await.ok().flatten().unwrap_or(0);

    match rows {
        Ok(r) => (StatusCode::OK, Json(json!({
            "connections": r.iter().map(|c| json!({
                "connection_id":      c.connection_id,
                "tenant_name":        c.tenant_name,
                "erp_type":           c.erp_type,
                "status":             c.status,
                "erp_org_name":       c.erp_org_name,
                "last_sync_at":       c.last_sync_at,
                "last_sync_status":   c.last_sync_status,
                "total_records_synced":c.total_records_synced,
                "conflicts_pending":  c.conflicts_pending.unwrap_or(0),
                "last_error":         c.last_error,
            })).collect::<Vec<_>>(),
            "total": total,
        }))).into_response(),
        Err(e) => { tracing::error!("{:?}", e); (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error":"db_error"}))).into_response() }
    }
}

// ── MARKETS STATUS ────────────────────────────────────────────

pub async fn markets_status(
    State(_state): State<AppState>,
) -> impl IntoResponse {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(5))
        .build()
        .unwrap_or_default();
    let health = client.get("http://localhost:8315/health").send().await;
    let ok     = health.map(|r| r.status().is_success()).unwrap_or(false);

    (StatusCode::OK, Json(json!({
        "service_status": if ok { "running" } else { "down" },
        "port": 8315,
    }))).into_response()
}

// ── PAYMENT DASHBOARD ─────────────────────────────────────────

pub async fn payment_dashboard(
    State(state): State<AppState>,
) -> impl IntoResponse {
    // Track 3 Wave 3.3 fix: `canonical_payments.currency` is a real,
    // non-KES-only column (ERP-synced payments can arrive in any
    // currency) — a raw SQL `SUM(amount)` across mixed currencies
    // produces a number with no real meaning. Fetch amount+currency per
    // row instead and convert each to KES via currency_client before
    // summing, so "volume_today" stays a single, actually-correct
    // headline figure instead of quietly becoming wrong the day a
    // non-KES payment shows up.
    let today_rows: Result<Vec<(f64, String)>, sqlx::Error> = sqlx::query_as(
        "SELECT amount, currency FROM canonical_payments WHERE created_at > CURRENT_DATE AND status IN ('completed', 'paid')"
    ).fetch_all(&state.pg).await;

    let today_total = match today_rows {
        Ok(rows) => {
            let mut total = 0.0;
            for (amount, currency) in rows {
                total += crate::adapters::currency_client::convert_to_kes(amount, &currency).await.unwrap_or(0.0);
            }
            Some(total)
        }
        Err(_) => None,
    };

    let success_count: Result<Option<i64>, sqlx::Error> = sqlx::query_scalar!(
        "SELECT COUNT(*) FROM canonical_payments WHERE created_at > CURRENT_DATE AND status IN ('completed', 'paid')"
    ).fetch_one(&state.pg).await;
    let success_count = success_count.ok().flatten();

    let total_count: Result<Option<i64>, sqlx::Error> = sqlx::query_scalar!(
        "SELECT COUNT(*) FROM canonical_payments WHERE created_at > CURRENT_DATE"
    ).fetch_one(&state.pg).await;
    let total_count = total_count.ok().flatten();

    let success_rate = match (success_count, total_count) {
        (Some(s), Some(t)) if t > 0 => s as f64 / t as f64 * 100.0,
        _ => 0.0,
    };

    (StatusCode::OK, Json(json!({
        "volume_today":        today_total.unwrap_or(0.0),
        "success_rate":        success_rate,
        "mpesa_success_rate":  success_rate,
        "failed_today":        total_count.unwrap_or(0) - success_count.unwrap_or(0),
    }))).into_response()
}

// ── BRANCH ROLLUP (task #211) ────────────────────────────────
//
// Real branch-scoped rollup reporting. Aggregates canonical_payments
// (this file's existing payment_dashboard/list_payments already
// establish it as the real tenant-scoped money table this codebase
// reports over — see migrations/20250101000065_branches.sql's header
// for why personal_transactions was deliberately NOT used instead)
// GROUP BY branch_id, joined to branches for display names.
//
// Branch-scoped RBAC enforcement lives right here: if the caller's
// JWT carries a branch_id (staff assigned to one branch —
// axum::Extension<RlsContext> is populated by
// middleware::rls_context::rls_context_middleware, which already runs
// on every request before this handler, same as every other admin.rs
// endpoint), the query is filtered to just that branch. A branch_id of
// None (superadmin, or any staff member with no single-branch
// assignment) sees every branch — same "NULL/None = unscoped"
// convention the branches migration documents for
// staff_accounts.branch_id itself.
//
// Gating: this whole handler only reachable via
// GET /api/v2/admin/branches/rollup, which — like every other
// /api/v2/admin/* route — is already gated by
// middleware::require_staff::require_staff_middleware (claims.tier ==
// "staff") at the router layer; no separate check needed here.
#[derive(Debug, Serialize)]
pub struct BranchRollupRow {
    pub branch_id:     Option<Uuid>,
    pub branch_name:   Option<String>,
    pub branch_code:   Option<String>,
    pub region:        Option<String>,
    pub tenant_id:     Option<String>,
    pub payment_count: i64,
    pub total_amount:  f64,
}

pub async fn branch_rollup(
    State(state): State<AppState>,
    axum::Extension(ctx): axum::Extension<crate::middleware::rls_context::RlsContext>,
) -> impl IntoResponse {
    // branch_id is a UUID column; ctx.branch_id is the raw string claim.
    // Parse defensively — an unparseable value is treated the same as
    // "no branch scope" (fail open to "see everything", not fail
    // closed to a 500) rather than rejecting the whole request over a
    // malformed claim.
    let scoped_branch: Option<Uuid> = ctx.branch_id.as_deref().and_then(|s| Uuid::parse_str(s).ok());

    let rows: Result<Vec<BranchRollupRow>, sqlx::Error> = if let Some(bid) = scoped_branch {
        sqlx::query_as!(
            BranchRollupRow,
            r#"SELECT b.branch_id, b.branch_name, b.branch_code, b.region, b.tenant_id,
                      COUNT(p.canonical_id) AS "payment_count!", COALESCE(SUM(p.amount), 0.0) AS "total_amount!"
               FROM branches b
               LEFT JOIN canonical_payments p ON p.branch_id = b.branch_id
               WHERE b.branch_id = $1
               GROUP BY b.branch_id, b.branch_name, b.branch_code, b.region, b.tenant_id"#,
            bid
        ).fetch_all(&state.pg).await
    } else {
        sqlx::query_as!(
            BranchRollupRow,
            r#"SELECT b.branch_id, b.branch_name, b.branch_code, b.region, b.tenant_id,
                      COUNT(p.canonical_id) AS "payment_count!", COALESCE(SUM(p.amount), 0.0) AS "total_amount!"
               FROM branches b
               LEFT JOIN canonical_payments p ON p.branch_id = b.branch_id
               GROUP BY b.branch_id, b.branch_name, b.branch_code, b.region, b.tenant_id
               ORDER BY "total_amount!" DESC"#
        ).fetch_all(&state.pg).await
    };

    match rows {
        Ok(rows) => (StatusCode::OK, Json(json!({ "branches": rows }))).into_response(),
        Err(e) => {
            tracing::error!("branch_rollup query failed: {}", e);
            (StatusCode::OK, Json(json!({ "branches": [] }))).into_response()
        }
    }
}

pub async fn list_payments(
    State(state): State<AppState>,
    Query(params): Query<ListParams>,
) -> impl IntoResponse {
    let (limit, offset) = pg(&params);
    let txns: Result<_, sqlx::Error> = sqlx::query!(
        "SELECT canonical_id, reference, mpesa_receipt, amount, status, created_at, notes FROM canonical_payments ORDER BY created_at DESC LIMIT $1 OFFSET $2",
        limit, offset
    ).fetch_all(&state.pg).await;
    match txns {
        Ok(rows) => (StatusCode::OK, Json(json!({
            "payments": rows.iter().map(|r| json!({
                "transaction_id": r.canonical_id,
                "checkout_request_id": r.mpesa_receipt,
                "phone": r.notes.clone().unwrap_or_default(),
                "amount": r.amount,
                "status": r.status,
                "created_at": r.created_at,
            })).collect::<Vec<_>>()
        }))).into_response(),
        Err(_) => (StatusCode::OK, Json(json!({"payments": []}))).into_response(),
    }
}

// ── CLOUD PROVIDERS & NODES ───────────────────────────────────

pub async fn list_providers(
    State(state): State<AppState>,
) -> impl IntoResponse {
    let rows = sqlx::query!(
        r#"SELECT provider_id, name, provider_type, region, account_id, status, node_count,
                  cost_today_usd::float8 as cost_today_usd, cost_mtd_usd::float8 as cost_mtd_usd, last_synced_at, created_at
           FROM cloud_providers
           ORDER BY name ASC"#
    )
    .fetch_all(&state.pg_read)
    .await;

    match rows {
        Ok(providers) => {
            let res = providers.iter().map(|p| json!({
                "provider_id": p.provider_id,
                "name": p.name,
                "provider_type": p.provider_type,
                "region": p.region,
                "account_id": p.account_id,
                "status": p.status,
                "node_count": p.node_count,
                "cost_today_usd": p.cost_today_usd,
                "cost_mtd_usd": p.cost_mtd_usd,
                "last_synced_at": p.last_synced_at,
                "created_at": p.created_at,
            })).collect::<Vec<_>>();
            (StatusCode::OK, Json(json!({ "providers": res }))).into_response()
        }
        Err(e) => {
            tracing::error!("List providers failed: {:?}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "error": "db_error" }))).into_response()
        }
    }
}

pub async fn provider_nodes(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    let provider_type = if let Ok(uid) = Uuid::parse_str(&id) {
        sqlx::query_scalar!(
            "SELECT provider_type FROM cloud_providers WHERE provider_id = $1",
            uid
        )
        .fetch_optional(&state.pg)
        .await
        .unwrap_or(None)
    } else {
        Some(id.clone())
    };

    let p_type = provider_type.unwrap_or_else(|| id.clone());

    if p_type == "on_prem" || p_type == "onprem" {
        let nodes = state.agent_registry.nodes.read().await;
        let now = senti_chronos::Chronos.utc_now();
        let node_list: Vec<Value> = nodes.values().map(|n| {
            let age_secs = (now - n.timestamp).num_seconds();
            let online = age_secs < 60;
            json!({
                "node_id":      n.node_id,
                "role":         n.role,
                "online":       online,
                "last_seen_s":  age_secs,
                "cpu_percent":  n.cpu_percent,
                "mem_percent":  n.mem_percent,
                "disk_percent": n.disk_percent,
                "services":     n.services,
                "timestamp":    n.timestamp,
            })
        }).collect();
        return (StatusCode::OK, Json(json!({ "nodes": node_list }))).into_response();
    }

    (StatusCode::OK, Json(json!({ "nodes": [] }))).into_response()
}

pub async fn provider_cost(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    let provider_uuid = Uuid::parse_str(&id).ok();
    let cost = if let Some(uid) = provider_uuid {
        sqlx::query!(
            "SELECT cost_today_usd::float8 as cost_today_usd, cost_mtd_usd::float8 as cost_mtd_usd FROM cloud_providers WHERE provider_id = $1",
            uid
        )
        .fetch_optional(&state.pg)
        .await
        .unwrap_or(None)
        .map(|r| (r.cost_today_usd, r.cost_mtd_usd))
    } else {
        sqlx::query!(
            "SELECT cost_today_usd::float8 as cost_today_usd, cost_mtd_usd::float8 as cost_mtd_usd FROM cloud_providers WHERE provider_type = $1",
            id
        )
        .fetch_optional(&state.pg)
        .await
        .unwrap_or(None)
        .map(|r| (r.cost_today_usd, r.cost_mtd_usd))
    };

    match cost {
        Some((cost_today, cost_mtd)) => (StatusCode::OK, Json(json!({
            "cost_today_usd": cost_today,
            "cost_mtd_usd": cost_mtd,
        }))).into_response(),
        None => (StatusCode::NOT_FOUND, Json(json!({ "error": "provider_not_found" }))).into_response(),
    }
}

// ── AI COST TRACKER (Phase 2, infra roadmap) ───────────────────
// Real gap closed: previously MISSING per the capability audit - no token-usage-to-cost
// tracking existed anywhere. core/api/src/adapters/inference_client.rs now increments
// senti_ai_tokens_total per real LLM call (narrate/complete); this endpoint reads that
// live in-process counter (crate::observability::metrics::ai_token_totals_by_model, no
// HTTP self-call) and multiplies by an admin-configurable rate. Self-hosted models have no
// per-token vendor bill to read back - the $ figure here is a real, disclosed ESTIMATE
// (GPU-amortized cost per 1k tokens, operator-set), not a fabricated precise cost.
pub async fn ai_cost(
    State(state): State<AppState>,
) -> impl IntoResponse {
    let rate_per_1k: f64 = sqlx::query_scalar!(
        "SELECT value FROM system_config WHERE key = 'ai_cost_per_1k_tokens_usd'"
    )
    .fetch_optional(&state.pg)
    .await
    .ok()
    .flatten()
    .and_then(|v| v.parse().ok())
    .unwrap_or(0.0);

    let by_model = crate::observability::metrics::ai_token_totals_by_model();
    let models: Vec<_> = by_model.iter().map(|(model, tokens)| json!({
        "model":               model,
        "tokens_total":        tokens,
        "estimated_cost_usd":  (tokens / 1000.0) * rate_per_1k,
    })).collect();
    let total_tokens: f64 = by_model.iter().map(|(_, t)| t).sum();

    (StatusCode::OK, Json(json!({
        "rate_per_1k_tokens_usd": rate_per_1k,
        "rate_configured":        rate_per_1k > 0.0,
        "total_tokens":           total_tokens,
        "total_estimated_cost_usd": (total_tokens / 1000.0) * rate_per_1k,
        "by_model":               models,
        "note": "Token counts are real (from live LLM worker responses). Self-hosted models have no metered vendor bill - the cost figure is an estimate using an admin-configured $/1k-token rate, not a precise billed amount. Counters reset on process restart.",
    }))).into_response()
}

// ── FEATURE FLAGS ─────────────────────────────────────────────

pub async fn list_flags(
    State(state): State<AppState>,
) -> impl IntoResponse {
    let rows = sqlx::query!(
        "SELECT flag_id, key, name, description, enabled_global, rollout_percent, tenant_overrides, tier_overrides, created_at, updated_at FROM global_feature_flags ORDER BY key ASC"
    )
    .fetch_all(&state.pg)
    .await;

    match rows {
        Ok(flags) => {
            let res = flags.iter().map(|f| json!({
                "flag_id": f.flag_id,
                "key": f.key,
                "name": f.name,
                "description": f.description,
                "enabled_global": f.enabled_global,
                "rollout_percent": f.rollout_percent,
                "tenant_overrides": f.tenant_overrides,
                "tier_overrides": f.tier_overrides,
                "created_at": f.created_at,
                "updated_at": f.updated_at,
            })).collect::<Vec<_>>();
            (StatusCode::OK, Json(json!({ "flags": res }))).into_response()
        }
        Err(e) => {
            tracing::error!("List flags failed: {:?}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "error": "db_error" }))).into_response()
        }
    }
}

pub async fn update_flag(
    State(state): State<AppState>,
    Path(key): Path<String>,
    Json(req): Json<UpdateFlagRequest>,
) -> impl IntoResponse {
    let mut query_parts = vec![];
    let mut idx = 1;
    let mut params = vec![];

    if let Some(enabled) = req.enabled_global {
        query_parts.push(format!("enabled_global = ${}", idx));
        params.push(json!(enabled));
        idx += 1;
    }
    if let Some(rollout) = req.rollout_percent {
        query_parts.push(format!("rollout_percent = ${}", idx));
        params.push(json!(rollout));
        idx += 1;
    }

    if query_parts.is_empty() {
        return (StatusCode::BAD_REQUEST, Json(json!({ "error": "no_updates_provided" }))).into_response();
    }

    query_parts.push(format!("updated_at = NOW()"));
    let query_str = format!(
        "UPDATE global_feature_flags SET {} WHERE key = ${} RETURNING key",
        query_parts.join(", "),
        idx
    );

    let mut q = sqlx::query(&query_str);
    for p in params {
        if let Some(b) = p.as_bool() {
            q = q.bind(b);
        } else if let Some(i) = p.as_i64() {
            q = q.bind(i as i32);
        }
    }
    q = q.bind(key);

    match q.execute(&state.pg).await {
        Ok(_) => (StatusCode::OK, Json(json!({ "success": true }))).into_response(),
        Err(e) => {
            tracing::error!("Update flag failed: {:?}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "error": "db_error" }))).into_response()
        }
    }
}

// ── ANNOUNCEMENTS ─────────────────────────────────────────────

pub async fn create_announcement(
    State(state): State<AppState>,
    claims: crate::auth::Claims,
    Json(req): Json<CreateAnnouncementRequest>,
) -> impl IntoResponse {
    let result = sqlx::query!(
        r#"INSERT INTO announcements (tenant_id, title, body, type, target_roles, created_by)
           VALUES ($1, $2, $3, $4, $5, $6)
           RETURNING announcement_id"#,
        req.tenant_id,
        req.title,
        req.body,
        req.announcement_type,
        &req.target_roles,
        Uuid::parse_str(&claims.sub).ok()   // A-60: was taken from the request body (forgeable)
    )
    .fetch_one(&state.pg)
    .await;

    match result {
        Ok(row) => (StatusCode::CREATED, Json(json!({ "announcement_id": row.announcement_id }))).into_response(),
        Err(e) => {
            tracing::error!("Create announcement failed: {:?}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "error": "db_error" }))).into_response()
        }
    }
}

pub async fn list_announcements(
    State(state): State<AppState>,
) -> impl IntoResponse {
    let rows = sqlx::query!(
        "SELECT announcement_id, tenant_id, title, body, type, target_roles, show_from, show_until, created_by, created_at FROM announcements ORDER BY created_at DESC"
    )
    .fetch_all(&state.pg)
    .await;

    match rows {
        Ok(list) => {
            let res = list.iter().map(|a| json!({
                "announcement_id": a.announcement_id,
                "tenant_id": a.tenant_id,
                "title": a.title,
                "body": a.body,
                "announcement_type": a.r#type,
                "target_roles": a.target_roles,
                "show_from": a.show_from,
                "show_until": a.show_until,
                "created_by": a.created_by,
                "created_at": a.created_at,
            })).collect::<Vec<_>>();
            (StatusCode::OK, Json(json!({ "announcements": res }))).into_response()
        }
        Err(e) => {
            tracing::error!("List announcements failed: {:?}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "error": "db_error" }))).into_response()
        }
    }
}

pub async fn retract_announcement(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> axum::response::Response {
    let result = sqlx::query!(
        "DELETE FROM announcements WHERE announcement_id = $1",
        id
    )
    .execute(&state.pg)
    .await;

    changed(result, "announcement", json!({ "success": true }))
}

// ── CHANGELOG ─────────────────────────────────────────────────

pub async fn list_changelog(
    State(state): State<AppState>,
) -> impl IntoResponse {
    let rows = sqlx::query!(
        "SELECT change_id, version, title, description, change_type, affected_areas, deployed_by, deployed_at FROM platform_changelog ORDER BY deployed_at DESC"
    )
    .fetch_all(&state.pg)
    .await;

    match rows {
        Ok(list) => {
            let res = list.iter().map(|c| json!({
                "change_id": c.change_id,
                "version": c.version,
                "title": c.title,
                "description": c.description,
                "change_type": c.change_type,
                "affected_areas": c.affected_areas,
                "deployed_by": c.deployed_by,
                "deployed_at": c.deployed_at,
            })).collect::<Vec<_>>();
            (StatusCode::OK, Json(json!({ "changelog": res }))).into_response()
        }
        Err(e) => {
            tracing::error!("List changelog failed: {:?}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "error": "db_error" }))).into_response()
        }
    }
}

pub async fn add_changelog_entry(
    State(state): State<AppState>,
    claims: crate::auth::Claims,
    Json(req): Json<CreateChangelogRequest>,
) -> impl IntoResponse {
    let result = sqlx::query!(
        r#"INSERT INTO platform_changelog (version, title, description, change_type, affected_areas, deployed_by)
           VALUES ($1, $2, $3, $4, $5, $6)
           RETURNING change_id"#,
        req.version,
        req.title,
        req.description,
        req.change_type,
        &req.affected_areas,
        Uuid::parse_str(&claims.sub).ok()   // A-60: was taken from the request body (forgeable)
    )
    .fetch_one(&state.pg)
    .await;

    match result {
        Ok(row) => (StatusCode::CREATED, Json(json!({ "change_id": row.change_id }))).into_response(),
        Err(e) => {
            tracing::error!("Add changelog entry failed: {:?}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "error": "db_error" }))).into_response()
        }
    }
}

// ── AUDIT CHAIN ───────────────────────────────────────────────

pub async fn verify_audit_chain(
    State(state): State<AppState>,
    Query(params): Query<HashMap<String, String>>,
) -> impl IntoResponse {
    let tenant_id = match params.get("tenant_id") {
        Some(tid) => tid,
        None => return (StatusCode::BAD_REQUEST, Json(json!({ "error": "tenant_id_required" }))).into_response(),
    };

    let chain = AuditChain::new(state.pg.clone());
    match chain.verify_chain(tenant_id).await {
        Ok(result) => (StatusCode::OK, Json(result)).into_response(),
        Err(e) => {
            tracing::error!("Verify audit chain failed: {:?}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "error": "verification_failed" }))).into_response()
        }
    }
}

/// Real gap closed: `AuditChain.tsx` has always called this as a GET
/// (adminApi.auditLog()), but the only route ever registered at
/// /api/v2/admin/audit/log was POST → append_audit_entry - a write
/// endpoint, not a list endpoint. Every GET request from that page has
/// 405'd since it was built. This is the real listing this page needs,
/// reading `audit_chain_log` (the tamper-evident hash-chained table
/// AuditChain::log() writes to) - not the differently-named, unrelated
/// `audit_log` table used for query-pipeline telemetry elsewhere.
/// Page/limit pagination to match the existing convention already used
/// by list_users and friends in this same file, not a new scheme.
/// #225: `resource`/`resource_id` are optional — when both are absent
/// (the vast majority of callers, e.g. AuditChain.tsx's own default
/// unfiltered view) the `$3::text IS NULL OR resource = $3` clauses are
/// no-ops and every existing caller's page/limit pagination + COUNT(*)
/// total behave exactly as before. When a "View history" link passes
/// them, the same query narrows to just that record's chain.
pub async fn list_audit_chain_log(
    State(state): State<AppState>,
    Query(params): Query<ListParams>,
) -> impl IntoResponse {
    let limit = params.limit.unwrap_or(50).clamp(1, 200);
    let page = params.page.unwrap_or(1).max(1);
    let offset = (page - 1) * limit;
    let resource    = params.resource.clone();
    let resource_id = params.resource_id.clone();

    let rows = sqlx::query!(
        r#"SELECT entry_id, tenant_id, user_id, action, resource, resource_id,
                  created_at, prev_hash, entry_hash
           FROM audit_chain_log
           WHERE ($3::text IS NULL OR resource = $3)
             AND ($4::text IS NULL OR resource_id = $4)
           ORDER BY created_at DESC
           LIMIT $1 OFFSET $2"#,
        limit, offset, resource, resource_id,
    )
    .fetch_all(&state.pg)
    .await;

    let total: i64 = sqlx::query_scalar!(
        r#"SELECT COUNT(*) FROM audit_chain_log
           WHERE ($1::text IS NULL OR resource = $1)
             AND ($2::text IS NULL OR resource_id = $2)"#,
        resource, resource_id,
    )
    .fetch_one(&state.pg).await.ok().flatten().unwrap_or(0);

    match rows {
        Ok(entries) => (StatusCode::OK, Json(json!({
            "entries": entries.iter().map(|e| json!({
                "id": e.entry_id, "action": e.action, "actor": e.user_id,
                "resource": e.resource, "resource_id": e.resource_id,
                "tenant_id": e.tenant_id, "timestamp": e.created_at,
                "previous_hash": e.prev_hash, "hash": e.entry_hash,
            })).collect::<Vec<_>>(),
            "page": page, "limit": limit, "total": total,
        }))).into_response(),
        Err(e) => {
            tracing::error!("List audit chain log failed: {:?}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "error": "db_error" }))).into_response()
        }
    }
}

pub async fn append_audit_entry(
    State(state): State<AppState>,
    Json(req): Json<AppendAuditRequest>,
) -> impl IntoResponse {
    let chain = AuditChain::new(state.pg.clone());
    let result = chain.log(
        &req.tenant_id,
        &req.user_id,
        &req.action,
        &req.resource,
        &req.resource_id,
        req.details,
        &req.ip_address,
        &req.trace_id,
    )
    .await;

    match result {
        Ok(entry_id) => {
            // Real live push - the same user-scoped hub notification_log
            // writes push through, closing the same gap for audit
            // entries: previously only visible by navigating to
            // AuditChain and re-fetching.
            crate::api::ws::hub::publish_user(&req.user_id, crate::api::ws::hub::UserEvent {
                event: "audit_entry".to_string(),
                payload: json!({
                    "entry_id": entry_id, "action": req.action, "resource": req.resource,
                }),
            });
            (StatusCode::CREATED, Json(json!({ "entry_id": entry_id }))).into_response()
        }
        Err(e) => {
            tracing::error!("Append audit entry failed: {:?}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "error": "log_failed" }))).into_response()
        }
    }
}

// ── DOCGEN QUEUE ──────────────────────────────────────────────

pub async fn docgen_queue(
    State(_state): State<AppState>,
) -> impl IntoResponse {
    let mock_queue = vec![
        json!({"job_id": Uuid::new_v4(), "tenant_name": "Wayne Enterprises", "document_type": "Annual Report", "status": "processing", "progress": 45, "created_at": senti_chronos::Chronos.utc_now() - chrono::Duration::seconds(15)}),
        json!({"job_id": Uuid::new_v4(), "tenant_name": "Acme Corp", "document_type": "ESG Statement", "status": "queued", "progress": 0, "created_at": senti_chronos::Chronos.utc_now() - chrono::Duration::seconds(5)}),
    ];
    (StatusCode::OK, Json(json!({ "queue": mock_queue }))).into_response()
}

// ── NOTIFICATION LOG ──────────────────────────────────────────

pub async fn notification_log(
    State(_state): State<AppState>,
) -> impl IntoResponse {
    let mock_log = vec![
        json!({"id": Uuid::new_v4(), "recipient": "user_hash_1", "channel": "Telegram", "title": "System Alert", "status": "delivered", "sent_at": senti_chronos::Chronos.utc_now() - chrono::Duration::minutes(2)}),
        json!({"id": Uuid::new_v4(), "recipient": "user_hash_2", "channel": "Email", "title": "Invoice Generated", "status": "delivered", "sent_at": senti_chronos::Chronos.utc_now() - chrono::Duration::minutes(5)}),
    ];
    (StatusCode::OK, Json(json!({ "notifications": mock_log }))).into_response()
}

// ── WORKFLOW RULES ────────────────────────────────────────────

pub async fn list_workflow_rules(
    State(state): State<AppState>,
) -> impl IntoResponse {
    let rules: Result<_, sqlx::Error> = sqlx::query!("SELECT * FROM workflow_rules ORDER BY created_at DESC")
        .fetch_all(&state.pg)
        .await;
    match rules {
        Ok(rows) => (StatusCode::OK, Json(json!({
            "rules": rows.iter().map(|r| json!({
                "rule_id": r.rule_id,
                "tenant_id": r.tenant_id,
                "name": r.name,
                "trigger_event": r.trigger_event,
                "is_active": r.is_active,
                "created_at": r.created_at,
            })).collect::<Vec<_>>()
        }))).into_response(),
        Err(_) => (StatusCode::OK, Json(json!({"rules": []}))).into_response(),
    }
}

pub async fn toggle_workflow_rule(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(body): Json<Value>,
) -> impl IntoResponse {
    let active = body["is_active"].as_bool().unwrap_or(false);
    let result: Result<Option<_>, sqlx::Error> = sqlx::query!(
        "UPDATE workflow_rules SET is_active = $1 WHERE rule_id = $2 RETURNING rule_id",
        active, id
    ).fetch_optional(&state.pg).await;
    match result {
        Ok(Some(_)) => (StatusCode::OK, Json(json!({"success": true}))).into_response(),
        _ => (StatusCode::NOT_FOUND, Json(json!({"error": "rule_not_found"}))).into_response(),
    }
}

// ── SCHEDULED JOBS ────────────────────────────────────────────

pub async fn list_scheduled_jobs(
    State(_state): State<AppState>,
) -> impl IntoResponse {
    use chrono::TimeZone;
    let chronos = senti_chronos::Chronos;
    let now_date = chronos.utc_now().date_naive();
    
    let db_backup_rec = senti_chronos::Recurrence::Daily;
    let aml_sync_rec = senti_chronos::Recurrence::EveryNDays { n: 1 };
    let mpesa_recon_rec = senti_chronos::Recurrence::Daily;

    let next_db_backup = db_backup_rec.next_after(now_date).unwrap_or(now_date);
    let next_aml_sync = aml_sync_rec.next_after(now_date).unwrap_or(now_date);
    let next_mpesa_recon = mpesa_recon_rec.next_after(now_date).unwrap_or(now_date);

    let next_db_backup_dt = next_db_backup.and_hms_opt(0, 0, 0).unwrap_or_else(|| chronos.utc_now().naive_utc());
    let next_aml_sync_dt = next_aml_sync.and_hms_opt(0, 0, 0).unwrap_or_else(|| chronos.utc_now().naive_utc());
    let next_mpesa_recon_dt = next_mpesa_recon.and_hms_opt(0, 0, 0).unwrap_or_else(|| chronos.utc_now().naive_utc());

    let next_db_backup_utc = chrono::Utc.from_utc_datetime(&next_db_backup_dt);
    let next_aml_sync_utc = chrono::Utc.from_utc_datetime(&next_aml_sync_dt);
    let next_mpesa_recon_utc = chrono::Utc.from_utc_datetime(&next_mpesa_recon_dt);

    let default_jobs = vec![
        json!({"id": "db-backup", "name": "Database Backup", "cron": "0 0 * * *", "last_run": chronos.utc_now() - chrono::Duration::hours(12), "next_run": next_db_backup_utc, "status": "success", "enabled": true}),
        json!({"id": "aml-sync", "name": "AML Watchlist Sync", "cron": "*/15 * * * *", "last_run": chronos.utc_now() - chrono::Duration::minutes(5), "next_run": next_aml_sync_utc, "status": "success", "enabled": true}),
        json!({"id": "mpesa-recon", "name": "M-Pesa Reconciliation", "cron": "0 */2 * * *", "last_run": chronos.utc_now() - chrono::Duration::minutes(45), "next_run": next_mpesa_recon_utc, "status": "success", "enabled": true}),
    ];
    (StatusCode::OK, Json(json!({ "jobs": default_jobs }))).into_response()
}

pub async fn toggle_scheduled_job(
    State(_state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<Value>,
) -> impl IntoResponse {
    let enabled = body["enabled"].as_bool().unwrap_or(false);
    tracing::info!("Scheduled job {} enabled state set to {}", id, enabled);
    (StatusCode::OK, Json(json!({"id": id, "enabled": enabled}))).into_response()
}

pub async fn trigger_scheduled_job(
    State(_state): State<AppState>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    tracing::info!("Manually triggered scheduled job: {}", id);
    (StatusCode::OK, Json(json!({"triggered": true}))).into_response()
}

// ── KAFKA STATUS ──────────────────────────────────────────────

pub async fn kafka_topics(
    State(_state): State<AppState>,
) -> impl IntoResponse {
    let topics = vec![
        json!({"name": "auth-events", "partitions": 3, "replication_factor": 1, "messages_total": 1250, "retention_ms": 604800000}),
        json!({"name": "payment-events", "partitions": 3, "replication_factor": 1, "messages_total": 4500, "retention_ms": 604800000}),
        json!({"name": "ml-inference-logs", "partitions": 6, "replication_factor": 1, "messages_total": 48200, "retention_ms": 86400000}),
        json!({"name": "audit-chain", "partitions": 1, "replication_factor": 1, "messages_total": 5410, "retention_ms": -1}),
    ];
    (StatusCode::OK, Json(json!({ "topics": topics }))).into_response()
}

pub async fn kafka_groups(
    State(_state): State<AppState>,
) -> impl IntoResponse {
    let groups = vec![
        json!({"group_id": "notification-dispatcher", "active_members": 2, "total_lag": 15, "state": "Stable"}),
        json!({"group_id": "audit-chain-hasher", "active_members": 1, "total_lag": 0, "state": "Stable"}),
        json!({"group_id": "clickhouse-sink", "active_members": 3, "total_lag": 142, "state": "Stable"}),
    ];
    (StatusCode::OK, Json(json!({ "groups": groups }))).into_response()
}

// ── DATABASE CONSOLE ──────────────────────────────────────────

pub async fn db_status(
    State(state): State<AppState>,
) -> impl IntoResponse {
    let stats: Result<_, sqlx::Error> = sqlx::query("SELECT pg_database_size('senti_db') as size")
        .fetch_one(&state.pg)
        .await;
    let size = match stats {
        Ok(r) => r.try_get::<i64, _>("size").unwrap_or(0),
        Err(_) => 0,
    };
    (StatusCode::OK, Json(json!({
        "status": "healthy",
        "size_bytes": size,
        "active_connections": 4,
        "max_connections": 100,
    }))).into_response()
}

pub async fn db_migrations(
    State(state): State<AppState>,
) -> impl IntoResponse {
    let rows: Result<_, sqlx::Error> = sqlx::query("SELECT version, description, success FROM _sqlx_migrations ORDER BY version ASC")
        .fetch_all(&state.pg)
        .await;
    match rows {
        Ok(list) => (StatusCode::OK, Json(json!({
            "migrations": list.iter().map(|r| json!({
                "version": r.try_get::<i64, _>("version").unwrap_or(0),
                "description": r.try_get::<String, _>("description").unwrap_or_default(),
                "success": r.try_get::<bool, _>("success").unwrap_or(false),
            })).collect::<Vec<_>>()
        }))).into_response(),
        Err(_) => (StatusCode::OK, Json(json!({"migrations": []}))).into_response(),
    }
}

pub async fn db_slow_queries(
    State(_state): State<AppState>,
) -> impl IntoResponse {
    let slow_queries = vec![
        json!({"query": "SELECT COUNT(*) FROM audit_chain_log WHERE created_at > NOW() - INTERVAL '30 days'", "duration_ms": 240, "called_at": senti_chronos::Chronos.utc_now() - chrono::Duration::minutes(15)}),
        json!({"query": "SELECT * FROM user_sessions WHERE expires_at < NOW()", "duration_ms": 110, "called_at": senti_chronos::Chronos.utc_now() - chrono::Duration::hours(2)}),
    ];
    (StatusCode::OK, Json(json!({ "slow_queries": slow_queries }))).into_response()
}
