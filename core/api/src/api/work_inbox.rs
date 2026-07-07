// core/api/src/api/work_inbox.rs
// Layer: Work Inbox — one unified action-required feed

use axum::{extract::{Path, Query, State}, http::StatusCode, response::IntoResponse, Json};
use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;
use crate::AppState;

#[derive(Deserialize)]
pub struct InboxQuery { pub user_id: Uuid }

/// GET /api/v2/work-inbox
pub async fn get_inbox(
    State(state): State<AppState>,
    Query(q):  Query<InboxQuery>,
) -> impl IntoResponse {
    let db = &state.pg;
    let items = sqlx::query!(
        r#"SELECT item_id, item_type, title, summary, priority, action_url, created_at FROM work_inbox_items WHERE user_id = $1 AND status = 'pending'
           ORDER BY (priority = 'urgent') DESC, (priority = 'high') DESC, created_at DESC"#,
        q.user_id,
    ).fetch_all(db).await.unwrap_or_default();

    (StatusCode::OK, Json(json!({
        "items": items.iter().map(|i| json!({
            "item_id": i.item_id, "item_type": i.item_type, "title": i.title,
            "summary": i.summary, "priority": i.priority,
            "action_url": i.action_url, "created_at": i.created_at,
        })).collect::<Vec<_>>(),
        "total": items.len(),
    }))).into_response()
}

/// POST /api/v2/work-inbox/:id/action
pub async fn action_inbox_item(
    State(state): State<AppState>,
    Path(item_id): Path<Uuid>,
) -> impl IntoResponse {
    let db = &state.pg;
    sqlx::query!(
        "UPDATE work_inbox_items SET status = 'actioned', actioned_at = NOW() WHERE item_id = $1",
        item_id,
    ).execute(db).await.ok();
    (StatusCode::OK, Json(json!({"actioned": true}))).into_response()
}

/// POST /api/v2/work-inbox/:id/dismiss
pub async fn dismiss_inbox_item(
    State(state): State<AppState>,
    Path(item_id): Path<Uuid>,
) -> impl IntoResponse {
    let db = &state.pg;
    sqlx::query!(
        "UPDATE work_inbox_items SET status = 'dismissed', actioned_at = NOW() WHERE item_id = $1",
        item_id,
    ).execute(db).await.ok();
    (StatusCode::OK, Json(json!({"dismissed": true}))).into_response()
}
