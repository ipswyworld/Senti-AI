-- migrations/20250101000105_loan_fairness_adverse_action.sql
--
-- Model risk management gap closed (task #353/#354): loan_origination.rs
-- (#246) already does the right thing at decision time - a human
-- underwriter always records the final call, the score is documented as
-- "decision support, not decision maker" (see record_decision's own
-- comment). What's genuinely missing for a real model-risk posture at
-- population scale: (1) disparate-impact monitoring - nothing checks
-- whether approval outcomes differ across groups in a way that would
-- concern a fair-lending regulator, and (2) adverse-action notices - a
-- decline currently stores a free-text decision_reason, not a structured,
-- borrower-facing statement of the actual factors that drove the score
-- (the real ECOA/Reg-B "specific reasons" requirement).
--
-- Honest scope note: loan_applications has NO protected-characteristic
-- fields (no race/gender/age/religion column exists, confirmed via
-- migrations/20250101000070_loan_origination.sql). Deliberately collecting
-- those for fair-lending self-testing is a real, legitimate practice under
-- ECOA/Reg B's monitoring-information safe harbor in some jurisdictions,
-- but it's a product/legal/compliance decision to start collecting new
-- PII, not something to add silently as a side effect of a fairness-audit
-- migration. This module audits disparate impact across the real,
-- legitimate dimensions the schema already has (verified-ledger status,
-- loan purpose, amount band) - a genuine signal, not a substitute for
-- protected-class monitoring if/when that's a deliberate decision.

CREATE TABLE IF NOT EXISTS loan_fairness_audits (
    audit_id              UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id              TEXT        NOT NULL REFERENCES tenants(tenant_id),
    grouping_dimension      TEXT        NOT NULL, -- has_verified_ledger|purpose|amount_band
    group_value              TEXT        NOT NULL,
    applications_count        INT         NOT NULL,
    approval_rate               DOUBLE PRECISION NOT NULL,
    reference_group               TEXT        NOT NULL,
    reference_approval_rate         DOUBLE PRECISION NOT NULL,
    impact_ratio                      DOUBLE PRECISION NOT NULL, -- approval_rate / reference_approval_rate
    flagged                            BOOLEAN     NOT NULL, -- TRUE when impact_ratio < 0.8 (four-fifths rule)
    run_at                               TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_loan_fairness_audits_tenant ON loan_fairness_audits(tenant_id, run_at DESC);
CREATE INDEX IF NOT EXISTS idx_loan_fairness_audits_flagged ON loan_fairness_audits(flagged) WHERE flagged = TRUE;

-- Real, structured adverse-action notice - the specific-reasons statement
-- fair-lending law requires for a declined application, generated from
-- the actual scoring factors that were computed (not a generic template).
CREATE TABLE IF NOT EXISTS adverse_action_notices (
    notice_id       UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    application_id   UUID        NOT NULL REFERENCES loan_applications(application_id),
    tenant_id         TEXT        NOT NULL REFERENCES tenants(tenant_id),
    principal_reasons  TEXT[]      NOT NULL, -- ordered, most-significant-factor-first
    risk_score_at_decision NUMERIC(5,2),
    dti_ratio_at_decision  NUMERIC(6,3),
    generated_at             TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    acknowledged_at            TIMESTAMPTZ -- set when the borrower-facing endpoint is actually fetched
);
CREATE INDEX IF NOT EXISTS idx_adverse_action_application ON adverse_action_notices(application_id);

ALTER TABLE adverse_action_notices ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_self_access ON adverse_action_notices
    AS RESTRICTIVE FOR ALL TO app_user
    USING (tenant_id = current_tenant_id())
    WITH CHECK (tenant_id = current_tenant_id());
CREATE POLICY bypass_rls ON adverse_action_notices
    AS PERMISSIVE FOR ALL TO senti_rls_bypass
    USING (true) WITH CHECK (true);
