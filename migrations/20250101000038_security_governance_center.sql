-- migrations/20250101000038_security_governance_center.sql
--
-- Security/Governance Center (security/ root, per its own CHARTER.md) —
-- first real slice: SIEM-lite correlation/alerting on top of the
-- existing security_events table (which today only has a raw list
-- endpoint, no aggregation or alerting), plus ABAC (attribute-based
-- access control) as a genuinely distinct layer from the existing
-- role-based capability checks in core::policies.

-- SIEM-lite: alerts raised by correlation rules over security_events
-- (e.g. "N auth_failures from the same source_ip within M minutes").
-- Distinct from raw security_events rows — an alert is a derived,
-- investigator-facing signal, not a 1:1 mirror of the underlying events.
CREATE TABLE IF NOT EXISTS security_alerts (
    alert_id        UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT,
    rule_name       TEXT        NOT NULL, -- e.g. 'auth_failure_burst', 'rls_violation_burst'
    severity        TEXT        NOT NULL DEFAULT 'medium',
    subject_ref     TEXT        NOT NULL, -- source_ip or user_id the alert concerns
    event_count      INT         NOT NULL,
    window_minutes   INT         NOT NULL,
    status           TEXT        NOT NULL DEFAULT 'open', -- open|acknowledged|resolved
    details          JSONB       NOT NULL DEFAULT '{}',
    created_at       TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    acknowledged_by  TEXT,
    resolved_at      TIMESTAMPTZ
);
CREATE INDEX idx_security_alerts_tenant ON security_alerts(tenant_id, status, created_at DESC);

-- ABAC: attribute-based access rules, layered ON TOP of the existing
-- RBAC capability checks (core::policies) rather than replacing them —
-- a request must pass both. Rule shape: "a resource classified as X
-- requires the requester to have attribute clearance_level >= Y."
CREATE TABLE IF NOT EXISTS abac_policies (
    policy_id           UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    resource_classification TEXT    NOT NULL, -- matches data_catalog.classification: public|internal|confidential|pii
    required_clearance_level INT    NOT NULL DEFAULT 0, -- 0=none, 1=standard, 2=elevated, 3=restricted
    business_hours_only     BOOLEAN NOT NULL DEFAULT FALSE,
    reason                  TEXT    NOT NULL,
    is_active               BOOLEAN NOT NULL DEFAULT TRUE,
    created_at              TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(resource_classification)
);

-- Per-user attribute: clearance_level, distinct from their RBAC role.
-- A superadmin role doesn't automatically imply the highest ABAC
-- clearance — the two systems are deliberately orthogonal.
CREATE TABLE IF NOT EXISTS user_security_attributes (
    user_hash           TEXT        PRIMARY KEY,
    tenant_id            TEXT        NOT NULL,
    clearance_level       INT         NOT NULL DEFAULT 0,
    granted_by            TEXT,
    granted_at            TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

ALTER TABLE security_alerts ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS tenant_or_platform ON security_alerts;
CREATE POLICY tenant_or_platform ON security_alerts
    AS RESTRICTIVE FOR ALL TO app_user
    USING (tenant_id IS NULL OR tenant_id = current_tenant_id())
    WITH CHECK (tenant_id IS NULL OR tenant_id = current_tenant_id());
DROP POLICY IF EXISTS bypass_rls ON security_alerts;
CREATE POLICY bypass_rls ON security_alerts AS PERMISSIVE FOR ALL TO senti_rls_bypass USING (TRUE) WITH CHECK (TRUE);

ALTER TABLE abac_policies ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS read_all ON abac_policies;
CREATE POLICY read_all ON abac_policies AS PERMISSIVE FOR SELECT TO app_user USING (TRUE);
DROP POLICY IF EXISTS bypass_rls ON abac_policies;
CREATE POLICY bypass_rls ON abac_policies AS PERMISSIVE FOR ALL TO senti_rls_bypass USING (TRUE) WITH CHECK (TRUE);

ALTER TABLE user_security_attributes ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS tenant_isolation ON user_security_attributes;
CREATE POLICY tenant_isolation ON user_security_attributes
    AS RESTRICTIVE FOR ALL TO app_user
    USING (tenant_id = current_tenant_id())
    WITH CHECK (tenant_id = current_tenant_id());
DROP POLICY IF EXISTS bypass_rls ON user_security_attributes;
CREATE POLICY bypass_rls ON user_security_attributes AS PERMISSIVE FOR ALL TO senti_rls_bypass USING (TRUE) WITH CHECK (TRUE);

-- Seed sensible defaults so the ABAC layer isn't silently permissive by
-- omission the moment it's turned on.
INSERT INTO abac_policies (resource_classification, required_clearance_level, business_hours_only, reason) VALUES
    ('public', 0, FALSE, 'No restriction beyond ordinary RBAC.'),
    ('internal', 1, FALSE, 'Standard staff clearance required.'),
    ('confidential', 2, FALSE, 'Elevated clearance required for confidential business data.'),
    ('pii', 3, TRUE, 'Restricted clearance and business-hours-only access for personally identifiable information.')
ON CONFLICT (resource_classification) DO NOTHING;

GRANT SELECT, INSERT, UPDATE ON ALL TABLES IN SCHEMA public TO app_user;
GRANT USAGE ON ALL SEQUENCES IN SCHEMA public TO app_user;
