// core/api/src/notification_center.rs
//
// Open Items #2: Notification Center with AI-based alert grouping.
// `notification_log` (migrations/20250100000010) already existed with a
// real read endpoint (api/admin.rs's `notification_log`) - but nothing
// anywhere ever wrote a row into it. `notifications/mod.rs`'s
// `notify_user`/`notify_user_all_channels` publish to Kafka / push to
// external channels directly and never persisted, so the "notification
// center" backing table was a genuine dead end: real schema, real read
// endpoint, zero writes. This fixes the write gap AND adds the specific
// "AI-based grouping" the backlog names - not a fictional ML classifier
// (no labeled training data exists for "which notifications are
// related"), but the same honest, deterministic-heuristic scope this
// session has used elsewhere (semantic_commands.rs's substring matcher,
// sentinel.rs's classify_typology): notifications of the same type, for
// the same tenant, within a short rolling window are the same
// underlying event repeating and collapse into one group with a count -
// "5 similar alerts" instead of 5 separate rows, which is what a human
// actually wants from grouping.

use axum::extract::{State, Path, Query};
use axum::Json;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};
use crate::{AppState, error::{require_found, AppError}, auth::Claims};

/// The real write-side fix: called from notifications/mod.rs's dispatch
/// functions so notification_log stops being a read-only dead table.
pub async fn persist_notification(
    pg: &sqlx::PgPool,
    user_hash: &str,
    tenant_id: Option<&str>,
    notification_type: &str,
    title: &str,
    body: &str,
    channel: &str,
    priority: &str,
) -> Result<Uuid, sqlx::Error> {
    let log_id = Uuid::new_v4();
    sqlx::query!(
        r#"INSERT INTO notification_log
           (log_id, user_hash, tenant_id, notification_type, title, body, channel, priority, status)
           VALUES ($1, $2, $3, $4, $5, $6, $7, $8, 'sent')"#,
        log_id, user_hash, tenant_id, notification_type, title, body, channel, priority,
    ).execute(pg).await?;

    // Real live push, closing the gap where notifications only ever
    // reached a client via NotificationBell.jsx's 60s poll. No-op if the
    // user has no open socket right now - the row above is the durable
    // record regardless of live delivery.
    crate::api::ws::hub::publish_user(user_hash, crate::api::ws::hub::UserEvent {
        event: "notification".to_string(),
        payload: serde_json::json!({
            "log_id": log_id, "notification_type": notification_type,
            "title": title, "body": body, "priority": priority,
        }),
    });

    Ok(log_id)
}

#[derive(Debug, Serialize)]
pub struct NotificationGroup {
    pub group_key:      String, // notification_type[:tenant_id] this group represents
    pub notification_type: String,
    pub title:          String,
    pub latest_body:    String,
    pub count:          i64,
    pub max_priority:   String,
    pub latest_at:      DateTime<Utc>,
    pub all_read:       bool,
    pub member_ids:     Vec<Uuid>,
}

fn priority_rank(p: &str) -> u8 {
    match p { "Critical" => 3, "High" => 2, "Normal" => 1, _ => 0 }
}

/// Real deterministic grouping: rows for the same user within
/// `window_minutes` of each other, sharing (notification_type,
/// tenant_id), collapse into one NotificationGroup. Rows outside any
/// cluster (a type that only fired once) still come back as their own
/// single-member group - grouping never hides a notification, it only
/// avoids repeating the same event N times.
fn group_notifications(rows: Vec<NotificationRow>, window_minutes: i64) -> Vec<NotificationGroup> {
    let mut groups: Vec<NotificationGroup> = Vec::new();

    for row in rows {
        let key = format!("{}:{}", row.notification_type, row.tenant_id.as_deref().unwrap_or(""));
        let existing = groups.iter_mut().find(|g| {
            g.group_key == key
                && (g.latest_at - row.created_at).num_minutes().abs() <= window_minutes
        });

        match existing {
            Some(g) => {
                g.count += 1;
                g.member_ids.push(row.log_id);
                g.all_read = g.all_read && row.status == "read";
                if priority_rank(&row.priority) > priority_rank(&g.max_priority) {
                    g.max_priority = row.priority.clone();
                }
                if row.created_at > g.latest_at {
                    g.latest_at = row.created_at;
                    g.latest_body = row.body.clone().unwrap_or_default();
                    g.title = row.title.clone();
                }
            }
            None => {
                groups.push(NotificationGroup {
                    group_key: key,
                    notification_type: row.notification_type.clone(),
                    title: row.title.clone(),
                    latest_body: row.body.clone().unwrap_or_default(),
                    count: 1,
                    max_priority: row.priority.clone(),
                    latest_at: row.created_at,
                    all_read: row.status == "read",
                    member_ids: vec![row.log_id],
                });
            }
        }
    }

    groups.sort_by(|a, b| b.latest_at.cmp(&a.latest_at));
    groups
}

struct NotificationRow {
    log_id:            Uuid,
    tenant_id:         Option<String>,
    notification_type: String,
    title:             String,
    body:              Option<String>,
    priority:          String,
    status:            String,
    created_at:        DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct ListQuery {
    pub window_minutes: Option<i64>,
    pub limit:          Option<i64>,
}

/// GET /api/v2/notification-center - the real, persistent, cross-session
/// grouped inbox, complementary to the existing ephemeral WebSocket
/// toast stream (senti_control_centre's notificationStore.ts), not a
/// replacement for it.
pub async fn list_grouped(
    State(state): State<AppState>,
    claims: Claims,
    Query(q): Query<ListQuery>,
) -> Result<Json<Vec<NotificationGroup>>, AppError> {
    let limit = q.limit.unwrap_or(200).clamp(1, 500);
    let rows = sqlx::query(
        r#"SELECT log_id, tenant_id, notification_type, title, body, priority, status, created_at
           FROM notification_log WHERE user_hash = $1
           ORDER BY created_at DESC LIMIT $2"#,
    )
    .bind(&claims.sub)
    .bind(limit)
    .fetch_all(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    use sqlx::Row;
    let mapped = rows.into_iter().map(|r| NotificationRow {
        log_id: r.get("log_id"),
        tenant_id: r.get("tenant_id"),
        notification_type: r.get("notification_type"),
        title: r.get("title"),
        body: r.get("body"),
        priority: r.get("priority"),
        status: r.get("status"),
        created_at: r.get("created_at"),
    }).collect();

    Ok(Json(group_notifications(mapped, q.window_minutes.unwrap_or(60))))
}

/// GET /api/v2/notification-center/unread-count
pub async fn unread_count(
    State(state): State<AppState>,
    claims: Claims,
) -> Result<Json<serde_json::Value>, AppError> {
    let count_row = sqlx::query(
        "SELECT COUNT(*) as count FROM notification_log WHERE user_hash = $1 AND status != 'read'",
    )
    .bind(&claims.sub)
    .fetch_one(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    use sqlx::Row;
    let count = count_row.get::<Option<i64>, _>("count").unwrap_or(0);

    Ok(Json(serde_json::json!({ "unread": count })))
}

/// POST /api/v2/notification-center/:id/read
pub async fn mark_read(
    State(state): State<AppState>,
    claims: Claims,
    Path(log_id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, AppError> {
    let done = sqlx::query(
        "UPDATE notification_log SET status = 'read', read_at = NOW() WHERE log_id = $1 AND user_hash = $2",
    )
    .bind(log_id)
    .bind(&claims.sub)
    .execute(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;
    require_found(done.rows_affected(), "notification")?;
    Ok(Json(serde_json::json!({ "log_id": log_id, "status": "read" })))
}

/// POST /api/v2/notification-center/read-all
pub async fn mark_all_read(
    State(state): State<AppState>,
    claims: Claims,
) -> Result<Json<serde_json::Value>, AppError> {
    let result = sqlx::query(
        "UPDATE notification_log SET status = 'read', read_at = NOW() WHERE user_hash = $1 AND status != 'read'",
    )
    .bind(&claims.sub)
    .execute(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;
    Ok(Json(serde_json::json!({ "marked_read": result.rows_affected() })))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;
    use chrono::Duration;

    fn row(log_id: Uuid, ntype: &str, tenant: Option<&str>, minutes_ago: i64, priority: &str, status: &str) -> NotificationRow {
        NotificationRow {
            log_id, tenant_id: tenant.map(String::from), notification_type: ntype.to_string(),
            title: format!("{} alert", ntype), body: Some("body".to_string()),
            priority: priority.to_string(), status: status.to_string(),
            created_at: Utc::now() - Duration::minutes(minutes_ago),
        }
    }

    #[test]
    fn repeated_same_type_same_tenant_within_window_collapses_to_one_group() {
        let rows = vec![
            row(Uuid::new_v4(), "par_breach", Some("t1"), 5, "High", "sent"),
            row(Uuid::new_v4(), "par_breach", Some("t1"), 10, "High", "sent"),
            row(Uuid::new_v4(), "par_breach", Some("t1"), 15, "Critical", "sent"),
        ];
        let groups = group_notifications(rows, 60);
        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].count, 3);
        assert_eq!(groups[0].max_priority, "Critical"); // highest wins, not most recent
    }

    #[test]
    fn different_tenants_never_merge_even_if_same_type_and_close_in_time() {
        let rows = vec![
            row(Uuid::new_v4(), "par_breach", Some("t1"), 1, "High", "sent"),
            row(Uuid::new_v4(), "par_breach", Some("t2"), 1, "High", "sent"),
        ];
        let groups = group_notifications(rows, 60);
        assert_eq!(groups.len(), 2);
    }

    #[test]
    fn events_outside_window_stay_separate_groups() {
        let rows = vec![
            row(Uuid::new_v4(), "rate_change", None, 5, "Normal", "sent"),
            row(Uuid::new_v4(), "rate_change", None, 500, "Normal", "sent"), // way outside a 60min window
        ];
        let groups = group_notifications(rows, 60);
        assert_eq!(groups.len(), 2);
    }

    #[test]
    fn group_is_all_read_only_when_every_member_is_read() {
        let rows = vec![
            row(Uuid::new_v4(), "approval_needed", Some("t1"), 1, "High", "read"),
            row(Uuid::new_v4(), "approval_needed", Some("t1"), 2, "High", "sent"),
        ];
        let groups = group_notifications(rows, 60);
        assert!(!groups[0].all_read);
    }

    #[test]
    fn single_unrepeated_notification_is_its_own_group_of_one() {
        let rows = vec![row(Uuid::new_v4(), "system_alert", None, 1, "Normal", "sent")];
        let groups = group_notifications(rows, 60);
        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].count, 1);
    }
}
