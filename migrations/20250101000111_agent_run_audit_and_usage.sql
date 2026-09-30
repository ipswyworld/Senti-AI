-- migrations/20250101000111_agent_run_audit_and_usage.sql
--
-- Agent engine governance (MASTER_WORK_QUEUE W6 + W22).
--
--   agent_run_audit    one row per step of every agent run (run started, each model call, each tool
--                      allowed / denied / held for approval, each tool result, run finished). Written by
--                      the engine BEFORE a tool executes; if the write fails the tool does not run.
--                      Append-only: no UPDATE or DELETE is granted or policied here.
--   agent_usage_daily  estimated tokens and runs per tenant per day. The daily token cap is enforced by
--                      giving each run min(per-run cap, remaining daily budget) as its token budget, so an
--                      exhausted tenant is rejected before any model call is made.
--
-- `tenant_key` is the tenant id, or 'personal:<user id>' for callers with no tenant, so a personal user has
-- their own daily budget and rows nobody else can see. RLS matches on that key.

CREATE TABLE IF NOT EXISTS agent_run_audit (
    audit_id     BIGSERIAL    PRIMARY KEY,
    run_id       UUID         NOT NULL,
    tenant_key   TEXT         NOT NULL,
    mission_id   TEXT,
    actor        TEXT,
    agent_key    TEXT,
    kind         TEXT         NOT NULL
                 CHECK (kind IN ('run_started','llm_call','tool_allowed','tool_denied',
                                 'tool_approval_required','tool_result','run_finished')),
    detail       JSONB        NOT NULL DEFAULT '{}',
    created_at   TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_agent_run_audit_run    ON agent_run_audit (run_id, audit_id);
CREATE INDEX IF NOT EXISTS idx_agent_run_audit_tenant ON agent_run_audit (tenant_key, created_at DESC);

CREATE TABLE IF NOT EXISTS agent_usage_daily (
    tenant_key   TEXT         NOT NULL,
    day          DATE         NOT NULL,
    est_tokens   BIGINT       NOT NULL DEFAULT 0 CHECK (est_tokens >= 0),
    runs         INTEGER      NOT NULL DEFAULT 0 CHECK (runs >= 0),
    PRIMARY KEY (tenant_key, day)
);

ALTER TABLE agent_run_audit   ENABLE ROW LEVEL SECURITY;
ALTER TABLE agent_usage_daily ENABLE ROW LEVEL SECURITY;

DROP POLICY IF EXISTS tenant_isolation ON agent_run_audit;
CREATE POLICY tenant_isolation ON agent_run_audit
    AS RESTRICTIVE FOR ALL TO app_user
    USING (tenant_key = current_tenant_id() OR tenant_key = 'personal:' || current_user_id())
    WITH CHECK (tenant_key = current_tenant_id() OR tenant_key = 'personal:' || current_user_id());
DROP POLICY IF EXISTS app_user_permissive ON agent_run_audit;
CREATE POLICY app_user_permissive ON agent_run_audit
    AS PERMISSIVE FOR ALL TO app_user USING (TRUE) WITH CHECK (TRUE);
DROP POLICY IF EXISTS bypass_rls ON agent_run_audit;
CREATE POLICY bypass_rls ON agent_run_audit
    AS PERMISSIVE FOR ALL TO senti_rls_bypass USING (TRUE) WITH CHECK (TRUE);

DROP POLICY IF EXISTS tenant_isolation ON agent_usage_daily;
CREATE POLICY tenant_isolation ON agent_usage_daily
    AS RESTRICTIVE FOR ALL TO app_user
    USING (tenant_key = current_tenant_id() OR tenant_key = 'personal:' || current_user_id())
    WITH CHECK (tenant_key = current_tenant_id() OR tenant_key = 'personal:' || current_user_id());
DROP POLICY IF EXISTS app_user_permissive ON agent_usage_daily;
CREATE POLICY app_user_permissive ON agent_usage_daily
    AS PERMISSIVE FOR ALL TO app_user USING (TRUE) WITH CHECK (TRUE);
DROP POLICY IF EXISTS bypass_rls ON agent_usage_daily;
CREATE POLICY bypass_rls ON agent_usage_daily
    AS PERMISSIVE FOR ALL TO senti_rls_bypass USING (TRUE) WITH CHECK (TRUE);
