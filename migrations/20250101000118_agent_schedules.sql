-- migrations/20250101000118_agent_schedules.sql
--
-- Scheduled agent runs (MASTER_WORK_QUEUE W14): an agent wakes on a recurrence (the VAT deadline, a PAR check) and runs
-- UNATTENDED through the same governed path as an interactive call (daily budget, bounded steps, approval gate, audit).
-- A scheduled run that reaches a tool needing approval creates an approval request and stops: it never approves itself.
--
--   user_hash / tenant_key / caller_tier   who the run acts as, captured when the schedule was created. Named user_hash
--                                           so the data-export coverage test requires it in "download my data".
--   next_run_at                            advanced by the claim UPDATE BEFORE the run starts (see agent_scheduler.rs):
--                                           with several API instances polling, exactly one wins each due run.
--   input                                  the fixed request text sent to the agent on every run (<= 2000 chars)

CREATE TABLE IF NOT EXISTS agent_schedules (
    schedule_id     UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_key      TEXT         NOT NULL,
    user_hash       TEXT         NOT NULL,
    caller_tier     TEXT         NOT NULL,
    tenant_id       TEXT,
    agent_key       TEXT         NOT NULL,
    input           TEXT         NOT NULL CHECK (length(input) BETWEEN 1 AND 2000),
    recurrence      JSONB        NOT NULL,
    next_run_at     TIMESTAMPTZ  NOT NULL,
    last_run_at     TIMESTAMPTZ,
    last_status     TEXT,
    last_error      TEXT,
    last_run_id     UUID,
    is_active       BOOLEAN      NOT NULL DEFAULT TRUE,
    created_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    updated_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_agent_schedules_due  ON agent_schedules (next_run_at) WHERE is_active;
CREATE INDEX IF NOT EXISTS idx_agent_schedules_user ON agent_schedules (tenant_key, user_hash) WHERE is_active;

ALTER TABLE agent_schedules ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS tenant_isolation ON agent_schedules;
CREATE POLICY tenant_isolation ON agent_schedules
    AS RESTRICTIVE FOR ALL TO app_user
    USING (tenant_key = current_tenant_id() OR tenant_key = 'personal:' || current_user_id())
    WITH CHECK (tenant_key = current_tenant_id() OR tenant_key = 'personal:' || current_user_id());
DROP POLICY IF EXISTS app_user_permissive ON agent_schedules;
CREATE POLICY app_user_permissive ON agent_schedules
    AS PERMISSIVE FOR ALL TO app_user USING (TRUE) WITH CHECK (TRUE);
DROP POLICY IF EXISTS bypass_rls ON agent_schedules;
CREATE POLICY bypass_rls ON agent_schedules
    AS PERMISSIVE FOR ALL TO senti_rls_bypass USING (TRUE) WITH CHECK (TRUE);
