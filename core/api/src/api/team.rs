// backend/src/api/team.rs
// Team management — work email + employee ID, role assignments, JIT

use axum::{extract::{Path, Query, State}, http::StatusCode, Json};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{collections::HashMap, sync::Arc};
use uuid::Uuid;
use crate::AppState;


#[derive(Deserialize)]
pub struct InviteMemberRequest {
    pub work_email:  String,
    pub first_name:  String,
    pub last_name:   String,
    pub department:  Option<String>,
    pub team:        Option<String>,
    pub job_title:   Option<String>,
    pub role_keys:   Vec<String>,
    pub invited_by:  String,
}

#[derive(Deserialize)]
pub struct AssignRoleRequest {
    pub role_key:       String,
    pub tenant_scope:   Option<String>,
    pub env_scope:      Option<String>,
    pub resource_scope: Option<String>,
    pub expires_at:     Option<String>,
    pub granted_by:     String,
}

#[derive(Deserialize)]
pub struct JITRequest {
    pub requester_id: String,
    pub role_key:     String,
    pub tenant_scope: Option<String>,
    pub env_scope:    Option<String>,
    pub reason:       String,
    pub duration_hrs: Option<i32>,
}

pub async fn invite_member(
    State(state): State<AppState>,
    Json(req):  Json<InviteMemberRequest>,
) -> impl axum::response::IntoResponse {
    let db = &state.pg;
    let user_id = Uuid::new_v4();

    // canOnboard enforcement (migration 20250101000042) — every role
    // requested for this NEW hire must be onboarding-capable. This is a
    // server-side gate independent of the frontend dropdown filter
    // (senti_control_centre's Team.tsx), so a non-onboarding role can't
    // be assigned at invite time even via a direct API call.
    if req.role_keys.is_empty() {
        return (StatusCode::BAD_REQUEST, Json(json!({"error": "at_least_one_role_key_required"}))).into_response();
    }
    let non_onboardable: Vec<String> = {
        let rows = sqlx::query!(
            "SELECT role_key FROM platform_roles WHERE role_key = ANY($1) AND can_onboard = FALSE",
            &req.role_keys,
        ).fetch_all(db).await.unwrap_or_default();
        rows.into_iter().map(|r| r.role_key).collect()
    };
    if !non_onboardable.is_empty() {
        return (StatusCode::FORBIDDEN, Json(json!({
            "error": "role_not_onboarding_capable",
            "roles": non_onboardable,
        }))).into_response();
    }

    let work_email = req.work_email.to_lowercase().trim().to_string();
    let first_name = req.first_name.trim().to_string();
    let last_name = req.last_name.trim().to_string();

    let result = sqlx::query!(
        r#"INSERT INTO team_members
           (user_id, work_email, first_name, last_name, department, team, job_title, invited_by, invited_at, status)
           VALUES ($1, $2, $3, $4, $5, $6, $7, $8, NOW(), 'active')
           RETURNING employee_id"#,
        user_id,
        work_email,
        first_name,
        last_name,
        req.department,
        req.team,
        req.job_title,
        Uuid::parse_str(&req.invited_by).ok(),
    )
    .fetch_one(db)
    .await;

    match result {
        Ok(row) => {
            // Assign initial roles — one batched lookup + one batched insert instead of two
            // queries per role_key in the invite payload.
            let granted_by = Uuid::parse_str(&req.invited_by).ok();
            let role_ids: Vec<Uuid> = sqlx::query!(
                "SELECT role_id FROM platform_roles WHERE role_key = ANY($1) AND is_active = TRUE",
                &req.role_keys as &[String],
            )
            .fetch_all(db)
            .await
            .unwrap_or_default()
            .into_iter()
            .map(|r| r.role_id)
            .collect();

            if !role_ids.is_empty() {
                let _ = sqlx::query!(
                    "INSERT INTO team_role_assignments (user_id, role_id, granted_by) \
                     SELECT $1, r, $3 FROM UNNEST($2::uuid[]) AS r \
                     ON CONFLICT DO NOTHING",
                    user_id, &role_ids as &[Uuid], granted_by,
                )
                .execute(db)
                .await;
            }

            (StatusCode::CREATED, Json(json!({
                "user_id":     user_id,
                "employee_id": row.employee_id,
                "work_email":  req.work_email,
                "message":     "Member invited. Invitation email will be sent.",
            }))).into_response()
        }
        Err(e) => {
            tracing::error!("Invite member failed: {:?}", e);
            (StatusCode::CONFLICT, Json(json!({"error": "email_already_exists_or_db_error"}))).into_response()
        }
    }
}

pub async fn list_members(
    State(state): State<AppState>,
    Query(params): Query<HashMap<String, String>>,
) -> impl axum::response::IntoResponse {
    let db = &state.pg;
    let status = params.get("status").map(|s| s.as_str()).unwrap_or("active");

    let rows = sqlx::query!(
        r#"SELECT tm.user_id, tm.employee_id, tm.work_email,
                  tm.first_name, tm.last_name, tm.display_name,
                  tm.department, tm.team, tm.job_title, tm.status,
                  tm.mfa_enabled, tm.last_login_at,
                  COALESCE(
                    JSON_AGG(
                      JSON_BUILD_OBJECT('role_key', pr.role_key, 'display_name', pr.display_name, 'category', pr.category)
                    ) FILTER (WHERE pr.role_id IS NOT NULL),
                    '[]'
                  ) AS roles
           FROM team_members tm
           LEFT JOIN team_role_assignments tra ON tra.user_id = tm.user_id AND tra.is_active = TRUE
           LEFT JOIN platform_roles pr ON pr.role_id = tra.role_id
           WHERE tm.status = $1
           GROUP BY tm.user_id
           ORDER BY tm.last_name, tm.first_name"#,
        status,
    )
    .fetch_all(db)
    .await;

    match rows {
        Ok(r) => (StatusCode::OK, Json(json!({
            "members": r.iter().map(|m| json!({
                "user_id":       m.user_id,
                "employee_id":   m.employee_id,
                "work_email":    m.work_email,
                "display_name":  m.display_name,
                "department":    m.department,
                "team":          m.team,
                "job_title":     m.job_title,
                "status":        m.status,
                "mfa_enabled":   m.mfa_enabled,
                "last_login_at": m.last_login_at,
                "roles":         m.roles,
            })).collect::<Vec<_>>(),
            "total": r.len(),
        }))).into_response(),
        Err(e) => {
            tracing::error!("{:?}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error":"db_error"}))).into_response()
        }
    }
}

pub async fn assign_role(
    State(state):  State<AppState>,
    Path(user_id): Path<Uuid>,
    Json(req):  Json<AssignRoleRequest>,
) -> impl axum::response::IntoResponse {
    let db = &state.pg;
    let role = sqlx::query!(
        "SELECT role_id, risk_level, requires_approval FROM platform_roles WHERE role_key = $1 AND is_active = TRUE",
        req.role_key,
    )
    .fetch_optional(db)
    .await
    .unwrap_or(None);

    let role = match role {
        Some(r) => r,
        None    => return (StatusCode::NOT_FOUND, Json(json!({"error":"role_not_found"}))).into_response(),
    };

    if role.requires_approval {
        return (StatusCode::FORBIDDEN, Json(json!({
            "error":   "approval_required",
            "message": "This role requires an approval request before assignment. Submit via /api/v2/team/jit-requests",
        }))).into_response();
    }

    let expires_at = req.expires_at
        .as_deref()
        .and_then(|s| chrono::DateTime::parse_from_rfc3339(s).ok())
        .map(|dt| dt.with_timezone(&chrono::Utc));

    let result = sqlx::query!(
        r#"INSERT INTO team_role_assignments
           (user_id, role_id, tenant_scope, env_scope, resource_scope, granted_by, expires_at)
           VALUES ($1, $2, $3, $4, $5, $6, $7::TIMESTAMPTZ)
           ON CONFLICT (user_id, role_id, tenant_scope, env_scope) DO UPDATE SET
               is_active   = TRUE,
               granted_by  = EXCLUDED.granted_by,
               expires_at  = EXCLUDED.expires_at
           RETURNING assignment_id"#,
         user_id, role.role_id,
         req.tenant_scope, req.env_scope, req.resource_scope,
         Uuid::parse_str(&req.granted_by).ok(),
         expires_at,
     )
     .fetch_one(db)
    .await;

    match result {
        Ok(r) => (StatusCode::OK, Json(json!({
            "assignment_id": r.assignment_id,
            "user_id":       user_id,
            "role_key":      req.role_key,
        }))).into_response(),
        Err(e) => {
            tracing::error!("{:?}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error":"assignment_failed"}))).into_response()
        }
    }
}

pub async fn revoke_role(
    State(state):       State<AppState>,
    Path((user_id, role_key)): Path<(Uuid, String)>,
    Json(body):      Json<Value>,
) -> impl axum::response::IntoResponse {
    let db = &state.pg;
    let revoked_by = body["revoked_by"].as_str().unwrap_or("").to_string();

    sqlx::query!(
        r#"UPDATE team_role_assignments tra
           SET is_active = FALSE, revoked_by = $1, revoked_at = NOW()
           FROM platform_roles pr
           WHERE tra.role_id = pr.role_id AND pr.role_key = $2 AND tra.user_id = $3"#,
        Uuid::parse_str(&revoked_by).ok(),
        role_key, user_id,
    )
    .execute(db)
    .await
    .ok();

    (StatusCode::OK, Json(json!({"revoked": true}))).into_response()
}

pub async fn request_jit_access(
    State(state): State<AppState>,
    Json(req): Json<JITRequest>,
) -> impl axum::response::IntoResponse {
    let db = &state.pg;
    let role = sqlx::query!(
        "SELECT role_id, risk_level FROM platform_roles WHERE role_key = $1 AND is_active = TRUE",
        req.role_key,
    )
    .fetch_optional(db)
    .await
    .unwrap_or(None);

    let role = match role {
        Some(r) => r,
        None    => return (StatusCode::NOT_FOUND, Json(json!({"error":"role_not_found"}))).into_response(),
    };

    let jit_id = Uuid::new_v4();
    let result = sqlx::query!(
        r#"INSERT INTO jit_access_requests
           (jit_id, requester_id, role_id, tenant_scope, env_scope, reason, duration_hrs)
           VALUES ($1, $2, $3, $4, $5, $6, $7)
           RETURNING jit_id"#,
        jit_id,
        Uuid::parse_str(&req.requester_id).unwrap_or(Uuid::nil()),
        role.role_id,
        req.tenant_scope, req.env_scope,
        req.reason,
        req.duration_hrs.unwrap_or(4),
    )
    .fetch_one(db)
    .await;

    match result {
        Ok(r) => (StatusCode::CREATED, Json(json!({
            "jit_id":    r.jit_id,
            "status":    "pending",
            "message":   "JIT access request submitted. An approver will review this request.",
        }))).into_response(),
        Err(e) => {
            tracing::error!("{:?}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error":"jit_request_failed"}))).into_response()
        }
    }
}

pub async fn approve_jit(
    State(state):  State<AppState>,
    Path(jit_id): Path<Uuid>,
    Json(body): Json<Value>,
) -> impl axum::response::IntoResponse {
    let db = &state.pg;
    let approved_by = body["approved_by"].as_str().unwrap_or("");

    let jit = sqlx::query!(
        "SELECT * FROM jit_access_requests WHERE jit_id = $1 AND status = 'pending'",
        jit_id,
    )
    .fetch_optional(db)
    .await
    .unwrap_or(None);

    let jit = match jit {
        Some(j) => j,
        None    => return (StatusCode::NOT_FOUND, Json(json!({"error":"jit_not_found_or_actioned"}))).into_response(),
    };

    // Self-approval blocked
    if jit.requester_id.to_string() == approved_by {
        return (StatusCode::FORBIDDEN, Json(json!({"error":"self_approval_forbidden"}))).into_response();
    }

    let expires_at = senti_chronos::Chronos.utc_now() + chrono::Duration::hours(jit.duration_hrs as i64);

    // Create role assignment
    let assignment = sqlx::query!(
        r#"INSERT INTO team_role_assignments
           (user_id, role_id, tenant_scope, env_scope, granted_by, expires_at, is_jit, jit_reason)
           VALUES ($1, $2, $3, $4, $5, $6, TRUE, $7)
           RETURNING assignment_id"#,
        jit.requester_id, jit.role_id,
        jit.tenant_scope, jit.env_scope,
        Uuid::parse_str(approved_by).ok(),
        expires_at,
        jit.reason,
    )
    .fetch_one(db)
    .await;

    if let Ok(a) = assignment {
        sqlx::query!(
            "UPDATE jit_access_requests SET status = 'approved', approved_by = $1, approved_at = NOW(), assignment_id = $2, expires_at = $3 WHERE jit_id = $4",
            Uuid::parse_str(approved_by).ok(),
            a.assignment_id, expires_at, jit_id,
        )
        .execute(db)
        .await
        .ok();

        return (StatusCode::OK, Json(json!({
            "jit_id":        jit_id,
            "assignment_id": a.assignment_id,
            "expires_at":    expires_at,
            "status":        "approved",
        }))).into_response();
    }

    (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error":"assignment_failed"}))).into_response()
}

pub async fn list_roles(State(state): State<AppState>) -> impl axum::response::IntoResponse {
    let db = &state.pg;
    let rows = sqlx::query!(
        // nav_sections is a workspace_templates column, not a platform_roles one: a role reaches its
        // navigation through default_template. Selecting it off platform_roles never matched the schema.
        r#"SELECT r.role_id, r.role_key, r.display_name, r.description, r.category, r.risk_level,
                  r.requires_mfa, r.requires_approval,
                  COALESCE(t.nav_sections, ARRAY[]::TEXT[]) AS "nav_sections!"
           FROM platform_roles r
           LEFT JOIN workspace_templates t ON t.template_key = r.default_template
           WHERE r.is_active = TRUE
           ORDER BY r.category, r.display_name"#
    )
    .fetch_all(db)
    .await;

    match rows {
        Ok(r) => (StatusCode::OK, Json(json!({
            "roles": r.iter().map(|role| json!({
                "role_id":          role.role_id,
                "role_key":         role.role_key,
                "display_name":     role.display_name,
                "description":      role.description,
                "category":         role.category,
                "risk_level":       role.risk_level,
                "requires_mfa":     role.requires_mfa,
                "requires_approval":role.requires_approval,
                "nav_sections":     role.nav_sections,
            })).collect::<Vec<_>>(),
        }))).into_response(),
        Err(e) => {
            tracing::error!("{:?}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error":"db_error"}))).into_response()
        }
    }
}

use axum::response::IntoResponse;
