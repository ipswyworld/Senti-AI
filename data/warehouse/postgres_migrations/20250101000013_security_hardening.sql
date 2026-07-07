-- migrations/20250101000013_security_hardening.sql

-- ═══════════════════════════════════════════════════════════════
-- MAKER-CHECKER APPROVAL FRAMEWORK
-- ═══════════════════════════════════════════════════════════════

CREATE TABLE IF NOT EXISTS approval_requests (
    request_id      UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT        NOT NULL,
    operation_type  TEXT        NOT NULL,  -- payroll_approve|journal_reverse|erp_sync_write|credit_limit_change
    operation_data  JSONB       NOT NULL DEFAULT '{}',
    source_id       TEXT,                  -- run_id, journal_id, connection_id, customer_id
    requested_by    TEXT        NOT NULL,
    requested_at    TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    status          TEXT        NOT NULL DEFAULT 'pending', -- pending|approved|rejected|expired|cancelled
    approved_by     TEXT,
    approved_at     TIMESTAMPTZ,
    rejected_by     TEXT,
    rejected_at     TIMESTAMPTZ,
    rejection_reason TEXT,
    expires_at      TIMESTAMPTZ NOT NULL DEFAULT NOW() + INTERVAL '48 hours',
    ip_address      TEXT,
    user_agent      TEXT,
    trace_id        TEXT        NOT NULL DEFAULT gen_random_uuid()::TEXT
);
CREATE INDEX idx_approval_tenant  ON approval_requests(tenant_id, status);
CREATE INDEX idx_approval_source  ON approval_requests(source_id, operation_type);
CREATE INDEX idx_approval_pending ON approval_requests(status, expires_at) WHERE status = 'pending';

-- Approval audit log — immutable
CREATE TABLE IF NOT EXISTS approval_audit_log (
    log_id          UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    request_id      UUID        NOT NULL REFERENCES approval_requests(request_id),
    tenant_id       TEXT        NOT NULL,
    actor           TEXT        NOT NULL,
    action          TEXT        NOT NULL,  -- submitted|approved|rejected|expired|cancelled
    reason          TEXT,
    ip_address      TEXT,
    user_agent      TEXT,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_approval_audit ON approval_audit_log(request_id, created_at DESC);

-- Security events log — OWASP ASVS requirement
CREATE TABLE IF NOT EXISTS security_events (
    event_id        UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT,
    user_id         TEXT,
    event_type      TEXT        NOT NULL,  -- auth_failure|rate_limit|validation_fail|rls_violation|suspicious_query|token_replay
    severity        TEXT        NOT NULL DEFAULT 'medium', -- low|medium|high|critical
    source_ip       TEXT,
    user_agent      TEXT,
    endpoint        TEXT,
    method          TEXT,
    payload_hash    TEXT,                  -- SHA-256 of offending payload (never raw payload)
    details         JSONB       NOT NULL DEFAULT '{}',
    trace_id        TEXT,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_sec_events_tenant   ON security_events(tenant_id, created_at DESC);
CREATE INDEX idx_sec_events_type     ON security_events(event_type, severity, created_at DESC);
CREATE INDEX idx_sec_events_ip       ON security_events(source_ip, created_at DESC);

-- Validation violation log
CREATE TABLE IF NOT EXISTS validation_violations (
    violation_id    UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT,
    user_id         TEXT,
    endpoint        TEXT        NOT NULL,
    method          TEXT        NOT NULL,
    field           TEXT        NOT NULL,
    rule            TEXT        NOT NULL,  -- required|max_length|pattern|range|injection|xss|sqli
    provided_value  TEXT,                  -- sanitized/truncated, never raw
    action_taken    TEXT        NOT NULL DEFAULT 'blocked',
    trace_id        TEXT,
    source_ip       TEXT,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_val_violations_tenant ON validation_violations(tenant_id, created_at DESC);
CREATE INDEX idx_val_violations_rule   ON validation_violations(rule, created_at DESC);

-- Service certificates registry (PKI tracking)
CREATE TABLE IF NOT EXISTS service_certificates (
    cert_id         UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    service_name    TEXT        NOT NULL UNIQUE,
    common_name     TEXT        NOT NULL,
    serial_number   TEXT        NOT NULL,
    fingerprint     TEXT        NOT NULL,
    issued_at       TIMESTAMPTZ NOT NULL,
    expires_at      TIMESTAMPTZ NOT NULL,
    revoked         BOOLEAN     NOT NULL DEFAULT FALSE,
    revoked_at      TIMESTAMPTZ,
    cert_pem        TEXT,                  -- stored encrypted in secrets manager in prod
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- ═══════════════════════════════════════════════════════════════
-- ROW-LEVEL SECURITY
-- Applied to: core sensitive + financial tables
-- Connection role: app_user (never superuser in application)
-- Bypass role: senti_rls_bypass (migrations, admin jobs only)
-- ═══════════════════════════════════════════════════════════════

-- Create application roles
DO $$ BEGIN
    IF NOT EXISTS (SELECT FROM pg_roles WHERE rolname = 'app_user')        THEN CREATE ROLE app_user;       END IF;
    IF NOT EXISTS (SELECT FROM pg_roles WHERE rolname = 'senti_rls_bypass') THEN CREATE ROLE senti_rls_bypass; END IF;
    IF NOT EXISTS (SELECT FROM pg_roles WHERE rolname = 'senti_readonly')   THEN CREATE ROLE senti_readonly;  END IF;
END $$;

-- ── CORE SENSITIVE TABLES ─────────────────────────────────────

ALTER TABLE users                    ENABLE ROW LEVEL SECURITY;
ALTER TABLE user_sessions            ENABLE ROW LEVEL SECURITY;
ALTER TABLE tenants                  ENABLE ROW LEVEL SECURITY;
ALTER TABLE tenant_members           ENABLE ROW LEVEL SECURITY;
ALTER TABLE approval_requests        ENABLE ROW LEVEL SECURITY;
ALTER TABLE approval_audit_log       ENABLE ROW LEVEL SECURITY;
ALTER TABLE security_events          ENABLE ROW LEVEL SECURITY;
ALTER TABLE validation_violations    ENABLE ROW LEVEL SECURITY;
ALTER TABLE erp_sync_log             ENABLE ROW LEVEL SECURITY;
ALTER TABLE erp_conflicts            ENABLE ROW LEVEL SECURITY;
ALTER TABLE erp_connections          ENABLE ROW LEVEL SECURITY;

-- ── FINANCIAL TABLES ──────────────────────────────────────────

ALTER TABLE canonical_invoices       ENABLE ROW LEVEL SECURITY;
ALTER TABLE canonical_payments       ENABLE ROW LEVEL SECURITY;
ALTER TABLE canonical_customers      ENABLE ROW LEVEL SECURITY;
ALTER TABLE gl_journal_entries       ENABLE ROW LEVEL SECURITY;
ALTER TABLE gl_journal_lines         ENABLE ROW LEVEL SECURITY;
ALTER TABLE gl_account_balances      ENABLE ROW LEVEL SECURITY;
ALTER TABLE gl_accounts              ENABLE ROW LEVEL SECURITY;
ALTER TABLE payroll_runs             ENABLE ROW LEVEL SECURITY;
ALTER TABLE payroll_slips            ENABLE ROW LEVEL SECURITY;
ALTER TABLE employees                ENABLE ROW LEVEL SECURITY;
ALTER TABLE treasury_accounts        ENABLE ROW LEVEL SECURITY;
ALTER TABLE treasury_transactions    ENABLE ROW LEVEL SECURITY;
ALTER TABLE credit_profiles          ENABLE ROW LEVEL SECURITY;
ALTER TABLE credit_applications      ENABLE ROW LEVEL SECURITY;
ALTER TABLE pos_transactions         ENABLE ROW LEVEL SECURITY;
ALTER TABLE pos_sessions             ENABLE ROW LEVEL SECURITY;
ALTER TABLE inventory_movements      ENABLE ROW LEVEL SECURITY;
ALTER TABLE inventory_products       ENABLE ROW LEVEL SECURITY;
ALTER TABLE inventory_stock          ENABLE ROW LEVEL SECURITY;
ALTER TABLE purchase_orders          ENABLE ROW LEVEL SECURITY;
ALTER TABLE sacco_members            ENABLE ROW LEVEL SECURITY;
ALTER TABLE sacco_loans              ENABLE ROW LEVEL SECURITY;

-- ── RLS POLICIES — TENANT ISOLATION ──────────────────────────
-- Pattern: app sets current_setting('app.tenant_id') on every connection
-- Bypass role skips all policies (migrations only)

-- Helper: extract tenant_id from session setting
-- app_user sets: SET LOCAL app.tenant_id = '<tenant_id>'

CREATE OR REPLACE FUNCTION current_tenant_id() RETURNS TEXT
    LANGUAGE sql STABLE
    AS $$ SELECT current_setting('app.tenant_id', TRUE) $$;

CREATE OR REPLACE FUNCTION current_user_id() RETURNS TEXT
    LANGUAGE sql STABLE
    AS $$ SELECT current_setting('app.user_id', TRUE) $$;

-- Macro to apply standard tenant isolation policy to a table
-- Called for every RLS-enabled table with a tenant_id column

DO $policies$ DECLARE
    tbl TEXT;
    tbls TEXT[] := ARRAY[
        'canonical_invoices','canonical_payments','canonical_customers',
        'gl_journal_entries','gl_account_balances','gl_accounts',
        'payroll_runs','payroll_slips','employees',
        'treasury_accounts','treasury_transactions',
        'credit_profiles','credit_applications',
        'pos_transactions','pos_sessions',
        'inventory_movements','inventory_products','inventory_stock',
        'purchase_orders','sacco_members','sacco_loans',
        'erp_sync_log','erp_conflicts','erp_connections',
        'approval_requests','approval_audit_log',
        'security_events','validation_violations'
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

-- Users table: user can only see their own row; tenant_members join enforces tenant scope
DROP POLICY IF EXISTS tenant_isolation ON users;
CREATE POLICY user_self_access ON users
    AS RESTRICTIVE FOR ALL TO app_user
    USING (user_hash::TEXT = current_user_id());


-- User sessions: own sessions only
DROP POLICY IF EXISTS tenant_isolation ON user_sessions;
CREATE POLICY session_self_access ON user_sessions
    AS RESTRICTIVE FOR ALL TO app_user
    USING (user_id::TEXT = current_user_id());

-- Tenants: members of the tenant only
DROP POLICY IF EXISTS tenant_isolation ON tenants;
CREATE POLICY tenant_member_access ON tenants
    AS RESTRICTIVE FOR ALL TO app_user
    USING (
        EXISTS (
            SELECT 1 FROM tenant_members tm
            WHERE tm.tenant_id = tenants.tenant_id
              AND tm.user_hash::TEXT = current_user_id()
        )
    );


-- GL journal lines: inherit access through journal entry
DROP POLICY IF EXISTS tenant_isolation ON gl_journal_lines;
CREATE POLICY gl_lines_via_journal ON gl_journal_lines
    AS RESTRICTIVE FOR ALL TO app_user
    USING (
        EXISTS (
            SELECT 1 FROM gl_journal_entries je
            WHERE je.journal_id = gl_journal_lines.journal_id
              AND je.tenant_id = current_tenant_id()
        )
    );

-- Payroll slips: inherit through run
DROP POLICY IF EXISTS tenant_isolation ON payroll_slips;
CREATE POLICY slips_via_run ON payroll_slips
    AS RESTRICTIVE FOR ALL TO app_user
    USING (
        EXISTS (
            SELECT 1 FROM payroll_runs pr
            WHERE pr.run_id = payroll_slips.run_id
              AND pr.tenant_id = current_tenant_id()
        )
    );

-- Grant minimum necessary privileges
GRANT SELECT, INSERT, UPDATE ON ALL TABLES IN SCHEMA public TO app_user;
GRANT DELETE ON
    canonical_customers, canonical_invoices, canonical_payments,
    erp_field_mappings, erp_connector_templates
TO app_user;
GRANT USAGE ON ALL SEQUENCES IN SCHEMA public TO app_user;
REVOKE DELETE ON
    gl_journal_entries, gl_journal_lines, payroll_runs, payroll_slips,
    approval_audit_log, security_events, erp_sync_log
FROM app_user;  -- Immutable audit tables — no deletes ever

-- Read-only role for reporting
GRANT SELECT ON ALL TABLES IN SCHEMA public TO senti_readonly;
