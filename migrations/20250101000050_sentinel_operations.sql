-- migrations/20250101000050_sentinel_operations.sql
--
-- Layer 6 #69: Senti Sentinel full platform - the real missing back
-- half of "monitoring -> detections -> investigations -> alerts ->
-- responses -> playbooks". sentinel.rs + compliance_cases already give
-- monitoring/detections/investigations (confirmed by reading sentinel.rs
-- directly - run_detections already opens a real compliance_cases row
-- per hit). alerts/responses/playbooks did not exist anywhere before
-- this migration - this is that real remaining piece.

CREATE TABLE IF NOT EXISTS sentinel_alerts (
    alert_id       UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id        TEXT        NOT NULL,
    detection_id       UUID        NOT NULL REFERENCES sentinel_detections(detection_id) ON DELETE CASCADE,
    status                TEXT        NOT NULL DEFAULT 'open', -- open|acknowledged|escalated|closed
    assigned_to              TEXT,
    domain                       TEXT        NOT NULL DEFAULT 'aml', -- aml|ctf|sanctions|fraud|market_abuse|tax_evasion|cyber_risk|insider_risk
    created_at                     TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at                        TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_sentinel_alerts_tenant_status ON sentinel_alerts(tenant_id, status);

CREATE TABLE IF NOT EXISTS sentinel_playbooks (
    playbook_id    UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id        TEXT        NOT NULL,
    typology           TEXT        NOT NULL,
    display_name          TEXT        NOT NULL,
    steps                     JSONB       NOT NULL DEFAULT '[]', -- ordered list of {step_name, description}
    created_at                  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_sentinel_playbooks_tenant_typology ON sentinel_playbooks(tenant_id, typology);

CREATE TABLE IF NOT EXISTS sentinel_playbook_runs (
    run_id           UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id           TEXT        NOT NULL,
    alert_id               UUID        NOT NULL REFERENCES sentinel_alerts(alert_id) ON DELETE CASCADE,
    playbook_id                UUID        NOT NULL REFERENCES sentinel_playbooks(playbook_id),
    current_step                   INT         NOT NULL DEFAULT 0,
    status                            TEXT        NOT NULL DEFAULT 'in_progress', -- in_progress|completed|aborted
    started_at                          TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    completed_at                           TIMESTAMPTZ
);
CREATE INDEX idx_sentinel_playbook_runs_alert ON sentinel_playbook_runs(alert_id);

ALTER TABLE sentinel_alerts ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS tenant_isolation ON sentinel_alerts;
CREATE POLICY tenant_isolation ON sentinel_alerts
    AS RESTRICTIVE FOR ALL TO app_user
    USING (tenant_id = current_tenant_id())
    WITH CHECK (tenant_id = current_tenant_id());
DROP POLICY IF EXISTS bypass_rls ON sentinel_alerts;
CREATE POLICY bypass_rls ON sentinel_alerts
    AS PERMISSIVE FOR ALL TO senti_rls_bypass USING (TRUE) WITH CHECK (TRUE);

ALTER TABLE sentinel_playbooks ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS tenant_isolation ON sentinel_playbooks;
CREATE POLICY tenant_isolation ON sentinel_playbooks
    AS RESTRICTIVE FOR ALL TO app_user
    USING (tenant_id = current_tenant_id())
    WITH CHECK (tenant_id = current_tenant_id());
DROP POLICY IF EXISTS bypass_rls ON sentinel_playbooks;
CREATE POLICY bypass_rls ON sentinel_playbooks
    AS PERMISSIVE FOR ALL TO senti_rls_bypass USING (TRUE) WITH CHECK (TRUE);

ALTER TABLE sentinel_playbook_runs ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS tenant_isolation ON sentinel_playbook_runs;
CREATE POLICY tenant_isolation ON sentinel_playbook_runs
    AS RESTRICTIVE FOR ALL TO app_user
    USING (tenant_id = current_tenant_id())
    WITH CHECK (tenant_id = current_tenant_id());
DROP POLICY IF EXISTS bypass_rls ON sentinel_playbook_runs;
CREATE POLICY bypass_rls ON sentinel_playbook_runs
    AS PERMISSIVE FOR ALL TO senti_rls_bypass USING (TRUE) WITH CHECK (TRUE);

GRANT SELECT, INSERT, UPDATE ON ALL TABLES IN SCHEMA public TO app_user;
GRANT USAGE ON ALL SEQUENCES IN SCHEMA public TO app_user;
