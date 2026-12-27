// core/src/mcp_client/authentication.rs
//
// Track 2 [AI/LLM Infrastructure] #14 (MCP Layer completion), second pass.
// mcp_connections already stores access_token/refresh_token/auth_type
// (registry.rs) - what was missing is expiry tracking and a refresh path,
// so a caller can proactively refresh a token before a call fails with 401
// rather than discovering expiry reactively on every single request.

use sqlx::PgPool;
use uuid::Uuid;
use crate::error::CoreError;
use crate::mcp_client::audit::{log_event, McpAuditEvent};

/// A token counts as "needing refresh" this far ahead of its actual
/// expiry - refreshing with margin avoids a race where a call is in
/// flight using a token that expires mid-request.
const REFRESH_MARGIN_SECS: i64 = 60;

pub enum TokenStatus {
    /// No expiry tracked for this connection - either it doesn't use an
    /// expiring token (e.g. a static API key, auth_type != "oauth2") or
    /// expiry was never recorded. Not itself an error; the caller decides
    /// whether that's expected for this connection's auth_type.
    NoExpiryTracked,
    Valid { expires_at: chrono::DateTime<chrono::Utc> },
    NeedsRefresh { expires_at: chrono::DateTime<chrono::Utc> },
    Expired { expired_at: chrono::DateTime<chrono::Utc> },
}

pub async fn check_token_status(connection_id: Uuid, pg: &PgPool) -> Result<TokenStatus, CoreError> {
    let row = sqlx::query(
        r#"SELECT token_expires_at FROM mcp_connections WHERE connection_id = $1"#,
    )
    .bind(connection_id)
    .fetch_optional(pg)
    .await
    .map_err(|e: sqlx::Error| CoreError::Internal(e.to_string()))?
    .ok_or_else(|| CoreError::ValidationError {
        field: "connection_id".to_string(),
        reason: format!("no MCP connection {}", connection_id),
    })?;

    use sqlx::Row;
    let expires_at_opt = row.get::<Option<chrono::DateTime<chrono::Utc>>, _>("token_expires_at");

    let Some(expires_at) = expires_at_opt else {
        return Ok(TokenStatus::NoExpiryTracked);
    };

    let now = chrono::Utc::now();
    if expires_at <= now {
        return Ok(TokenStatus::Expired { expired_at: expires_at });
    }
    if expires_at - now <= chrono::Duration::seconds(REFRESH_MARGIN_SECS) {
        return Ok(TokenStatus::NeedsRefresh { expires_at });
    }
    Ok(TokenStatus::Valid { expires_at })
}

/// Persist a refreshed token pair. Doesn't perform the actual OAuth
/// refresh-grant HTTP call itself - that's provider-specific (different
/// token endpoints, different grant parameters per MCP server's own
/// auth setup) and belongs at the call site, matching how
/// `core/api/src/integrations/secrets.rs` already owns encryption rather
/// than this module reinventing it. This function is the "persist the
/// result" half: store the new tokens, reset the failure counter, and
/// write an audit event either way.
pub async fn record_refresh_result(
    connection_id: Uuid,
    new_access_token: Option<&str>,
    new_refresh_token: Option<&str>,
    new_expires_at: Option<chrono::DateTime<chrono::Utc>>,
    actor: &str,
    pg: &PgPool,
 ) -> Result<(), CoreError> {
    match new_access_token {
        Some(token) => {
            use sqlx::Row;
            let owner = sqlx::query("SELECT tenant_id, user_hash FROM mcp_connections WHERE connection_id = $1")
                .bind(connection_id)
                .fetch_one(pg)
                .await
                .map_err(|e: sqlx::Error| CoreError::Internal(e.to_string()))?;
            let scope = super::secret::scope(
                owner.get::<Option<String>, _>("tenant_id").as_deref(),
                owner.get::<Option<String>, _>("user_hash").as_deref(),
            );
            let token = super::secret::seal(&scope, token).await?;
            let new_refresh_token = super::secret::seal_opt(&scope, new_refresh_token).await?;
            sqlx::query(
                r#"UPDATE mcp_connections SET
                       access_token           = $1,
                       refresh_token           = COALESCE($2, refresh_token),
                       token_expires_at        = $3,
                       last_token_refresh_at   = NOW(),
                       token_refresh_failures  = 0,
                       updated_at              = NOW()
                   WHERE connection_id = $4"#,
            )
            .bind(token)
            .bind(new_refresh_token)
            .bind(new_expires_at)
            .bind(connection_id)
            .execute(pg)
            .await
            .map_err(|e: sqlx::Error| CoreError::Internal(e.to_string()))?;

            log_event(Some(connection_id), McpAuditEvent::TokenRefreshed, actor, None, pg).await?;
        }
        None => {
            sqlx::query(
                r#"UPDATE mcp_connections SET
                       token_refresh_failures = token_refresh_failures + 1,
                       updated_at              = NOW()
                   WHERE connection_id = $1"#,
            )
            .bind(connection_id)
            .execute(pg)
            .await
            .map_err(|e: sqlx::Error| CoreError::Internal(e.to_string()))?;

            log_event(Some(connection_id), McpAuditEvent::TokenRefreshFailed, actor, None, pg).await?;
        }
    }
    Ok(())
}

/// Every connection whose token needs proactive refresh (within the
/// margin, not yet expired) or has already expired - intended for a
/// scheduled sweep, same shape as `compliance::retention` and
/// `health::check_all_active_connections`. Doesn't attempt the refresh
/// itself, just identifies the work.
pub async fn connections_needing_refresh(pg: &PgPool) -> Result<Vec<Uuid>, CoreError> {
    let rows = sqlx::query(
        r#"SELECT connection_id FROM mcp_connections
           WHERE is_active = TRUE
             AND token_expires_at IS NOT NULL
             AND token_expires_at <= NOW() + ($1 || ' seconds')::interval"#,
    )
    .bind(REFRESH_MARGIN_SECS.to_string())
    .fetch_all(pg)
    .await
    .map_err(|e: sqlx::Error| CoreError::Internal(e.to_string()))?;

    use sqlx::Row;
    Ok(rows.into_iter().map(|r| r.get::<Uuid, _>("connection_id")).collect())
}
