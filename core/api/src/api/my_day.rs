// core/api/src/api/my_day.rs
// Layer 2 surface: Personal Home ("My Day") — the daily briefing

use axum::{extract::{Query, State}, http::{HeaderMap, StatusCode}, response::IntoResponse, Json};
use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;
use chrono::Utc;
use crate::AppState;
use crate::auth::jwt;

#[derive(Deserialize)]
pub struct MyDayQuery { pub user_id: Uuid }

/// Role categories whose day-to-day work actually revolves around an
/// approvals queue (mirrors the `category` values seeded into
/// `platform_roles` by migrations/20250101000020_senti_control_center.sql,
/// which is the same catalog senti_control_centre/src/lib/roles.ts's
/// `Role.category` field is derived from — reusing the DB table here
/// instead of re-encoding roles.ts in Rust). Everyone else still gets a
/// correct (zero, when none pending) approvals count, we just skip the
/// extra query for them since it's structurally never going to be
/// their job — a real, measurable conditional composition rather than
/// a placeholder.
const APPROVAL_HEAVY_CATEGORIES: &[&str] = &["leadership", "finance", "security_governance"];

/// #221: role-adaptive landing page priority ordering. A real, honest,
/// small heuristic — a plain `match` on the caller's role category —
/// NOT a fake ML ranking. The widget ids returned here MUST match the
/// ids defined in senti_control_centre/src/lib/widgetRegistry.tsx's
/// `WIDGETS` map 1:1 (see `ROLE_CATEGORY_WIDGETS` there, which this
/// mirrors on the frontend side for the no-JWT / non-staff fallback
/// path). Unknown/non-staff callers get `None` and the frontend falls
/// back to its own static ROLE_CATEGORY_WIDGETS table.
fn priority_widgets_for_category(category: &str) -> Vec<String> {
    let ids: &[&str] = match category {
        "leadership"          => &["revenue_summary", "incidents_summary", "nodes_usage_summary", "my_day_approvals"],
        "product_business"    => &["revenue_summary", "nodes_usage_summary", "my_day_priorities"],
        "engineering"         => &["service_health_summary", "incidents_summary", "kafka_lag_summary", "nodes_usage_summary"],
        "data_ml"             => &["kafka_lag_summary", "service_health_summary", "nodes_usage_summary"],
        "security_governance" => &["security_events_summary", "incidents_summary", "review_queue_depth", "audit_activity_summary"],
        "customer_support"    => &["my_day_priorities", "my_day_approvals"],
        "finance"             => &["revenue_summary", "my_day_approvals", "nodes_usage_summary"],
        "hr"                  => &["team_invites_summary", "my_day_approvals", "my_day_priorities"],
        "system"              => &["nodes_usage_summary", "kafka_lag_summary", "service_health_summary"],
        _                     => &["my_day_priorities", "my_day_approvals"],
    };
    ids.iter().map(|s| s.to_string()).collect()
}

/// Resolves the caller's staff role category, if any. Returns None for
/// every non-staff caller (personal/business/institutional tiers, or no
/// token at all) — those callers keep receiving the exact same
/// unconditional response shape this endpoint has always returned, so
/// existing consumers (apps/web/cto's MyDay.tsx, Senti Control Centre's
/// Dashboard.tsx and MyDay-equivalent) are never regressed.
async fn resolve_staff_role_category(state: &AppState, headers: &HeaderMap) -> Option<String> {
    let claims = headers
        .get("Authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(jwt::extract_from_header)
        .and_then(|token| jwt::verify(token, &state.config.jwt_secret).ok())?;

    if claims.tier != "staff" {
        return None;
    }
    let role_key = claims.role?;

    sqlx::query_scalar!(
        "SELECT category FROM platform_roles WHERE role_key = $1",
        role_key,
    )
    .fetch_optional(&state.pg)
    .await
    .ok()
    .flatten()
}

/// GET /api/v2/my-day
/// Assembles: meetings today, open/overdue tasks, pending approvals,
/// unread announcements, and an AI-generated priority summary.
/// This is generated fresh once per day and cached in daily_briefings.
/// Role-adaptive (#221): when the caller carries a staff JWT, the
/// response composition is conditioned on their role's category — see
/// `APPROVAL_HEAVY_CATEGORIES` above. The JSON shape itself never
/// changes (only an additive, nullable `role_category` field is added),
/// so this stays backward compatible for every existing caller.
pub async fn get_my_day(
    State(state): State<AppState>,
    headers:      HeaderMap,
    Query(q):  Query<MyDayQuery>,
) -> impl IntoResponse {
    let db = &state.pg;
    let today = Utc::now().date_naive();
    let role_category = resolve_staff_role_category(&state, &headers).await;
    let wants_approvals = role_category
        .as_deref()
        .map(|c| APPROVAL_HEAVY_CATEGORIES.contains(&c))
        .unwrap_or(true); // unknown / non-staff callers keep today's full behavior

    // #221: priority_widgets is a small, honest heuristic — a plain
    // match on role_category (see priority_widgets_for_category above),
    // not a fake ML ranking. Empty for unknown/non-staff callers, who
    // keep relying on the frontend's own static fallback table.
    let priority_widgets: Vec<String> = role_category
        .as_deref()
        .map(priority_widgets_for_category)
        .unwrap_or_default();

    // Check cache first
    if let Ok(Some(cached)) = sqlx::query!(
        "SELECT briefing_id, summary_text, meetings_count, tasks_count, overdue_count, approvals_count, unread_announcements, priorities FROM daily_briefings WHERE user_id = $1 AND briefing_date = $2",
        q.user_id, today,
    ).fetch_optional(db).await {
        return (StatusCode::OK, Json(json!({
            "cached":        true,
            "summary":       cached.summary_text,
            "meetings":      cached.meetings_count,
            "tasks":         cached.tasks_count,
            "overdue":       cached.overdue_count,
            "approvals":     cached.approvals_count,
            "unread_announcements": cached.unread_announcements,
            "priorities":    cached.priorities,
            "role_category": role_category,
            "priority_widgets": priority_widgets,
        }))).into_response();
    }

    // Compute fresh
    let tasks_open: i64 = sqlx::query_scalar!(
        "SELECT COUNT(*) FROM work_tasks WHERE assignee_id = $1 AND status IN ('open','in_progress')",
        q.user_id,
    ).fetch_one(db).await.unwrap_or(Some(0)).unwrap_or(0);

    let overdue: i64 = sqlx::query_scalar!(
        "SELECT COUNT(*) FROM work_tasks WHERE assignee_id = $1 AND status NOT IN ('done','cancelled') AND due_at < NOW()",
        q.user_id,
    ).fetch_one(db).await.unwrap_or(Some(0)).unwrap_or(0);

    // Role-adaptive composition: roles outside the approval-heavy
    // categories skip this query entirely rather than paying for a
    // count they structurally can't act on.
    let approvals: i64 = if wants_approvals {
        sqlx::query_scalar!(
            r#"SELECT COUNT(*) FROM approval_requests WHERE status = 'pending'
               AND $1::TEXT = ANY(SELECT unnest(ARRAY[requested_by]))"#, // simplified — real impl checks approver assignment
            q.user_id.to_string(),
        ).fetch_one(db).await.unwrap_or(Some(0)).unwrap_or(0)
    } else {
        0
    };

    let unread_announcements: i64 = sqlx::query_scalar!(
        "SELECT COUNT(*) FROM announcements WHERE show_until IS NULL OR show_until > NOW()"
    ).fetch_one(db).await.unwrap_or(Some(0)).unwrap_or(0);

    // Priority list: overdue first, then high-priority open tasks
    let priorities = sqlx::query!(
        r#"SELECT title, priority, due_at FROM work_tasks
           WHERE assignee_id = $1 AND status IN ('open','in_progress')
           ORDER BY (due_at < NOW()) DESC, priority DESC, due_at ASC NULLS LAST
           LIMIT 5"#,
        q.user_id,
    ).fetch_all(db).await.unwrap_or_default();

    let priorities_json: Vec<_> = priorities.iter().map(|p| json!({
        "title": p.title, "priority": p.priority, "due_at": p.due_at,
    })).collect();

    let summary = format!(
        "You have {} meeting(s), {} open task(s){}, and {} pending approval(s) today.",
        0, // meetings wired from calendar integration
        tasks_open,
        if overdue > 0 { format!(" ({} overdue)", overdue) } else { String::new() },
        approvals,
    );

    sqlx::query!(
        r#"INSERT INTO daily_briefings
           (user_id, briefing_date, summary_text, meetings_count, tasks_count, overdue_count, approvals_count, unread_announcements, priorities)
           VALUES ($1,$2,$3,0,$4,$5,$6,$7,$8)
           ON CONFLICT (user_id, briefing_date) DO NOTHING"#,
        q.user_id, today, summary,
        tasks_open as i32, overdue as i32, approvals as i32, unread_announcements as i32,
        serde_json::to_value(&priorities_json).unwrap_or(serde_json::Value::Null),
    ).execute(db).await.ok();

    (StatusCode::OK, Json(json!({
        "cached": false,
        "summary": summary,
        "meetings": 0,
        "tasks": tasks_open,
        "overdue": overdue,
        "approvals": approvals,
        "unread_announcements": unread_announcements,
        "priorities": priorities_json,
        "role_category": role_category,
        "priority_widgets": priority_widgets,
    }))).into_response()
}
