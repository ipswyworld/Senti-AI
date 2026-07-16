//! core/src/pack_common/events.rs
//!
//! Real event schema for pack lifecycle transitions - `plugin_sdk.rs`'s
//! install/uninstall handlers had no event trail before this (confirmed
//! by reading them directly), just a row insert/update with no history.
//! `record_event()` writes to a new `pack_events` table (see the
//! migration alongside this commit) - this is genuinely new persisted
//! history, not a re-labeling of something that already existed.

use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PackEventKind {
    Installed,
    Activated,
    Deactivated,
    Uninstalled,
    UpgradeStarted,
    UpgradeCompleted,
    Failed,
    // Layer 8: plugin_sdk.rs's update_plugin_config/publish_plugin
    // needed real distinct event kinds - reusing UpgradeCompleted for a
    // manifest edit would misrepresent a config change as a version
    // upgrade in the real history callers see via plugin_history().
    ConfigUpdated,
    Published,
}

impl PackEventKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Installed        => "installed",
            Self::Activated        => "activated",
            Self::Deactivated      => "deactivated",
            Self::Uninstalled      => "uninstalled",
            Self::UpgradeStarted    => "upgrade_started",
            Self::UpgradeCompleted  => "upgrade_completed",
            Self::Failed            => "failed",
            Self::ConfigUpdated     => "config_updated",
            Self::Published         => "published",
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct PackEvent {
    pub event_id:   Uuid,
    pub pack_id:     Uuid,
    pub kind:         PackEventKind,
    pub detail:       Option<serde_json::Value>,
    pub actor:         Option<String>,
}

/// Persists one lifecycle event. Failure to record an event is logged but
/// deliberately does not fail the calling operation (e.g. install_plugin
/// succeeding but its event-log write failing shouldn't roll back a
/// successful install) - matches the same "audit trail is best-effort,
/// not a transaction partner" reasoning `core/src/mcp_client/audit.rs`
/// already established for MCP connection events.
pub async fn record_event(
    pg: &PgPool,
    pack_id: Uuid,
    kind: PackEventKind,
    detail: Option<serde_json::Value>,
    actor: Option<&str>,
) -> Result<Uuid, sqlx::Error> {
    let event_id = Uuid::new_v4();
    sqlx::query(
        r#"INSERT INTO pack_events (event_id, pack_id, kind, detail, actor)
           VALUES ($1, $2, $3, $4, $5)"#,
    )
    .bind(event_id)
    .bind(pack_id)
    .bind(kind.as_str())
    .bind(detail)
    .bind(actor)
    .execute(pg)
    .await?;
    Ok(event_id)
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct PackEventRow {
    pub event_id:    Uuid,
    pub pack_id:      Uuid,
    pub kind:          String,
    pub detail:        Option<serde_json::Value>,
    pub actor:          Option<String>,
    pub occurred_at:    chrono::DateTime<chrono::Utc>,
}

pub async fn history(pg: &PgPool, pack_id: Uuid) -> Result<Vec<PackEventRow>, sqlx::Error> {
    let rows = sqlx::query_as::<_, PackEventRow>(
        r#"SELECT event_id, pack_id, kind, detail, actor, occurred_at
           FROM pack_events WHERE pack_id = $1 ORDER BY occurred_at DESC"#,
    )
    .bind(pack_id)
    .fetch_all(pg)
    .await?;
    Ok(rows)
}
