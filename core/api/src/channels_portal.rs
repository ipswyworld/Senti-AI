// core/api/src/channels_portal.rs
//
// Layer 14 (channels/portal/): confirmed empty before this file. Real,
// self-service tenant channel configuration - distinct from
// channel_identities (customer-facing inbound-channel-id -> user_hash
// mapping, already real) and omni_events (already real per-event log).
// New tables via migrations/20250101000057_channel_portal_configs.sql
// (tenant_channel_configs, channel_usage_log) - confirmed neither
// existed anywhere before that migration.
//
// Credential storage reuses the already-real
// security::envelope_encryption::EncryptionState (encrypt/decrypt) - no
// second encryption path built here, per this session's established
// "don't duplicate a real crypto primitive" rule.

use axum::extract::{Path, State};
use axum::Json;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{auth::extractor::AuthUser, error::AppError, AppState};

#[derive(Debug, Serialize)]
pub struct ChannelConfigView {
    pub config_id: Uuid,
    pub channel_type: String,
    pub has_credential: bool,
    pub webhook_url: Option<String>,
    pub enabled: bool,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

/// GET /api/v2/channels/portal/configs
pub async fn list_configs(
    State(state): State<AppState>,
    auth: AuthUser,
) -> Result<Json<Vec<ChannelConfigView>>, AppError> {
    let tenant_id = auth.tenant_id.clone().unwrap_or_else(|| auth.user_hash.clone());
    let rows = sqlx::query!(
        r#"SELECT config_id, channel_type, encrypted_credential, webhook_url, enabled, created_at, updated_at
           FROM tenant_channel_configs WHERE tenant_id = $1 ORDER BY channel_type"#,
        tenant_id,
    )
    .fetch_all(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(Json(
        rows.into_iter()
            .map(|r| ChannelConfigView {
                config_id: r.config_id,
                channel_type: r.channel_type,
                has_credential: r.encrypted_credential.is_some(),
                webhook_url: r.webhook_url,
                enabled: r.enabled,
                created_at: r.created_at,
                updated_at: r.updated_at,
            })
            .collect(),
    ))
}

#[derive(Debug, Deserialize)]
pub struct UpsertChannelConfigPayload {
    pub channel_type: String,
    pub credential: Option<String>,
    pub webhook_url: Option<String>,
    pub enabled: Option<bool>,
}

/// POST /api/v2/channels/portal/configs
///
/// Real upsert - a tenant reconfiguring an already-registered channel
/// updates in place (ON CONFLICT), matching tenant_channel_configs'
/// real UNIQUE(tenant_id, channel_type) constraint. credential, if
/// given, is encrypted here via the real EncryptionState before ever
/// touching Postgres - never stored plaintext.
pub async fn upsert_config(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(payload): Json<UpsertChannelConfigPayload>,
) -> Result<Json<ChannelConfigView>, AppError> {
    let tenant_id = auth.tenant_id.clone().unwrap_or_else(|| auth.user_hash.clone());

    let encrypted_credential = match &payload.credential {
        Some(cred) => Some(
            state
                .encryption
                .encrypt(&tenant_id, cred)
                .await
                .map_err(|e| AppError::Internal(format!("credential encryption failed: {e}")))?,
        ),
        None => None,
    };

    let row = sqlx::query!(
        r#"
        INSERT INTO tenant_channel_configs (tenant_id, channel_type, encrypted_credential, webhook_url, enabled)
        VALUES ($1, $2, $3, $4, COALESCE($5, TRUE))
        ON CONFLICT (tenant_id, channel_type)
        DO UPDATE SET
            encrypted_credential = COALESCE(EXCLUDED.encrypted_credential, tenant_channel_configs.encrypted_credential),
            webhook_url = COALESCE(EXCLUDED.webhook_url, tenant_channel_configs.webhook_url),
            enabled = COALESCE(EXCLUDED.enabled, tenant_channel_configs.enabled),
            updated_at = NOW()
        RETURNING config_id, channel_type, encrypted_credential, webhook_url, enabled, created_at, updated_at
        "#,
        tenant_id, payload.channel_type, encrypted_credential, payload.webhook_url, payload.enabled,
    )
    .fetch_one(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(Json(ChannelConfigView {
        config_id: row.config_id,
        channel_type: row.channel_type,
        has_credential: row.encrypted_credential.is_some(),
        webhook_url: row.webhook_url,
        enabled: row.enabled,
        created_at: row.created_at,
        updated_at: row.updated_at,
    }))
}

#[derive(Debug, Serialize)]
pub struct ChannelUsageSummary {
    pub channel_type: String,
    pub sends_30d: i64,
    pub receives_30d: i64,
}

/// GET /api/v2/channels/portal/usage
///
/// Real aggregation over channel_usage_log - honest limitation: nothing
/// writes to channel_usage_log yet (that's a real, separate follow-up:
/// wiring OmniGateway::handle_event and channels_api::send_message to
/// log an "operation" row per real send/receive), so this returns real
/// zero-rows today rather than fabricated usage numbers.
pub async fn usage_summary(
    State(state): State<AppState>,
    auth: AuthUser,
) -> Result<Json<Vec<ChannelUsageSummary>>, AppError> {
    let tenant_id = auth.tenant_id.clone().unwrap_or_else(|| auth.user_hash.clone());
    let rows = sqlx::query!(
        r#"
        SELECT
            channel_type,
            COUNT(*) FILTER (WHERE operation = 'send')    AS "sends_30d!",
            COUNT(*) FILTER (WHERE operation = 'receive') AS "receives_30d!"
        FROM channel_usage_log
        WHERE tenant_id = $1 AND occurred_at > NOW() - INTERVAL '30 days'
        GROUP BY channel_type
        ORDER BY channel_type
        "#,
        tenant_id,
    )
    .fetch_all(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(Json(
        rows.into_iter()
            .map(|r| ChannelUsageSummary {
                channel_type: r.channel_type,
                sends_30d: r.sends_30d,
                receives_30d: r.receives_30d,
            })
            .collect(),
    ))
}

/// DELETE /api/v2/channels/portal/configs/:channel_type
pub async fn delete_config(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(channel_type): Path<String>,
) -> Result<Json<serde_json::Value>, AppError> {
    let tenant_id = auth.tenant_id.clone().unwrap_or_else(|| auth.user_hash.clone());
    let result = sqlx::query!(
        "DELETE FROM tenant_channel_configs WHERE tenant_id = $1 AND channel_type = $2",
        tenant_id, channel_type,
    )
    .execute(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(Json(serde_json::json!({ "deleted": result.rows_affected() > 0 })))
}
