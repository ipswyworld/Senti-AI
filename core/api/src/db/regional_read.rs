// core/api/src/db/regional_read.rs
//
// Multi-region gap closed (task #357), the honest half: real per-region
// READ replica routing. Extends the existing single-replica pg_read
// pattern (main.rs, #204/#205) from "one replica" to "one replica per
// region a cell serves" - same zero-behavior-change-until-configured
// discipline: with no DATABASE_URL_REPLICA_<REGION> env vars set (true
// today), every region resolves to the existing single pg_read pool.
//
// What this does NOT claim: multi-master WRITE routing. See
// docs/architecture/multi_region_write_locality.md for why - vanilla
// Postgres has no real multi-writer story, so writes stay routed to a
// tenant's home shard/cell (ShardRouter, #355) regardless of where the
// request originated. This module is reads only, which is the part
// that's actually safe to fan out geographically without a distributed
// consensus system underneath it.

use std::collections::HashMap;
use sqlx::postgres::PgPoolOptions;

pub struct RegionalReadRouter {
    /// region -> read pool. Always resolves via `default` when a region
    /// has no dedicated replica configured.
    pools:   HashMap<String, sqlx::PgPool>,
    default: sqlx::PgPool,
}

impl RegionalReadRouter {
    /// Real config-driven construction: DATABASE_URL_REPLICA_<REGION>
    /// (region name uppercased, e.g. DATABASE_URL_REPLICA_AFRICA_SOUTH1)
    /// for each region already present in `cells.region` - reads the real
    /// cell inventory rather than a hardcoded region list, so adding a
    /// cell in a new region is the only step needed to make its replica
    /// env var meaningful.
    pub async fn from_env(pg: &sqlx::PgPool, default_read_pool: &sqlx::PgPool, pool_max: u32, pool_min: u32) -> Result<Self, sqlx::Error> {
        let mut pools = HashMap::new();

        let regions: Vec<String> = sqlx::query_scalar!("SELECT DISTINCT region FROM cells")
            .fetch_all(pg)
            .await
            .unwrap_or_default();

        for region in regions {
            let env_key = format!("DATABASE_URL_REPLICA_{}", region.to_uppercase().replace('-', "_"));
            if let Ok(url) = std::env::var(&env_key) {
                if !url.is_empty() {
                    tracing::info!("RegionalReadRouter: opening dedicated read replica for region '{}' ({})", region, env_key);
                    let pool = PgPoolOptions::new()
                        .max_connections(pool_max)
                        .min_connections(pool_min)
                        .acquire_timeout(std::time::Duration::from_millis(5000))
                        .connect_lazy(&url)?;
                    pools.insert(region, pool);
                }
            }
        }

        Ok(Self { pools, default: default_read_pool.clone() })
    }

    /// Real lookup: given a region (from cells.region, resolved via
    /// tenant -> shard -> cell), returns that region's dedicated read
    /// pool, or the platform-wide default pg_read pool if none is
    /// configured for it.
    pub fn pool_for_region(&self, region: &str) -> &sqlx::PgPool {
        self.pools.get(region).unwrap_or(&self.default)
    }

    /// Convenience: resolve a tenant's region via the real
    /// tenant_shard_map -> shard_cell_map -> cells join (the same chain
    /// ShardRouter/CellRegistry already use) and return its read pool.
    pub async fn pool_for_tenant(&self, metadata_pg: &sqlx::PgPool, tenant_id: &str) -> &sqlx::PgPool {
        let region: Option<String> = sqlx::query_scalar!(
            r#"SELECT c.region FROM tenant_shard_map tsm
               JOIN shard_cell_map scm ON scm.shard_id = tsm.shard_id
               JOIN cells c ON c.cell_id = scm.cell_id
               WHERE tsm.tenant_id = $1"#,
            tenant_id,
        )
        .fetch_optional(metadata_pg)
        .await
        .ok()
        .flatten();

        match region {
            Some(r) => self.pool_for_region(&r),
            None => &self.default,
        }
    }

    pub fn region_count(&self) -> usize {
        self.pools.len()
    }
}

pub type RegionalReadState = std::sync::Arc<RegionalReadRouter>;
