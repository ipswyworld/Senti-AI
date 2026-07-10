// core/src/mcp_client/audit.rs
//
// Track 2 [AI/LLM Infrastructure] #14 (MCP Layer completion), second pass:
// lifecycle/administrative event log for MCP connections - registration,
// deregistration, permission changes, quota changes, token refreshes.
// Distinct from mcp_tool_call_log (call-level telemetry, see quotas.rs)
// and from the Track 0 root audit/ Decision Log aggregator (platform-wide) -
// this is the MCP-scoped raw event writer, the same split
// agents/base/audit.rs and swarms/governance/audit.rs already keep from
// the root audit/ aggregator they each feed into.

use serde::Serialize;
use serde_json::Value;
use sqlx::PgPool;
use uuid::Uuid;
use crate::error::CoreError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpAuditEvent {
    Registered,
    Deregistered,
    PermissionChanged,
    QuotaChanged,
    TokenRefreshed,
    TokenRefreshFailed,
}

impl McpAuditEvent {
    fn as_str(&self) -> &'static str {
        match self {
            Self::Registered         => "registered",
            Self::Deregistered       => "deregistered",
            Self::PermissionChanged  => "permission_changed",
            Self::QuotaChanged       => "quota_changed",
            Self::TokenRefreshed     => "token_refreshed",
            Self::TokenRefreshFailed => "token_refresh_failed",
        }
    }
}

pub async fn log_event(
    connection_id: Option<Uuid>,
    event: McpAuditEvent,
    actor: &str,
    detail: Option<Value>,
    pg: &PgPool,
) -> Result<(), CoreError> {
    sqlx::query!(
        r#"INSERT INTO mcp_audit_log (connection_id, event_type, actor, detail)
           VALUES ($1, $2, $3, $4)"#,
        connection_id, event.as_str(), actor, detail,
    )
    .execute(pg)
    .await
    .map_err(|e: sqlx::Error| CoreError::Internal(e.to_string()))?;
    Ok(())
}

#[derive(Debug, Serialize)]
pub struct AuditEntry {
    pub audit_id:      Uuid,
    pub connection_id: Option<Uuid>,
    pub event_type:    String,
    pub actor:         String,
    pub detail:        Option<Value>,
    pub occurred_at:   chrono::DateTime<chrono::Utc>,
}

/// Full event history for one connection, most recent first - the actual
/// audit trail a compliance reviewer or incident investigator reads.
pub async fn connection_history(connection_id: Uuid, pg: &PgPool) -> Result<Vec<AuditEntry>, CoreError> {
    let rows = sqlx::query!(
        r#"SELECT audit_id, connection_id, event_type, actor, detail, occurred_at
           FROM mcp_audit_log WHERE connection_id = $1 ORDER BY occurred_at DESC"#,
        connection_id,
    )
    .fetch_all(pg)
    .await
    .map_err(|e: sqlx::Error| CoreError::Internal(e.to_string()))?;

    Ok(rows.into_iter().map(|r| AuditEntry {
        audit_id: r.audit_id,
        connection_id: r.connection_id,
        event_type: r.event_type,
        actor: r.actor,
        detail: r.detail,
        occurred_at: r.occurred_at,
    }).collect())
}
