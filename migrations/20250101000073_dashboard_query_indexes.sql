-- Phase 1 (DB/performance pass): real indexes grounded in the actual queries
-- Control Centre's admin dashboard runs, not speculative additions. No live
-- Postgres was available to EXPLAIN ANALYZE in this session, so these are
-- derived from reading the real queries and their real (previously
-- unindexed, or wrong-leading-column) filter/join/order columns directly:
--
-- 1. admin.rs::get_dashboard's "SELECT COUNT(*) FROM audit_chain_log WHERE
--    created_at > NOW() - INTERVAL '24 hours'" filters on created_at alone.
--    The only existing index, idx_audit_chain_tenant(tenant_id, created_at),
--    leads with tenant_id - useless for a query with no tenant_id filter.
CREATE INDEX IF NOT EXISTS idx_audit_chain_log_created_at ON audit_chain_log(created_at);

-- 2/3. get_dashboard's active-tenant/active-user counts filter on is_active
--    with no index at all today. Partial indexes match the query's own
--    WHERE clause exactly (is_active = true), so they're small even if most
--    rows are eventually inactive.
CREATE INDEX IF NOT EXISTS idx_tenants_active ON tenants(tenant_id) WHERE is_active = true;
CREATE INDEX IF NOT EXISTS idx_users_active   ON users(user_hash)   WHERE is_active = true;

-- 4. admin.rs::list_tenants LEFT JOINs tenant_members ON tm.tenant_id =
--    t.tenant_id for every page of the tenant list. tenant_members' only
--    index is its composite PRIMARY KEY (user_hash, tenant_id) - tenant_id
--    is the SECOND column, so it can't efficiently serve a join keyed on
--    tenant_id alone. This is the same leading-column mismatch as #1.
CREATE INDEX IF NOT EXISTS idx_tenant_members_tenant_id ON tenant_members(tenant_id);

-- 5. list_tenants also does ORDER BY t.created_at DESC LIMIT/OFFSET for
--    pagination - an index matching that exact order avoids a full sort on
--    every page load as the tenant count grows.
CREATE INDEX IF NOT EXISTS idx_tenants_created_at ON tenants(created_at DESC);

-- Real query-optimization tooling (Phase 1's "Query optimization" item,
-- previously MISSING per the capability audit - no pg_stat_statements/
-- query-plan tooling existed anywhere). This is the standard, low-risk way
-- to find real slow queries in production instead of guessing at indexes -
-- everything above was grounded in reading the query code directly, since
-- no live database was available this session to consult
-- pg_stat_statements itself; enabling it here means the NEXT indexing pass
-- can be grounded in real observed query cost instead of code-reading alone.
CREATE EXTENSION IF NOT EXISTS pg_stat_statements;
