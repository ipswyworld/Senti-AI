-- migrations/20250101000031_sentinel_detections.sql
--
-- Track 2 Wave 3.23: Senti Sentinel — monitoring/detections slice.
-- Of the six named engines (Graph/Behavioral/Risk/Typology/Rule/
-- Simulation), this first slice builds the Rule engine (proactive,
-- periodic scanning — distinct from Track 1's compliance.aml_screen,
-- which is reactive/per-request) plus a light Graph-engine check reusing
-- World Model's ownership-chain inference (Wave 3.18). Cyber/insider risk
-- domains are explicitly deferred per the Track 2 plan.

CREATE TABLE IF NOT EXISTS sentinel_detections (
    detection_id    UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT        NOT NULL,
    rule_name       TEXT        NOT NULL, -- e.g. large_transaction, rapid_succession, shared_ownership_with_flagged
    subject_ref     TEXT        NOT NULL, -- user_hash / account / entity this detection concerns
    severity        TEXT        NOT NULL DEFAULT 'medium', -- low|medium|high|critical
    details         JSONB       NOT NULL DEFAULT '{}',
    case_id         UUID        REFERENCES compliance_cases(case_id),
    detected_at     TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_sentinel_detections_tenant ON sentinel_detections(tenant_id, rule_name, detected_at DESC);

ALTER TABLE sentinel_detections ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS tenant_isolation ON sentinel_detections;
CREATE POLICY tenant_isolation ON sentinel_detections
    AS RESTRICTIVE FOR ALL TO app_user
    USING (tenant_id = current_tenant_id())
    WITH CHECK (tenant_id = current_tenant_id());
DROP POLICY IF EXISTS bypass_rls ON sentinel_detections;
CREATE POLICY bypass_rls ON sentinel_detections
    AS PERMISSIVE FOR ALL TO senti_rls_bypass USING (TRUE) WITH CHECK (TRUE);

GRANT SELECT, INSERT, UPDATE ON ALL TABLES IN SCHEMA public TO app_user;
GRANT USAGE ON ALL SEQUENCES IN SCHEMA public TO app_user;
