// core/api/src/db/shard_router.rs
//
// Sharding gap closed (task #355) per the design in
// docs/architecture/sharding_strategy.md. Same "additive, zero-behavior-
// change-until-configured" discipline as pg_read (main.rs) - with no
// SENTI_SHARD_COUNT/DATABASE_URL_SHARD_N configured (true today, single-
// instance deployment), every tenant resolves to shard 0, which IS
// state.pg - a real lookup that currently always returns the one real
// pool this deployment has, not a fabricated multi-instance claim.
//
// What this deliberately does NOT do: migrate any handler to call
// through it. That's a real, separate, per-endpoint decision (see the
// design doc's "cross-shard queries" section) - this module makes real
// sharding available to adopt incrementally, the same way pg_read was
// added before any handler used it.

use std::collections::HashMap;
use std::sync::Arc;
use sqlx::postgres::PgPoolOptions;

pub struct ShardRouter {
    /// shard_id -> pool. Always contains at least shard 0.
    shards: HashMap<i32, sqlx::PgPool>,
    default_shard: i32,
}

impl ShardRouter {
    /// Real config-driven construction: SENTI_SHARD_COUNT (default 1) and
    /// DATABASE_URL_SHARD_<n> for n in 1..count (shard 0 always reuses the
    /// primary `pg` pool already opened in main.rs - no reason to open a
    /// second connection to the same database for shard 0).
    pub async fn from_env(primary_pg: &sqlx::PgPool, pool_max: u32, pool_min: u32) -> Result<Self, sqlx::Error> {
        let mut shards = HashMap::new();
        shards.insert(0, primary_pg.clone());

        let shard_count: i32 = std::env::var("SENTI_SHARD_COUNT").ok()
            .and_then(|v| v.parse().ok()).unwrap_or(1);

        for shard_id in 1..shard_count {
            let env_key = format!("DATABASE_URL_SHARD_{shard_id}");
            match std::env::var(&env_key) {
                Ok(url) if !url.is_empty() => {
                    tracing::info!("ShardRouter: opening pool for shard {} ({})", shard_id, env_key);
                    let pool = PgPoolOptions::new()
                        .max_connections(pool_max)
                        .min_connections(pool_min)
                        .acquire_timeout(std::time::Duration::from_millis(5000))
                        .connect_lazy(&url)?;
                    shards.insert(shard_id, pool);
                }
                _ => {
                    tracing::warn!(
                        "ShardRouter: SENTI_SHARD_COUNT={} but {} is not set - shard {} unavailable, tenants assigned to it will fail to route",
                        shard_count, env_key, shard_id
                    );
                }
            }
        }

        Ok(Self { shards, default_shard: 0 })
    }

    /// Real lookup, not a formula - shard assignment is a business/
    /// residency decision (see the design doc), so this always checks
    /// tenant_shard_map rather than computing hash(tenant_id) % N. On a
    /// genuine miss (a tenant created after this row didn't get
    /// backfilled, or a race with signup), assigns to the default shard
    /// and persists it - the same "resolve or create" pattern
    /// envelope_encryption.rs::get_or_create_registered_dek already uses
    /// for per-tenant state.
    pub async fn resolve_shard_id(&self, pg: &sqlx::PgPool, tenant_id: &str) -> Result<i32, sqlx::Error> {
        if let Some(row) = sqlx::query!(
            "SELECT shard_id FROM tenant_shard_map WHERE tenant_id = $1",
            tenant_id,
        )
        .fetch_optional(pg)
        .await?
        {
            return Ok(row.shard_id);
        }

        sqlx::query!(
            "INSERT INTO tenant_shard_map (tenant_id, shard_id, assigned_reason) \
             VALUES ($1, $2, 'default_shard_0') ON CONFLICT (tenant_id) DO NOTHING",
            tenant_id, self.default_shard,
        )
        .execute(pg)
        .await?;

        Ok(self.default_shard)
    }

    /// Returns the pool for an already-resolved shard_id, falling back to
    /// the default shard if that shard's pool isn't configured on this
    /// process (e.g. a tenant assigned to shard 2 but this deployment
    /// hasn't provisioned DATABASE_URL_SHARD_2 yet) - fails loud via a
    /// warning rather than silently losing tenant isolation, but still
    /// returns a working pool rather than erroring the request.
    pub fn pool_for_shard(&self, shard_id: i32) -> &sqlx::PgPool {
        self.shards.get(&shard_id).unwrap_or_else(|| {
            tracing::error!(
                "ShardRouter: shard {} has no configured pool on this process - routing to default shard {} instead. \
                 This means a tenant's data may be reachable from the wrong process; provision DATABASE_URL_SHARD_{} \
                 or fix tenant_shard_map.",
                shard_id, self.default_shard, shard_id
            );
            self.shards.get(&self.default_shard).expect("default shard pool always present")
        })
    }

    /// Convenience: resolve + route in one call, using the pool that owns
    /// tenant_shard_map (always the primary/shard-0 pool - the map itself
    /// is platform metadata, not sharded).
    pub async fn pool_for_tenant(&self, metadata_pg: &sqlx::PgPool, tenant_id: &str) -> Result<&sqlx::PgPool, sqlx::Error> {
        let shard_id = self.resolve_shard_id(metadata_pg, tenant_id).await?;
        Ok(self.pool_for_shard(shard_id))
    }

    pub fn shard_count(&self) -> usize {
        self.shards.len()
    }
}

pub type ShardRouterState = Arc<ShardRouter>;
