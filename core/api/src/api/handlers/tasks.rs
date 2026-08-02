use axum::{Json, extract::{State, Path}}; // touched to invalidate cache
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};
use crate::{AppState, error::AppError};
use crate::auth::extractor::AuthUser;
use senti_core::self_model::meta_state::UserTier;

#[derive(Debug, Serialize, Clone)]
pub struct TaskResponse {
    pub task_id:      Uuid,
    pub task_type:    String,
    pub status:       String,
    pub priority:     i32,
    pub payload:      serde_json::Value,
    pub result:       Option<serde_json::Value>,
    pub requires_role:String,
    pub expires_at:   DateTime<Utc>,
    pub created_at:   DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct ApproveTaskRequest {
    pub note: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct RejectTaskRequest {
    pub reason: String,
}

pub async fn list_tasks(
    State(state): State<AppState>,
    auth:         AuthUser,
) -> Result<Json<Vec<TaskResponse>>, AppError> {
    // Institutional: see tenant tasks. Personal/Business: own tasks only.
    let tasks = match auth.tier {
        UserTier::Institutional => {
            let tid = auth.tenant_id.as_deref().unwrap_or("");
            let rows = sqlx::query!(
                r#"SELECT task_id, task_type, status, priority, payload,
                          result, requires_role, expires_at, created_at
                   FROM tasks
                   WHERE (tenant_id = $1 OR user_hash = $2)
                     AND status = 'pending'
                     AND expires_at > NOW()
                   ORDER BY priority DESC, created_at ASC
                   LIMIT 50"#,
                tid, auth.user_hash,
            )
            .fetch_all(&state.pg)
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;

            rows.into_iter().map(|r| TaskResponse {
                task_id:      r.task_id,
                task_type:    r.task_type,
                status:       r.status,
                priority:     r.priority,
                payload:      r.payload,
                result:       r.result,
                requires_role:r.requires_role,
                expires_at:   r.expires_at,
                created_at:   r.created_at,
            }).collect::<Vec<TaskResponse>>()
        }
        _ => {
            let rows = sqlx::query!(
                r#"SELECT task_id, task_type, status, priority, payload,
                          result, requires_role, expires_at, created_at
                   FROM tasks
                   WHERE user_hash = $1 AND status = 'pending' AND expires_at > NOW()
                   ORDER BY priority DESC, created_at ASC
                   LIMIT 20"#,
                auth.user_hash,
            )
            .fetch_all(&state.pg)
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;

            rows.into_iter().map(|r| TaskResponse {
                task_id:      r.task_id,
                task_type:    r.task_type,
                status:       r.status,
                priority:     r.priority,
                payload:      r.payload,
                result:       r.result,
                requires_role:r.requires_role,
                expires_at:   r.expires_at,
                created_at:   r.created_at,
            }).collect::<Vec<TaskResponse>>()
        }
    };

    Ok(Json(tasks))
}

/// SECURITY FIX (real IDOR, found by audit): list_tasks correctly scopes
/// by tenant_id/user_hash, but this UPDATE had no such filter - any
/// business/institutional-tier user of ANY tenant could approve any
/// other tenant's pending task by guessing/enumerating task_id.
pub async fn approve_task(
    State(state): State<AppState>,
    auth:         AuthUser,
    Path(task_id):Path<Uuid>,
    Json(req):    Json<ApproveTaskRequest>,
) -> Result<Json<TaskResponse>, AppError> {
    // Only business/institutional users can approve
    if auth.tier == UserTier::Personal {
        return Err(AppError::Auth("Personal accounts cannot approve tasks.".to_string()));
    }

    let row = sqlx::query!(
        r#"UPDATE tasks
           SET status = 'approved',
               approved_by = $2,
               updated_at = NOW(),
               result = $3
           WHERE task_id = $1
             AND status = 'pending'
             AND expires_at > NOW()
             AND (tenant_id = $4 OR ($4::text IS NULL AND user_hash = $2))
           RETURNING task_id, task_type, status, priority, payload,
                     result, requires_role, expires_at, created_at"#,
        task_id,
        auth.user_hash,
        serde_json::json!({"approved_by": auth.user_hash, "note": req.note}),
        auth.tenant_id,
    )
    .fetch_optional(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?
    .ok_or_else(|| AppError::NotFound("Task not found or already completed".to_string()))?;

    tracing::info!(
        task    = %task_id,
        approver= %format!("{}...", &auth.user_hash[..8]),
        "Task approved"
    );

    Ok(Json(TaskResponse {
        task_id:       row.task_id,
        task_type:     row.task_type,
        status:        row.status,
        priority:      row.priority,
        payload:       row.payload,
        result:        row.result,
        requires_role: row.requires_role,
        expires_at:    row.expires_at,
        created_at:    row.created_at,
    }))
}

pub async fn reject_task(
    State(state): State<AppState>,
    auth:         AuthUser,
    Path(task_id):Path<Uuid>,
    Json(req):    Json<RejectTaskRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    if auth.tier == UserTier::Personal {
        return Err(AppError::Auth("Personal accounts cannot reject tasks.".to_string()));
    }

    let affected = sqlx::query!(
        r#"UPDATE tasks
           SET status = 'rejected',
               approved_by = $2,
               rejection_note = $3,
               updated_at = NOW()
           WHERE task_id = $1 AND status = 'pending'
             AND (tenant_id = $4 OR ($4::text IS NULL AND user_hash = $2))"#,
        task_id,
        auth.user_hash,
        req.reason,
        auth.tenant_id,
    )
    .execute(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?
    .rows_affected();

    if affected == 0 {
        return Err(AppError::NotFound("Task not found or already completed".to_string()));
    }

    tracing::info!(task = %task_id, "Task rejected: {}", req.reason);

    Ok(Json(serde_json::json!({
        "rejected":   true,
        "task_id":    task_id,
        "reason":     req.reason,
    })))
}
