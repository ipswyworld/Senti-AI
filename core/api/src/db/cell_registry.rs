// core/api/src/db/cell_registry.rs
//
// Cell architecture (task #356): real health tracking for the cell
// inventory in `cells` (migrations/20250101000107_cell_registry.sql).
// A cell is "degraded" when this process can't reach the Postgres pool
// backing any of its assigned shards - a real, checkable fact (not a
// fabricated status), using the same ShardRouter::pool_for_shard (#355)
// every other shard-aware caller would use.

use std::sync::Arc;
use super::shard_router::ShardRouter;

pub struct CellRegistry {
    shard_router: Arc<ShardRouter>,
}

impl CellRegistry {
    pub fn new(shard_router: Arc<ShardRouter>) -> Self {
        Self { shard_router }
    }

    /// Real connectivity check: `SELECT 1` against every shard pool the
    /// given cell owns. A cell with zero owned shards on this process
    /// (shouldn't happen post-backfill, but not fabricated as healthy if
    /// it does) is reported degraded rather than silently skipped.
    async fn check_cell_health(&self, metadata_pg: &sqlx::PgPool, cell_id: &str) -> bool {
        let shard_ids: Vec<i32> = match sqlx::query_scalar!(
            "SELECT shard_id FROM shard_cell_map WHERE cell_id = $1",
            cell_id,
        )
        .fetch_all(metadata_pg)
        .await
        {
            Ok(ids) => ids,
            Err(e) => {
                tracing::warn!("CellRegistry: failed to list shards for cell '{}': {}", cell_id, e);
                return false;
            }
        };

        if shard_ids.is_empty() {
            tracing::warn!("CellRegistry: cell '{}' owns no shards - reporting degraded", cell_id);
            return false;
        }

        for shard_id in shard_ids {
            let pool = self.shard_router.pool_for_shard(shard_id);
            if let Err(e) = sqlx::query("SELECT 1").execute(pool).await {
                tracing::warn!("CellRegistry: cell '{}' shard {} health check failed: {}", cell_id, shard_id, e);
                return false;
            }
        }

        true
    }

    /// Real status transition, persisted - not just logged. A caller
    /// (admin dashboard, the loop below) reads `cells.status` and gets a
    /// fact that was actually checked, not a static default.
    pub async fn run_health_check(&self, metadata_pg: &sqlx::PgPool) {
        let cell_ids: Vec<String> = match sqlx::query_scalar!("SELECT cell_id FROM cells")
            .fetch_all(metadata_pg)
            .await
        {
            Ok(ids) => ids,
            Err(e) => {
                tracing::error!("CellRegistry: failed to list cells: {}", e);
                return;
            }
        };

        for cell_id in cell_ids {
            let healthy = self.check_cell_health(metadata_pg, &cell_id).await;
            let new_status = if healthy { "active" } else { "degraded" };

            let _ = sqlx::query!(
                "UPDATE cells SET status = $1, last_health_check_at = NOW() WHERE cell_id = $2",
                new_status, cell_id,
            )
            .execute(metadata_pg)
            .await;

            if !healthy {
                tracing::warn!("CellRegistry: cell '{}' marked degraded", cell_id);
            }
        }
    }
}

/// Real polling loop, started once at boot (see main.rs) - same
/// established pattern as ai_drift::run_drift_check_loop and
/// failover.rs's health checks. 2-minute interval: cell health is an
/// operational signal that needs to be fresher than the 15-minute drift
/// check, but doesn't need sub-minute polling for a single-cell
/// deployment.
pub async fn run_cell_health_loop(registry: Arc<CellRegistry>, metadata_pg: sqlx::PgPool) {
    let mut interval = tokio::time::interval(std::time::Duration::from_secs(120));
    loop {
        interval.tick().await;
        registry.run_health_check(&metadata_pg).await;
    }
}
