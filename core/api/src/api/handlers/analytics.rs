// core/api/src/api/handlers/analytics.rs
//
// Phase 2 (infra roadmap): real Product/Usage/Feature/Tenant Analytics ingestion -
// previously MISSING entirely per the capability audit ("No Mixpanel/Amplitude/PostHog/
// Segment integration or custom trackEvent() call found anywhere in any frontend").
//
// Deliberately reuses the existing Kafka event-bus + audit-sink-consumer pattern
// (kafka/topics.rs's PRODUCT_EVENTS, kafka/consumer.rs's SINK_TOPICS) rather than building a
// second, parallel ingestion pipeline or a bespoke analytics table - every event tracked
// here lands in the same real, durable kafka_event_log table every other real event type
// already uses, queryable the same way.
//
// Public (no auth required) deliberately: page-view/feature-usage events fire from the
// client on every interaction, including pre-login screens (e.g. the landing page, the
// login form itself) - requiring auth would silently drop exactly the events most useful
// for understanding drop-off before someone's even signed in. `user_hash`/`tenant_id` are
// included when a real session exists (Option<AuthUser> - axum's blanket Option<T>
// extractor impl turns an auth failure into `None` rather than rejecting the request), and
// left null otherwise - an honest "we don't know who this was" rather than a fabricated
// identity.

use axum::{Json, extract::State};
use serde::{Deserialize, Serialize};
use crate::AppState;
use crate::auth::extractor::AuthUser;
use crate::kafka::topics;

#[derive(Debug, Deserialize)]
pub struct TrackEventRequest {
    /// e.g. "page_view", "feature_used", "search_performed" - free-form but expected to
    /// follow a verb_noun convention client-side, same discipline as the existing
    /// AUTH_EVENTS/SAFETY_EVENTS event-name conventions.
    pub event:      String,
    /// App/surface emitting the event - "control_centre" | "personal" | "business" |
    /// "institutional" | "mobile_business" etc. Required (not inferred) since one backend
    /// serves several real frontends and there's no reliable server-side way to tell them
    /// apart from the request alone (they all hit the same /api/v2/* routes).
    pub app:        String,
    #[serde(default)]
    pub properties: serde_json::Value,
}

#[derive(Debug, Serialize)]
struct ProductEvent {
    event:      String,
    app:        String,
    properties: serde_json::Value,
    user_hash:  Option<String>,
    tenant_id:  Option<String>,
    occurred_at: chrono::DateTime<chrono::Utc>,
}

pub async fn track(
    State(state): State<AppState>,
    auth:         Option<AuthUser>,
    Json(req):    Json<TrackEventRequest>,
) -> Json<serde_json::Value> {
    let (user_hash, tenant_id) = match &auth {
        Some(a) => (Some(a.user_hash.clone()), a.tenant_id.clone()),
        None => (None, None),
    };

    let event = ProductEvent {
        event:       req.event.clone(),
        app:         req.app,
        properties:  req.properties,
        user_hash,
        tenant_id,
        occurred_at: chrono::Utc::now(),
    };

    // Fire-and-forget, same as every other event type on this bus - analytics must never
    // block or fail the caller's real request.
    state.kafka.publish(topics::PRODUCT_EVENTS, &req.event, &event).await;

    Json(serde_json::json!({ "tracked": true }))
}

// ── USAGE AGGREGATION (real gap #326) ────────────────────────────
//
// `track()` above has always had a write path into `kafka_event_log`
// (topic senti.product.events, consumed by kafka/consumer.rs's SINK_TOPICS
// loop) but nothing anywhere ever read those events back out — grep
// confirmed zero GET handlers over PRODUCT_EVENTS before this. Tenant
// usage/feature-adoption numbers were being captured and then never
// surfaced. This is a real aggregation query over the actual captured
// events, not a new tracking mechanism.

#[derive(Debug, Serialize)]
pub struct FeatureUsageStat {
    pub event: String,
    pub app:   String,
    pub count: i64,
}

#[derive(Debug, Serialize)]
pub struct DailyUsagePoint {
    pub day:   chrono::NaiveDate,
    pub count: i64,
}

#[derive(Debug, Serialize)]
pub struct UsageSummary {
    pub window_days:     i32,
    pub total_events:     i64,
    pub distinct_users:   i64,
    pub top_features:     Vec<FeatureUsageStat>,
    pub daily_trend:      Vec<DailyUsagePoint>,
}

/// GET /api/v2/analytics/usage?days=30 — tenant-scoped real usage rollup
/// over kafka_event_log's PRODUCT_EVENTS payloads. Business/Institutional
/// only (tenant_id required) - Personal tier has no tenant-level usage
/// concept to aggregate.
pub async fn usage_summary(
    State(state): State<AppState>,
    auth: AuthUser,
    axum::extract::Query(params): axum::extract::Query<std::collections::HashMap<String, String>>,
) -> Result<Json<UsageSummary>, crate::error::AppError> {
    let tenant_id = auth.tenant_id.clone()
        .ok_or_else(|| crate::error::AppError::Validation("Usage analytics requires a tenant context".to_string()))?;
    let days: i32 = params.get("days").and_then(|v| v.parse().ok()).unwrap_or(30).clamp(1, 365);

    let totals = sqlx::query!(
        r#"SELECT COUNT(*) as "total?", COUNT(DISTINCT payload->>'user_hash') as "users?"
           FROM kafka_event_log
           WHERE topic = $1
             AND payload->>'tenant_id' = $2
             AND consumed_at > NOW() - ($3 || ' days')::INTERVAL"#,
        topics::PRODUCT_EVENTS, tenant_id, days.to_string(),
    ).fetch_one(&state.pg).await
     .map_err(|e: sqlx::Error| crate::error::AppError::Internal(e.to_string()))?;

    let top_features = sqlx::query!(
        r#"SELECT payload->>'event' as "event!", payload->>'app' as "app!", COUNT(*) as "count!"
           FROM kafka_event_log
           WHERE topic = $1
             AND payload->>'tenant_id' = $2
             AND consumed_at > NOW() - ($3 || ' days')::INTERVAL
           GROUP BY payload->>'event', payload->>'app'
           ORDER BY "count!" DESC LIMIT 15"#,
        topics::PRODUCT_EVENTS, tenant_id, days.to_string(),
    ).fetch_all(&state.pg).await
     .map_err(|e: sqlx::Error| crate::error::AppError::Internal(e.to_string()))?;

    let daily = sqlx::query!(
        r#"SELECT consumed_at::date as "day!", COUNT(*) as "count!"
           FROM kafka_event_log
           WHERE topic = $1
             AND payload->>'tenant_id' = $2
             AND consumed_at > NOW() - ($3 || ' days')::INTERVAL
           GROUP BY consumed_at::date ORDER BY "day!" ASC"#,
        topics::PRODUCT_EVENTS, tenant_id, days.to_string(),
    ).fetch_all(&state.pg).await
     .map_err(|e: sqlx::Error| crate::error::AppError::Internal(e.to_string()))?;

    Ok(Json(UsageSummary {
        window_days:   days,
        total_events:  totals.total.unwrap_or(0),
        distinct_users: totals.users.unwrap_or(0),
        top_features:  top_features.into_iter().map(|r| FeatureUsageStat { event: r.event, app: r.app, count: r.count }).collect(),
        daily_trend:   daily.into_iter().map(|r| DailyUsagePoint { day: r.day, count: r.count }).collect(),
    }))
}
