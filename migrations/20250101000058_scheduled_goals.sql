-- migrations/20250101000058_scheduled_goals.sql
--
-- Final Remediation Part 6 (task #168): scheduled/cron trigger mechanism
-- for digital-worker persona goals. Real recurrence is computed by
-- senti_chronos::Recurrence::next_after (platform/chronos/src/recurrence.rs,
-- already real - Daily/Weekly/Monthly/Quarterly/Yearly/BusinessDays/
-- EveryNDays, all with real next-occurrence math), serialized as JSONB
-- here rather than a hand-rolled cron-expression parser or a new
-- external crate dependency (no cargo build available this session to
-- verify an unfamiliar crate's exact API surface against).

CREATE TABLE IF NOT EXISTS scheduled_goals (
    schedule_id     UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT        NOT NULL,
    created_by      TEXT        NOT NULL,   -- user_hash of the human who scheduled this
    persona_key     TEXT        NOT NULL,   -- must match digital_workers::persona_registry()'s key
    goal_template   TEXT        NOT NULL,   -- must be in that persona's goal_templates
    recurrence      JSONB       NOT NULL,   -- serialized senti_chronos::Recurrence
    next_run_at     TIMESTAMPTZ NOT NULL,
    last_run_at     TIMESTAMPTZ,
    last_run_status TEXT,                   -- 'ok' | 'error' | NULL (never run)
    last_run_error  TEXT,
    is_active       BOOLEAN     NOT NULL DEFAULT TRUE,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_scheduled_goals_due
    ON scheduled_goals (next_run_at)
    WHERE is_active = TRUE;

CREATE INDEX IF NOT EXISTS idx_scheduled_goals_tenant
    ON scheduled_goals (tenant_id);

ALTER TABLE scheduled_goals ENABLE ROW LEVEL SECURITY;

CREATE POLICY tenant_isolation ON scheduled_goals
    AS RESTRICTIVE FOR ALL TO app_user
    USING (tenant_id = current_tenant_id())
    WITH CHECK (tenant_id = current_tenant_id());

CREATE POLICY bypass_rls ON scheduled_goals
    AS PERMISSIVE FOR ALL TO senti_rls_bypass
    USING (true) WITH CHECK (true);
