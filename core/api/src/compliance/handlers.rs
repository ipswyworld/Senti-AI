use axum::{extract::{State, Path}, Json};
use serde::{Deserialize, Serialize};
use crate::{AppState, error::AppError, auth::Claims};

#[derive(Debug, Deserialize)]
pub struct RecordConsentPayload {
    pub consent_type: String,
    pub version:      String,
    pub granted:      bool,
    pub ip_address:   Option<String>,
    pub user_agent:   Option<String>,
    pub expires_at:   Option<chrono::DateTime<chrono::Utc>>,
}

#[derive(Debug, Serialize)]
pub struct ConsentRecord {
    pub consent_id:   uuid::Uuid,
    pub tenant_id:    String,
    pub user_id:      String,
    pub consent_type: String,
    pub version:      String,
    pub granted:      bool,
    pub ip_address:   Option<String>,
    pub user_agent:   Option<String>,
    pub granted_at:   chrono::DateTime<chrono::Utc>,
    pub revoked_at:   Option<chrono::DateTime<chrono::Utc>>,
    pub expires_at:   Option<chrono::DateTime<chrono::Utc>>,
}

#[derive(Debug, Deserialize)]
pub struct CreateLegalHoldPayload {
    pub name:            String,
    pub description:     Option<String>,
    pub scope:           Option<serde_json::Value>,
    pub legal_reference: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct SetRetentionPolicyPayload {
    pub entity_type:    String,
    pub retention_days: i32,
    pub action:         Option<String>,
    pub is_active:      Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct DataRetentionPolicy {
    pub policy_id:      uuid::Uuid,
    pub tenant_id:      String,
    pub entity_type:    String,
    pub retention_days: i32,
    pub action:         String,
    pub is_active:      bool,
    pub created_at:     chrono::DateTime<chrono::Utc>,
}

pub async fn record_consent(
    State(state): State<AppState>,
    claims: Claims,
    Json(payload): Json<RecordConsentPayload>,
) -> Result<Json<serde_json::Value>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());
    let user_id = claims.sub.clone();
    let consent_id = uuid::Uuid::new_v4();

    sqlx::query!(
        r#"INSERT INTO consent_records (consent_id, tenant_id, user_id, consent_type, version, granted, ip_address, user_agent, expires_at)
           VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)"#,
        consent_id, tenant_id, user_id, payload.consent_type, payload.version, payload.granted, payload.ip_address, payload.user_agent, payload.expires_at
    )
    .execute(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(serde_json::json!({
        "consent_id": consent_id,
        "status": "recorded"
    })))
}

pub async fn get_user_consent(
    State(state): State<AppState>,
    claims: Claims,
    Path(user_id): Path<String>,
) -> Result<Json<Vec<ConsentRecord>>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());

    let rows = sqlx::query_as!(
        ConsentRecord,
        r#"SELECT consent_id, tenant_id, user_id, consent_type, version, granted, ip_address, user_agent, granted_at, revoked_at, expires_at
           FROM consent_records
           WHERE tenant_id = $1 AND user_id = $2
           ORDER BY granted_at DESC"#,
        tenant_id, user_id
    )
    .fetch_all(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(rows))
}

pub async fn create_legal_hold(
    State(state): State<AppState>,
    claims: Claims,
    Json(payload): Json<CreateLegalHoldPayload>,
) -> Result<Json<serde_json::Value>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());
    let placed_by = claims.sub.clone();
    let hold_id = uuid::Uuid::new_v4();
    let scope = payload.scope.unwrap_or_else(|| serde_json::json!({}));

    sqlx::query!(
        r#"INSERT INTO legal_holds (hold_id, tenant_id, name, description, scope, placed_by, legal_reference)
           VALUES ($1, $2, $3, $4, $5, $6, $7)"#,
        hold_id, tenant_id, payload.name, payload.description, scope, placed_by, payload.legal_reference
    )
    .execute(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(serde_json::json!({
        "hold_id": hold_id,
        "status": "active"
    })))
}

pub async fn set_retention_policy(
    State(state): State<AppState>,
    claims: Claims,
    Json(payload): Json<SetRetentionPolicyPayload>,
) -> Result<Json<serde_json::Value>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());
    let action = payload.action.unwrap_or_else(|| "delete".to_string());
    let is_active = payload.is_active.unwrap_or(true);

    sqlx::query!(
        r#"INSERT INTO data_retention_policies (tenant_id, entity_type, retention_days, action, is_active)
           VALUES ($1, $2, $3, $4, $5)
           ON CONFLICT (tenant_id, entity_type)
           DO UPDATE SET retention_days = EXCLUDED.retention_days,
                         action = EXCLUDED.action,
                         is_active = EXCLUDED.is_active"#,
        tenant_id, payload.entity_type, payload.retention_days, action, is_active
    )
    .execute(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(serde_json::json!({
        "status": "saved",
        "entity_type": payload.entity_type
    })))
}

pub async fn get_retention_policy(
    State(state): State<AppState>,
    claims: Claims,
    Path(entity_type): Path<String>,
) -> Result<Json<DataRetentionPolicy>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());

    let row = sqlx::query_as!(
        DataRetentionPolicy,
        r#"SELECT policy_id, tenant_id, entity_type, retention_days, action, is_active, created_at
           FROM data_retention_policies
           WHERE tenant_id = $1 AND entity_type = $2"#,
        tenant_id, entity_type
    )
    .fetch_optional(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?
    .ok_or_else(|| AppError::NotFound(format!("Retention policy for {} not found", entity_type)))?;

    Ok(Json(row))
}
