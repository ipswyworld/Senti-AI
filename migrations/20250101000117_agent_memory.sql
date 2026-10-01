-- migrations/20250101000117_agent_memory.sql
--
-- Customer agent memory (MASTER_WORK_QUEUE W11). Every one of the 404 agents declares a [memory] block (namespace,
-- read_scopes, write_scopes, retention_days) that nothing read or wrote. `personal_agent_memory` (migration 20) is for
-- staff users (user_id UUID, no tenant, no namespace, no retention), so it cannot hold customer memory.
--
--   namespace   the agent's declared memory namespace (e.g. 'tax_memory'); an agent never reads another's
--   scope       one of the agent's declared read/write scopes (e.g. 'tax')
--   user_hash   whose memory it is. Named user_hash on purpose: the data-export coverage test requires every
--               user_hash table to be in the export, so this memory is part of "download my data".
--   tenant_key  tenant id, or 'personal:<user id>' for tenant-less callers (same key the audit/usage tables use)
--   expires_at  created + the agent's retention_days; purge_expired_agent_memory() deletes past it (called daily)
--
-- A fact is short text (<= 500 chars), deduplicated per user+namespace (re-stating a fact refreshes its expiry), and
-- each user+namespace keeps only its newest 200 facts so memory cannot grow without bound.

CREATE TABLE IF NOT EXISTS agent_memory (
    memory_id     UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_key    TEXT         NOT NULL,
    user_hash     TEXT         NOT NULL,
    namespace     TEXT         NOT NULL,
    scope         TEXT         NOT NULL,
    fact          TEXT         NOT NULL CHECK (length(fact) BETWEEN 1 AND 500),
    source_run_id UUID,
    created_at    TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    expires_at    TIMESTAMPTZ  NOT NULL
);
CREATE UNIQUE INDEX IF NOT EXISTS uq_agent_memory_fact
    ON agent_memory (tenant_key, user_hash, namespace, md5(fact));
CREATE INDEX IF NOT EXISTS idx_agent_memory_lookup
    ON agent_memory (tenant_key, user_hash, namespace, scope, created_at DESC);
CREATE INDEX IF NOT EXISTS idx_agent_memory_expiry ON agent_memory (expires_at);

ALTER TABLE agent_memory ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS tenant_isolation ON agent_memory;
CREATE POLICY tenant_isolation ON agent_memory
    AS RESTRICTIVE FOR ALL TO app_user
    USING (tenant_key = current_tenant_id() OR tenant_key = 'personal:' || current_user_id())
    WITH CHECK (tenant_key = current_tenant_id() OR tenant_key = 'personal:' || current_user_id());
DROP POLICY IF EXISTS app_user_permissive ON agent_memory;
CREATE POLICY app_user_permissive ON agent_memory
    AS PERMISSIVE FOR ALL TO app_user USING (TRUE) WITH CHECK (TRUE);
DROP POLICY IF EXISTS bypass_rls ON agent_memory;
CREATE POLICY bypass_rls ON agent_memory
    AS PERMISSIVE FOR ALL TO senti_rls_bypass USING (TRUE) WITH CHECK (TRUE);

-- Deletes expired memory; returns how many rows went. Called from the daily retention loop.
CREATE OR REPLACE FUNCTION purge_expired_agent_memory() RETURNS BIGINT AS $$
DECLARE n BIGINT;
BEGIN
    DELETE FROM agent_memory WHERE expires_at < NOW();
    GET DIAGNOSTICS n = ROW_COUNT;
    RETURN n;
END;
$$ LANGUAGE plpgsql SECURITY DEFINER SET search_path = public;
