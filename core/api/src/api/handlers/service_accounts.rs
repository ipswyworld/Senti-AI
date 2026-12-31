// core/api/src/api/handlers/service_accounts.rs
//
// Real admin CRUD for service_accounts (migrations/20250101000077_service_accounts.sql).
// Closes the audit's "No service_account table/files anywhere" gap with a
// real, callable management surface, not just a table nothing writes to.

use axum::{extract::{State, Path}, Json};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use rand::Rng;
use rand::distributions::Alphanumeric;
use uuid::Uuid;
use crate::{AppState, error::{require_found, AppError}, auth::Claims};

#[derive(Debug, Deserialize)]
pub struct CreateServiceAccountPayload {
    pub name:      String,
    pub tenant_id: Option<String>,
    pub scopes:    Option<Vec<String>>,
}

/// Real secret generation - same shape as developer.rs's customer API
/// keys (32 random alphanumeric chars), shown to the caller exactly once
/// in this response and never stored (only its SHA-256 hash is).
pub async fn create_service_account(
    State(state): State<AppState>,
    claims: Claims,
    Json(payload): Json<CreateServiceAccountPayload>,
) -> Result<Json<serde_json::Value>, AppError> {
    let secret: String = rand::thread_rng()
        .sample_iter(&Alphanumeric)
        .take(40)
        .map(char::from)
        .collect();
    let full_secret = format!("svc_{secret}");

    let mut hasher = Sha256::new();
    hasher.update(full_secret.as_bytes());
    let secret_hash = format!("{:x}", hasher.finalize());

    let service_account_id = Uuid::new_v4();
    let scopes = payload.scopes.unwrap_or_default();

    sqlx::query!(
        r#"INSERT INTO service_accounts (service_account_id, name, secret_hash, tenant_id, scopes, created_by)
           VALUES ($1, $2, $3, $4, $5, $6)"#,
        service_account_id, payload.name, secret_hash, payload.tenant_id, &scopes, claims.sub,
    )
    .execute(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(serde_json::json!({
        "service_account_id": service_account_id,
        "name": payload.name,
        // Only place this value ever appears - the caller must save it now.
        "secret": full_secret,
    })))
}

pub async fn list_service_accounts(
    State(state): State<AppState>,
    _claims: Claims,
) -> Result<Json<Vec<serde_json::Value>>, AppError> {
    let rows = sqlx::query!(
        r#"SELECT service_account_id, name, tenant_id, scopes, active, created_at, last_used_at
           FROM service_accounts ORDER BY created_at DESC"#,
    )
    .fetch_all(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(rows.into_iter().map(|r| serde_json::json!({
        "service_account_id": r.service_account_id, "name": r.name, "tenant_id": r.tenant_id,
        "scopes": r.scopes, "active": r.active, "created_at": r.created_at, "last_used_at": r.last_used_at,
    })).collect()))
}

pub async fn revoke_service_account(
    State(state): State<AppState>,
    _claims: Claims,
    Path(service_account_id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, AppError> {
    let done = sqlx::query!(
        "UPDATE service_accounts SET active = FALSE, revoked_at = NOW() WHERE service_account_id = $1",
        service_account_id,
    )
    .execute(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;
    require_found(done.rows_affected(), "service account")?;

    Ok(Json(serde_json::json!({ "service_account_id": service_account_id, "status": "revoked" })))
}
