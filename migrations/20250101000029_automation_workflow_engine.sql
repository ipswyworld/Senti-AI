-- migrations/20250101000029_automation_workflow_engine.sql
--
-- Track 2 Wave 2.12: Automation & Workflow Engine — first slice.
-- Persists `senti_core::state_machine::StateMachineInstance` (Wave 1.6)
-- so a workflow (e.g. "invoice -> OCR -> approval -> post -> pay ->
-- notify -> archive," the exact example named in workflows/CHARTER.md)
-- survives across requests instead of living only in-process.

CREATE TABLE IF NOT EXISTS workflow_instances (
    instance_id      UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id        TEXT        NOT NULL,
    definition_name  TEXT        NOT NULL, -- e.g. 'invoice_processing'
    current_state    TEXT        NOT NULL,
    context          JSONB       NOT NULL DEFAULT '{}',
    started_by       TEXT,
    started_at       TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at       TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_workflow_instances_tenant ON workflow_instances(tenant_id, definition_name, current_state);

CREATE TABLE IF NOT EXISTS workflow_transition_history (
    history_id     UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    instance_id    UUID        NOT NULL REFERENCES workflow_instances(instance_id) ON DELETE CASCADE,
    from_state     TEXT        NOT NULL,
    event          TEXT        NOT NULL,
    to_state       TEXT        NOT NULL,
    actor          TEXT,
    occurred_at    TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_workflow_history_instance ON workflow_transition_history(instance_id, occurred_at);

ALTER TABLE workflow_instances ENABLE ROW LEVEL SECURITY;

DROP POLICY IF EXISTS tenant_isolation ON workflow_instances;
CREATE POLICY tenant_isolation ON workflow_instances
    AS RESTRICTIVE FOR ALL TO app_user
    USING (tenant_id = current_tenant_id())
    WITH CHECK (tenant_id = current_tenant_id());

DROP POLICY IF EXISTS bypass_rls ON workflow_instances;
CREATE POLICY bypass_rls ON workflow_instances
    AS PERMISSIVE FOR ALL TO senti_rls_bypass
    USING (TRUE) WITH CHECK (TRUE);

-- workflow_transition_history is scoped via its parent instance's tenant,
-- same join-based pattern as gl_journal_lines/payroll_slips/messages
-- elsewhere in this schema (no tenant_id column of its own to check
-- directly against).
ALTER TABLE workflow_transition_history ENABLE ROW LEVEL SECURITY;

DROP POLICY IF EXISTS history_via_instance ON workflow_transition_history;
CREATE POLICY history_via_instance ON workflow_transition_history
    AS RESTRICTIVE FOR ALL TO app_user
    USING (
        EXISTS (
            SELECT 1 FROM workflow_instances wi
            WHERE wi.instance_id = workflow_transition_history.instance_id
              AND wi.tenant_id = current_tenant_id()
        )
    );

DROP POLICY IF EXISTS bypass_rls ON workflow_transition_history;
CREATE POLICY bypass_rls ON workflow_transition_history
    AS PERMISSIVE FOR ALL TO senti_rls_bypass
    USING (TRUE) WITH CHECK (TRUE);

GRANT SELECT, INSERT, UPDATE ON ALL TABLES IN SCHEMA public TO app_user;
GRANT USAGE ON ALL SEQUENCES IN SCHEMA public TO app_user;
