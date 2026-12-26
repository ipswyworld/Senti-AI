// backend/src/api/team.rs
// Team management — work email + employee ID, role assignments, JIT

use axum::{extract::{Path, Query, State}, http::StatusCode, Json};
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::HashMap;
use sqlx::Row;
use uuid::Uuid;
use crate::AppState;
use crate::auth::Claims;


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
    claims:       Claims,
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
        Uuid::parse_str(&claims.sub).ok(),
    )
    .fetch_one(db)
    .await;

    match result {
        Ok(row) => {
            // Assign initial roles — one batched lookup + one batched insert instead of two
            // queries per role_key in the invite payload.
            let granted_by = Uuid::parse_str(&claims.sub).ok();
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
    claims:        Claims,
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
         Uuid::parse_str(&claims.sub).ok(),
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
    claims:             Claims,
    Path((user_id, role_key)): Path<(Uuid, String)>,
    Json(_body):     Json<Value>,
) -> impl axum::response::IntoResponse {
    let db = &state.pg;
    let revoked_by = claims.sub.clone();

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
    claims: Claims,
    Json(req): Json<JITRequest>,
) -> impl axum::response::IntoResponse {
    let db = &state.pg;
    // The requester is the authenticated caller, not a body field: otherwise access can be requested in
    // someone else's name, and the self-approval check compares against a forgeable value.
    let Ok(requester) = Uuid::parse_str(&claims.sub) else {
        return (StatusCode::FORBIDDEN, Json(json!({"error":"invalid_requester_identity"}))).into_response();
    };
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
        requester,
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
    claims:        Claims,
    Path(jit_id):  Path<Uuid>,
) -> impl axum::response::IntoResponse {
    let db = &state.pg;
    // The approver is the authenticated caller. It used to be read from the request body, so the self-approval
    // block below could be bypassed by sending any other id.
    let Ok(approver) = Uuid::parse_str(&claims.sub) else {
        return (StatusCode::FORBIDDEN, Json(json!({"error":"invalid_approver_identity"}))).into_response();
    };

    let mut tx = match db.begin().await {
        Ok(tx) => tx,
        Err(e) => {
            tracing::error!("{:?}", e);
            return (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error":"jit_approve_failed"}))).into_response();
        }
    };

    // Claim the request atomically: only ONE caller can flip pending -> approved, so two concurrent approvals
    // can no longer each create a role assignment. `requester_id <> approver` enforces no self-approval in the
    // same statement.
    let claimed = sqlx::query(
        "UPDATE jit_access_requests SET status = 'approved', approved_by = $2, approved_at = NOW()          WHERE jit_id = $1 AND status = 'pending' AND requester_id <> $2          RETURNING requester_id, role_id, tenant_scope, env_scope, reason, duration_hrs",
    )
    .bind(jit_id)
    .bind(approver)
    .fetch_optional(&mut *tx)
    .await;

    let jit = match claimed {
        Ok(Some(row)) => row,
        Ok(None) => {
            // Distinguish "not there / already actioned" from "you are the requester" for a useful answer.
            let own = sqlx::query("SELECT 1 FROM jit_access_requests WHERE jit_id = $1 AND status = 'pending' AND requester_id = $2")
                .bind(jit_id).bind(approver).fetch_optional(db).await.ok().flatten();
            return if own.is_some() {
                (StatusCode::FORBIDDEN, Json(json!({"error":"self_approval_forbidden"}))).into_response()
            } else {
                (StatusCode::NOT_FOUND, Json(json!({"error":"jit_not_found_or_actioned"}))).into_response()
            };
        }
        Err(e) => {
            tracing::error!("{:?}", e);
            return (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error":"jit_approve_failed"}))).into_response();
        }
    };

    let requester_id: Uuid = jit.get("requester_id");
    let role_id: Uuid = jit.get("role_id");
    let tenant_scope: Option<String> = jit.get("tenant_scope");
    let env_scope: Option<String> = jit.get("env_scope");
    let reason: String = jit.get("reason");
    let duration_hrs: i32 = jit.get("duration_hrs");
    let expires_at = senti_chronos::Chronos.utc_now() + chrono::Duration::hours(duration_hrs as i64);

    let assignment = sqlx::query(
        "INSERT INTO team_role_assignments (user_id, role_id, tenant_scope, env_scope, granted_by, expires_at, is_jit, jit_reason)          VALUES ($1, $2, $3, $4, $5, $6, TRUE, $7) RETURNING assignment_id",
    )
    .bind(requester_id).bind(role_id).bind(&tenant_scope).bind(&env_scope)
    .bind(approver).bind(expires_at).bind(&reason)
    .fetch_one(&mut *tx)
    .await;

    let assignment_id: Uuid = match assignment {
        Ok(r) => r.get("assignment_id"),
        Err(e) => {
            // Dropping the transaction rolls the claim back, so the request is still pending and can be retried.
            tracing::error!("{:?}", e);
            return (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error":"assignment_failed"}))).into_response();
        }
    };

    let linked = sqlx::query("UPDATE jit_access_requests SET assignment_id = $1, expires_at = $2 WHERE jit_id = $3")
        .bind(assignment_id).bind(expires_at).bind(jit_id)
        .execute(&mut *tx)
        .await;
    if let Err(e) = linked {
        tracing::error!("{:?}", e);
        return (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error":"assignment_failed"}))).into_response();
    }
    if let Err(e) = tx.commit().await {
        tracing::error!("{:?}", e);
        return (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error":"assignment_failed"}))).into_response();
    }

    (StatusCode::OK, Json(json!({
        "jit_id":        jit_id,
        "assignment_id": assignment_id,
        "expires_at":    expires_at,
        "status":        "approved",
    }))).into_response()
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

// Teams (A-23, migration 135). Members link to a team by `team_id`; a trigger keeps the `team` name in step.

#[derive(Deserialize)]
pub struct TeamBody {
    pub name:         Option<String>,
    pub department:   Option<String>,
    pub description:  Option<String>,
    pub lead_user_id: Option<Uuid>,
    pub is_active:    Option<bool>,
}

fn team_write_error(e: sqlx::Error) -> crate::error::AppError {
    use crate::error::AppError;
    match e.as_database_error().and_then(|d| d.code()).as_deref() {
        Some("23505") => AppError::Conflict("A team with this name already exists".to_string()),
        Some("23503") => AppError::Validation("The team lead is not a staff member".to_string()),
        Some("23514") => AppError::Validation("The team needs a name".to_string()),
        _ => AppError::Internal(e.to_string()),
    }
}

pub async fn list_teams(State(state): State<AppState>) -> Result<Json<Value>, crate::error::AppError> {
    let rows = sqlx::query(
        "SELECT t.team_id, t.name, t.department, t.description, t.is_active, t.lead_user_id, l.display_name AS lead_name, \
                (SELECT COUNT(*) FROM team_members m WHERE m.team_id = t.team_id AND m.status = 'active') AS member_count \
           FROM teams t LEFT JOIN team_members l ON l.user_id = t.lead_user_id \
          ORDER BY t.is_active DESC, lower(t.name)",
    )
    .fetch_all(&state.pg_owner)
    .await
    .map_err(team_write_error)?;
    let teams: Vec<Value> = rows.iter().map(|r| json!({
        "team_id":      r.get::<Uuid, _>("team_id"),
        "name":         r.get::<String, _>("name"),
        "department":   r.get::<Option<String>, _>("department"),
        "description":  r.get::<Option<String>, _>("description"),
        "is_active":    r.get::<bool, _>("is_active"),
        "lead_user_id": r.get::<Option<Uuid>, _>("lead_user_id"),
        "lead_name":    r.get::<Option<String>, _>("lead_name"),
        "member_count": r.get::<i64, _>("member_count"),
    })).collect();
    Ok(Json(json!({ "teams": teams })))
}

pub async fn create_team(
    State(state): State<AppState>,
    Json(body):   Json<TeamBody>,
) -> Result<(StatusCode, Json<Value>), crate::error::AppError> {
    let team_id: Uuid = sqlx::query_scalar(
        "INSERT INTO teams (name, department, description, lead_user_id) VALUES (btrim($1), $2, $3, $4) RETURNING team_id",
    )
    .bind(body.name.unwrap_or_default())
    .bind(body.department)
    .bind(body.description)
    .bind(body.lead_user_id)
    .fetch_one(&state.pg_owner)
    .await
    .map_err(team_write_error)?;
    Ok((StatusCode::CREATED, Json(json!({ "team_id": team_id }))))
}

/// Changes only the fields that are sent.
pub async fn update_team(
    State(state):  State<AppState>,
    Path(team_id): Path<Uuid>,
    Json(body):    Json<TeamBody>,
) -> Result<Json<Value>, crate::error::AppError> {
    let changed = sqlx::query(
        "UPDATE teams SET name = COALESCE(btrim($2), name), department = COALESCE($3, department), \
                description = COALESCE($4, description), lead_user_id = COALESCE($5, lead_user_id), \
                is_active = COALESCE($6, is_active), updated_at = NOW() WHERE team_id = $1",
    )
    .bind(team_id)
    .bind(body.name)
    .bind(body.department)
    .bind(body.description)
    .bind(body.lead_user_id)
    .bind(body.is_active)
    .execute(&state.pg_owner)
    .await
    .map_err(team_write_error)?;
    if changed.rows_affected() == 0 {
        return Err(crate::error::AppError::NotFound(format!("team {team_id} not found")));
    }
    Ok(Json(json!({ "team_id": team_id })))
}

#[derive(Deserialize)]
pub struct MemberTeamBody {
    /// None takes the member out of their team.
    pub team_id: Option<Uuid>,
}

pub async fn set_member_team(
    State(state):  State<AppState>,
    Path(user_id): Path<Uuid>,
    Json(body):    Json<MemberTeamBody>,
) -> Result<Json<Value>, crate::error::AppError> {
    let changed = sqlx::query("UPDATE team_members SET team_id = $2, updated_at = NOW() WHERE user_id = $1")
        .bind(user_id)
        .bind(body.team_id)
        .execute(&state.pg_owner)
        .await
        .map_err(|e| match e.as_database_error().and_then(|d| d.code()).as_deref() {
            Some("23503") => crate::error::AppError::NotFound("That team does not exist".to_string()),
            _ => crate::error::AppError::Internal(e.to_string()),
        })?;
    if changed.rows_affected() == 0 {
        return Err(crate::error::AppError::NotFound(format!("staff member {user_id} not found")));
    }
    Ok(Json(json!({ "user_id": user_id, "team_id": body.team_id })))
}
