-- migrations/20250101000024_cdd_edd_case_management.sql
--
-- Track 1 Phase 5.21/5.22: CDD/EDD customer onboarding + compliance case
-- management. Confirmed greenfield before this migration — no onboarding
-- table, no risk-tiering table, no case-management table existed anywhere
-- in the schema. Risk-tiering design follows general CBK/SASRA AML/CFT
-- expectations (standard CDD by default; escalate to EDD on a PEP/
-- sanctions hit, a declared-volume threshold, or a legal-entity customer
-- type) rather than any one regulator's exact published rule text, since
-- no specific regulatory circular was supplied to implement against.

-- ═══════════════════════════════════════════════════════════════
-- CDD/EDD ONBOARDING
-- ═══════════════════════════════════════════════════════════════

CREATE TABLE IF NOT EXISTS customer_onboarding (
    onboarding_id           UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id               TEXT        NOT NULL,
    customer_ref            TEXT        NOT NULL, -- user_hash or external customer identifier
    full_name               TEXT        NOT NULL, -- fed to AML/PEP screening
    customer_type           TEXT        NOT NULL DEFAULT 'individual', -- individual|legal_entity
    declared_monthly_volume NUMERIC(18,2),
    status                  TEXT        NOT NULL DEFAULT 'pending_documents',
    -- pending_documents|under_review|approved|rejected|escalated_edd
    risk_tier               TEXT,       -- standard|enhanced — set once assessed
    initiated_by            TEXT,
    created_at              TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    completed_at            TIMESTAMPTZ
);
CREATE INDEX idx_onboarding_tenant ON customer_onboarding(tenant_id, status);
CREATE INDEX idx_onboarding_ref    ON customer_onboarding(tenant_id, customer_ref);

CREATE TABLE IF NOT EXISTS cdd_edd_assessments (
    assessment_id   UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    onboarding_id   UUID        NOT NULL REFERENCES customer_onboarding(onboarding_id) ON DELETE CASCADE,
    tenant_id       TEXT        NOT NULL, -- denormalized from customer_onboarding for direct RLS scoping
    risk_factors    JSONB       NOT NULL DEFAULT '{}',
    -- {"watchlist_hit": bool, "watchlist_status": "auto_blocked"|"pending_review"|null,
    --  "customer_type": "...", "volume_over_threshold": bool}
    risk_score      NUMERIC(4,3) NOT NULL, -- 0.000-1.000
    tier            TEXT        NOT NULL, -- standard|enhanced
    assessed_by     TEXT        NOT NULL DEFAULT 'system', -- 'system' for automated first-pass, else staff id
    assessed_at     TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_cdd_assessments_onboarding ON cdd_edd_assessments(onboarding_id, assessed_at DESC);
CREATE INDEX idx_cdd_assessments_tenant     ON cdd_edd_assessments(tenant_id);

-- ═══════════════════════════════════════════════════════════════
-- COMPLIANCE CASE MANAGEMENT
-- ═══════════════════════════════════════════════════════════════

CREATE TABLE IF NOT EXISTS compliance_cases (
    case_id                 UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id               TEXT        NOT NULL,
    subject_ref             TEXT        NOT NULL, -- user_hash / customer_ref the case concerns
    case_type               TEXT        NOT NULL, -- aml|kyc_review|fraud|onboarding_edd
    status                  TEXT        NOT NULL DEFAULT 'open', -- open|investigating|escalated|closed
    source_ref              TEXT,       -- watchlist entry_id / onboarding_id that auto-triggered this case, if any
    assigned_investigator   TEXT,
    opened_at               TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    closed_at               TIMESTAMPTZ,
    resolution              TEXT
);
CREATE INDEX idx_compliance_cases_tenant ON compliance_cases(tenant_id, status);
CREATE INDEX idx_compliance_cases_subject ON compliance_cases(tenant_id, subject_ref);

CREATE TABLE IF NOT EXISTS case_notes (
    note_id     UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    case_id     UUID        NOT NULL REFERENCES compliance_cases(case_id) ON DELETE CASCADE,
    tenant_id   TEXT        NOT NULL, -- denormalized from compliance_cases for direct RLS scoping
    author      TEXT        NOT NULL,
    note        TEXT        NOT NULL,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_case_notes_case ON case_notes(case_id, created_at);

-- ═══════════════════════════════════════════════════════════════
-- RLS — all four tables are tenant-scoped with a plain tenant_id TEXT
-- column, same standard pattern used throughout this schema.
-- ═══════════════════════════════════════════════════════════════

ALTER TABLE customer_onboarding    ENABLE ROW LEVEL SECURITY;
ALTER TABLE cdd_edd_assessments    ENABLE ROW LEVEL SECURITY;
ALTER TABLE compliance_cases       ENABLE ROW LEVEL SECURITY;
ALTER TABLE case_notes             ENABLE ROW LEVEL SECURITY;

DO $policies$ DECLARE
    tbl TEXT;
    tbls TEXT[] := ARRAY[
        'customer_onboarding', 'cdd_edd_assessments',
        'compliance_cases', 'case_notes'
    ];
BEGIN
    FOREACH tbl IN ARRAY tbls LOOP
        EXECUTE format('
            DROP POLICY IF EXISTS tenant_isolation ON %I;
            CREATE POLICY tenant_isolation ON %I
                AS RESTRICTIVE
                FOR ALL
                TO app_user
                USING (tenant_id = current_tenant_id())
                WITH CHECK (tenant_id = current_tenant_id());
        ', tbl, tbl);

        EXECUTE format('
            DROP POLICY IF EXISTS bypass_rls ON %I;
            CREATE POLICY bypass_rls ON %I
                AS PERMISSIVE
                FOR ALL
                TO senti_rls_bypass
                USING (TRUE)
                WITH CHECK (TRUE);
        ', tbl, tbl);
    END LOOP;
END $policies$;

GRANT SELECT, INSERT, UPDATE ON ALL TABLES IN SCHEMA public TO app_user;
GRANT USAGE ON ALL SEQUENCES IN SCHEMA public TO app_user;
