-- migrations/20250101000094_workflow_schedules.sql
--
-- Automation audit gap (task #328): scheduled_goals.sql/scheduled_goals.rs
-- already gave digital-worker persona goals a real cron trigger
-- (senti_chronos::Recurrence + a polling loop), but workflows.rs's state
-- machines (invoice_processing/compliance_case/security_incident_response)
-- had no schedule trigger at all — only manual HTTP start
-- (workflows.rs::start_workflow) or the one hardcoded event-triggered call
-- from security_center.rs. This table + the mirrored polling loop in
-- workflows.rs closes that gap using the exact same real Recurrence engine,
-- rather than building a second cron mechanism.
CREATE TABLE IF NOT EXISTS workflow_schedules (
    schedule_id      UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id        TEXT        NOT NULL,
    created_by       TEXT        NOT NULL,
    definition_name  TEXT        NOT NULL, -- must match workflows.rs::workflow_registry() key
    context_template JSONB       NOT NULL DEFAULT '{}',
    recurrence       JSONB       NOT NULL, -- senti_chronos::Recurrence, same shape as scheduled_goals.recurrence
    next_run_at      TIMESTAMPTZ NOT NULL,
    last_run_at      TIMESTAMPTZ,
    last_run_status  TEXT,
    last_run_error   TEXT,
    last_instance_id UUID,
    is_active        BOOLEAN     NOT NULL DEFAULT TRUE,
    created_at       TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at       TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_workflow_schedules_due
    ON workflow_schedules(next_run_at) WHERE is_active = TRUE;
CREATE INDEX IF NOT EXISTS idx_workflow_schedules_tenant
    ON workflow_schedules(tenant_id);

ALTER TABLE workflow_schedules ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS tenant_isolation ON workflow_schedules;
CREATE POLICY tenant_isolation ON workflow_schedules
    AS RESTRICTIVE FOR ALL TO app_user
    USING (tenant_id = current_tenant_id())
    WITH CHECK (tenant_id = current_tenant_id());
DROP POLICY IF EXISTS bypass_rls ON workflow_schedules;
CREATE POLICY bypass_rls ON workflow_schedules AS PERMISSIVE FOR ALL TO senti_rls_bypass USING (TRUE) WITH CHECK (TRUE);

GRANT SELECT, INSERT, UPDATE ON ALL TABLES IN SCHEMA public TO app_user;
GRANT USAGE ON ALL SEQUENCES IN SCHEMA public TO app_user;
