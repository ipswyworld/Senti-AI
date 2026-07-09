-- migrations/20250101000034_wave6_data_platform_governance.sql
--
-- Track 2 Wave 6: Data Platform subsystem (catalog + quality-check first
-- slice — lineage and retention already exist from earlier work),
-- Governance Center + jurisdictions (extends the Policy Engine, Wave
-- 1.10, with jurisdiction-specific rule packs), Customer Success
-- Platform. Finance Data Lakehouse, knowledge ingestion pipelines,
-- Reputation Engine, Economic Network, Chronos Time-Travel/Replay,
-- Service Mesh + Secrets Vault, and splitting configs/ by environment
-- are deliberately NOT built here — most speculative items per the
-- Track 2 plan's own sequencing, revisit later.

-- Data Platform: catalog (data_lineage already tracks source->transform
-- ->output; this adds the missing "what datasets exist, who owns them,
-- how sensitive are they" registry).
CREATE TABLE IF NOT EXISTS data_catalog (
    dataset_id      UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT,       -- NULL = platform-wide dataset (e.g. a shared reference table)
    dataset_name    TEXT        NOT NULL,
    description     TEXT,
    schema_definition JSONB     NOT NULL DEFAULT '{}', -- column name -> type
    owner           TEXT,
    classification  TEXT        NOT NULL DEFAULT 'internal', -- public|internal|confidential|pii
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(tenant_id, dataset_name)
);

CREATE TABLE IF NOT EXISTS data_quality_checks (
    check_id        UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    dataset_id      UUID        NOT NULL REFERENCES data_catalog(dataset_id) ON DELETE CASCADE,
    check_name      TEXT        NOT NULL,
    rule_type       TEXT        NOT NULL, -- not_null|unique|range|referential_integrity
    rule_config     JSONB       NOT NULL DEFAULT '{}',
    last_run_at     TIMESTAMPTZ,
    last_result      TEXT,       -- pass|fail|error
    last_failure_count INT       DEFAULT 0,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_data_quality_checks_dataset ON data_quality_checks(dataset_id);

-- Governance Center: jurisdiction-specific rule packs, plugging into the
-- Policy Engine (Wave 1.10) as the earliest layer (checked before tenant
-- policy) per that module's own doc comment.
CREATE TABLE IF NOT EXISTS jurisdiction_rules (
    rule_id         UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    jurisdiction_code TEXT      NOT NULL, -- e.g. 'KE', 'EU'
    rule_name       TEXT        NOT NULL,
    applies_to_capability TEXT, -- NULL = applies to all capabilities
    action          TEXT        NOT NULL DEFAULT 'deny', -- deny|require_approval|require_step_up
    reason          TEXT        NOT NULL,
    is_active       BOOLEAN     NOT NULL DEFAULT TRUE,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(jurisdiction_code, rule_name)
);

-- Customer Success Platform: adoption/churn-risk tracking per tenant.
CREATE TABLE IF NOT EXISTS customer_success_signals (
    signal_id       UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT        NOT NULL,
    signal_type     TEXT        NOT NULL, -- login_frequency_drop|feature_unused|support_escalation|training_gap
    severity        TEXT        NOT NULL DEFAULT 'medium',
    details         JSONB       NOT NULL DEFAULT '{}',
    detected_at     TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    resolved_at     TIMESTAMPTZ
);
CREATE INDEX idx_cs_signals_tenant ON customer_success_signals(tenant_id, detected_at DESC);

ALTER TABLE data_catalog             ENABLE ROW LEVEL SECURITY;
ALTER TABLE data_quality_checks      ENABLE ROW LEVEL SECURITY;
ALTER TABLE customer_success_signals ENABLE ROW LEVEL SECURITY;
-- jurisdiction_rules is platform-wide (no tenant_id at all) — governed by
-- the bypass role only; app_user gets read-only access via a permissive
-- policy since every tenant needs to evaluate against these rules.

DROP POLICY IF EXISTS tenant_or_platform ON data_catalog;
CREATE POLICY tenant_or_platform ON data_catalog
    AS RESTRICTIVE FOR ALL TO app_user
    USING (tenant_id IS NULL OR tenant_id = current_tenant_id())
    WITH CHECK (tenant_id IS NULL OR tenant_id = current_tenant_id());
DROP POLICY IF EXISTS bypass_rls ON data_catalog;
CREATE POLICY bypass_rls ON data_catalog AS PERMISSIVE FOR ALL TO senti_rls_bypass USING (TRUE) WITH CHECK (TRUE);

DROP POLICY IF EXISTS via_catalog ON data_quality_checks;
CREATE POLICY via_catalog ON data_quality_checks
    AS RESTRICTIVE FOR ALL TO app_user
    USING (
        EXISTS (
            SELECT 1 FROM data_catalog dc WHERE dc.dataset_id = data_quality_checks.dataset_id
              AND (dc.tenant_id IS NULL OR dc.tenant_id = current_tenant_id())
        )
    );
DROP POLICY IF EXISTS bypass_rls ON data_quality_checks;
CREATE POLICY bypass_rls ON data_quality_checks AS PERMISSIVE FOR ALL TO senti_rls_bypass USING (TRUE) WITH CHECK (TRUE);

DROP POLICY IF EXISTS tenant_isolation ON customer_success_signals;
CREATE POLICY tenant_isolation ON customer_success_signals
    AS RESTRICTIVE FOR ALL TO app_user
    USING (tenant_id = current_tenant_id())
    WITH CHECK (tenant_id = current_tenant_id());
DROP POLICY IF EXISTS bypass_rls ON customer_success_signals;
CREATE POLICY bypass_rls ON customer_success_signals AS PERMISSIVE FOR ALL TO senti_rls_bypass USING (TRUE) WITH CHECK (TRUE);

ALTER TABLE jurisdiction_rules ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS read_all ON jurisdiction_rules;
CREATE POLICY read_all ON jurisdiction_rules
    AS PERMISSIVE FOR SELECT TO app_user USING (TRUE);
DROP POLICY IF EXISTS bypass_rls ON jurisdiction_rules;
CREATE POLICY bypass_rls ON jurisdiction_rules AS PERMISSIVE FOR ALL TO senti_rls_bypass USING (TRUE) WITH CHECK (TRUE);

GRANT SELECT, INSERT, UPDATE ON ALL TABLES IN SCHEMA public TO app_user;
GRANT USAGE ON ALL SEQUENCES IN SCHEMA public TO app_user;
