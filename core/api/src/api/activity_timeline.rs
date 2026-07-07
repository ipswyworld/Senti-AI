// core/api/src/api/activity_timeline.rs

use axum::{extract::{Path, Query, State}, http::StatusCode, response::IntoResponse, Json};
use serde_json::json;
use uuid::Uuid;
use crate::AppState;

pub async fn get_timeline(
    State(state): State<AppState>,
    Query(params): Query<std::collections::HashMap<String,String>>,
) -> impl IntoResponse {
    let db = &state.pg;
    let object_type = params.get("object_type").cloned().unwrap_or_default();
    let object_id   = params.get("object_id").cloned().unwrap_or_default();

    let rows = sqlx::query!(
        r#"SELECT event_type, actor_name, description, created_at FROM activity_timeline WHERE object_type = $1 AND object_id = $2
           ORDER BY created_at DESC LIMIT 100"#,
        object_type, object_id,
    ).fetch_all(db).await.unwrap_or_default();

    (StatusCode::OK, Json(json!({
        "timeline": rows.iter().map(|e| json!({
            "event_type": e.event_type, "actor_name": e.actor_name,
            "description": e.description, "created_at": e.created_at,
        })).collect::<Vec<_>>()
    }))).into_response()
}

/// Called internally throughout the platform whenever something notable happens.
/// e.g. record_activity(&db, "tenant", &tenant_id, "status_changed", Some(actor_id), "Suspended by admin").await
pub async fn record_activity(
    db: &sqlx::PgPool,
    object_type: &str,
    object_id:   &str,
    event_type:  &str,
    actor_id:    Option<Uuid>,
    actor_name:  &str,
    description: &str,
) {
    sqlx::query!(
        r#"INSERT INTO activity_timeline (object_type, object_id, event_type, actor_id, actor_name, description)
           VALUES ($1,$2,$3,$4,$5,$6)"#,
        object_type, object_id, event_type, actor_id, actor_name, description,
    ).execute(db).await.ok();
}
