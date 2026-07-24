-- migrations/20250101000070_loan_origination.sql
--
-- Task #246: Loan Origination System. Confirmed net-new via direct
-- grep before writing this (see the #243-248 planning audit) - the
-- only existing "credit" infrastructure in this codebase is
-- business-tier and proxies entirely to an external BUSINESS_ENGINE_URL
-- microservice (core/api/src/api/handlers/business.rs's proxy_credit_*
-- functions); there is no institutional-tier loan origination /
-- underwriting system anywhere, native or proxied.

CREATE TABLE IF NOT EXISTS loan_applications (
    application_id       UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    -- The lending institution (institutional-tier tenant).
    tenant_id             TEXT        NOT NULL REFERENCES tenants(tenant_id),
    -- If the borrower is also a Senti tenant (personal/business), this
    -- is real alternative-data credit scoring territory: the applicant's
    -- own ledger becomes underwriting input instead of a self-declared
    -- number alone. NULL for borrowers outside the platform.
    borrower_tenant_id     TEXT        REFERENCES tenants(tenant_id),
    borrower_name          TEXT        NOT NULL,
    borrower_id_number     TEXT,
    requested_amount       NUMERIC(18,2) NOT NULL,
    approved_amount        NUMERIC(18,2),
    purpose                TEXT,
    term_months            INT         NOT NULL,
    interest_rate_pct      NUMERIC(6,3) NOT NULL DEFAULT 13.0,
    declared_monthly_income NUMERIC(18,2),
    -- Real, disclosed rule-based underwriting outputs (not a fabricated
    -- ML claim) - see loan_origination.rs's score_application for the
    -- exact formula. Recomputed at submission and again at decision.
    monthly_payment         NUMERIC(18,2),
    dti_ratio                NUMERIC(6,3),
    risk_score                NUMERIC(5,2),
    status                    TEXT        NOT NULL DEFAULT 'submitted',
        -- submitted | under_review | approved | declined | disbursed | closed
    decision_reason           TEXT,
    assigned_underwriter       TEXT,
    created_at                 TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    decided_at                  TIMESTAMPTZ
);

CREATE INDEX IF NOT EXISTS idx_loan_apps_tenant_status
    ON loan_applications (tenant_id, status, created_at DESC);

ALTER TABLE loan_applications ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_self_access ON loan_applications
    AS RESTRICTIVE FOR ALL TO app_user
    USING (tenant_id = current_tenant_id())
    WITH CHECK (tenant_id = current_tenant_id());
CREATE POLICY bypass_rls ON loan_applications
    AS PERMISSIVE FOR ALL TO senti_rls_bypass
    USING (true) WITH CHECK (true);
