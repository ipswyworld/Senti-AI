-- migrations/20250101000015_security_wiring.sql

-- Audit chain log (tamper-evident, immutable)
CREATE TABLE IF NOT EXISTS audit_chain_log (
    entry_id     TEXT        PRIMARY KEY,
    tenant_id    TEXT        NOT NULL,
    user_id      TEXT,
    action       TEXT        NOT NULL,
    resource     TEXT,
    resource_id  TEXT,
    details      JSONB       NOT NULL DEFAULT '{}',
    ip_address   TEXT,
    trace_id     TEXT,
    prev_hash    TEXT        NOT NULL,
    entry_hash   TEXT        NOT NULL,
    created_at   TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_audit_chain_tenant ON audit_chain_log(tenant_id, created_at ASC);

-- Enable RLS on audit chain (tenants can only verify their own chain)
ALTER TABLE audit_chain_log ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON audit_chain_log
    AS RESTRICTIVE FOR ALL TO app_user
    USING (tenant_id = current_setting('app.tenant_id', TRUE));

-- No DELETE ever on audit chain — enforce at DB level
REVOKE DELETE ON audit_chain_log FROM app_user;
REVOKE DELETE ON audit_chain_log FROM PUBLIC;
REVOKE TRUNCATE ON audit_chain_log FROM app_user;
REVOKE TRUNCATE ON audit_chain_log FROM PUBLIC;

-- Session audit trail population (table already exists, now populating)
-- Rust backend will INSERT here on every session event via the audit_chain module

-- Envelope-encrypted sensitive fields migration
-- Add encrypted shadow columns alongside existing plaintext
ALTER TABLE clinic_patients
    ADD COLUMN IF NOT EXISTS national_id_enc  TEXT,
    ADD COLUMN IF NOT EXISTS nhif_number_enc  TEXT;

ALTER TABLE employees
    ADD COLUMN IF NOT EXISTS id_number_enc    TEXT,
    ADD COLUMN IF NOT EXISTS kra_pin_enc      TEXT,
    ADD COLUMN IF NOT EXISTS bank_account_enc TEXT,
    ADD COLUMN IF NOT EXISTS mpesa_number_enc TEXT;

ALTER TABLE canonical_customers
    ADD COLUMN IF NOT EXISTS tax_number_enc   TEXT;

ALTER TABLE user_sessions
    ADD COLUMN IF NOT EXISTS device_fp_enc    TEXT;

-- Consent tracking
CREATE TABLE IF NOT EXISTS consent_records (
    consent_id      UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT        NOT NULL,
    user_id         TEXT        NOT NULL,
    consent_type    TEXT        NOT NULL, -- data_processing|marketing|analytics|third_party|cookies
    version         TEXT        NOT NULL, -- policy version user consented to
    granted         BOOLEAN     NOT NULL,
    ip_address      TEXT,
    user_agent      TEXT,
    granted_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    revoked_at      TIMESTAMPTZ,
    expires_at      TIMESTAMPTZ
);
CREATE INDEX idx_consent_user   ON consent_records(tenant_id, user_id);
CREATE INDEX idx_consent_active ON consent_records(tenant_id, consent_type, granted)
    WHERE granted = TRUE AND revoked_at IS NULL;

-- Legal hold
CREATE TABLE IF NOT EXISTS legal_holds (
    hold_id         UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT        NOT NULL,
    name            TEXT        NOT NULL,
    description     TEXT,
    scope           JSONB       NOT NULL DEFAULT '{}', -- {entity_types, date_range, user_ids}
    status          TEXT        NOT NULL DEFAULT 'active', -- active|released
    placed_by       TEXT        NOT NULL,
    placed_at       TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    released_by     TEXT,
    released_at     TIMESTAMPTZ,
    legal_reference TEXT
);

-- Data retention policies
CREATE TABLE IF NOT EXISTS data_retention_policies (
    policy_id       UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT        NOT NULL,
    entity_type     TEXT        NOT NULL,
    retention_days  INT         NOT NULL,
    action          TEXT        NOT NULL DEFAULT 'delete', -- delete|anonymize|archive
    is_active       BOOLEAN     NOT NULL DEFAULT TRUE,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(tenant_id, entity_type)
);

-- Backup audit log
CREATE TABLE IF NOT EXISTS backup_audit_log (
    backup_id       UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    backup_type     TEXT        NOT NULL, -- full|incremental|pitr
    status          TEXT        NOT NULL, -- started|completed|failed|restored
    size_bytes      BIGINT,
    storage_path    TEXT,
    encrypted       BOOLEAN     NOT NULL DEFAULT TRUE,
    checksum        TEXT,
    started_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    completed_at    TIMESTAMPTZ,
    restored_at     TIMESTAMPTZ,
    restored_by     TEXT,
    notes           TEXT
);
