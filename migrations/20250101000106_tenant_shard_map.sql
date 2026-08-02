-- migrations/20250101000106_tenant_shard_map.sql
--
-- Sharding gap closed (task #355), per the design already laid out in
-- docs/architecture/sharding_strategy.md. That doc deliberately withheld
-- code until a real trigger existed - the trigger it named ("a data-
-- residency requirement... is actually the more likely trigger given this
-- platform's real multi-country, pan-African scope") is now a stated
-- design target (billions of users, multi-region), which is the forward-
-- looking version of the same trigger: build the ROUTING layer now, before
-- it's forced by an incident, without pretending data is already split
-- across instances it isn't. shard_id defaults every existing tenant to
-- shard 0 - the one real Postgres instance this deployment actually has
-- today (per db.rs::AppState::pg) - so this is additive infrastructure,
-- not a behavior change, exactly like #204/#205's pg_read pattern.
--
-- Deliberately NOT a hash-mod-N assignment (the doc's own reasoning
-- still holds): residency means shard assignment is a business/legal
-- decision per tenant, not a uniform-distribution problem, so this is a
-- real lookup table, not a formula.
CREATE TABLE IF NOT EXISTS tenant_shard_map (
    tenant_id    TEXT        PRIMARY KEY REFERENCES tenants(tenant_id),
    shard_id     INT         NOT NULL DEFAULT 0,
    region       TEXT, -- optional: the real trigger (data residency) is region-driven, not capacity-driven
    assigned_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    assigned_reason TEXT NOT NULL DEFAULT 'default_shard_0' -- default_shard_0|residency|capacity_rebalance
);
CREATE INDEX IF NOT EXISTS idx_tenant_shard_map_shard ON tenant_shard_map(shard_id);

-- Backfill every existing tenant onto shard 0 - the real, only shard that
-- exists today. Nothing here claims data has moved anywhere; it hasn't.
INSERT INTO tenant_shard_map (tenant_id, shard_id, assigned_reason)
SELECT tenant_id, 0, 'default_shard_0' FROM tenants
ON CONFLICT (tenant_id) DO NOTHING;

ALTER TABLE tenant_shard_map ENABLE ROW LEVEL SECURITY;
-- Shard assignment is platform infrastructure, not tenant-visible data -
-- same reasoning as tenant_dek_registry (migrations/20250101000102): only
-- the RLS-bypass role (the app's own connection) can read it.
DROP POLICY IF EXISTS bypass_rls ON tenant_shard_map;
CREATE POLICY bypass_rls ON tenant_shard_map AS PERMISSIVE FOR ALL TO senti_rls_bypass USING (TRUE) WITH CHECK (TRUE);
