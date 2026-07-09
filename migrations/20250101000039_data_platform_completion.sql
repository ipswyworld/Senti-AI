-- migrations/20250101000039_data_platform_completion.sql
--
-- Data Platform: the remaining 4 tractable pieces from the "built but
-- shallow" completion plan — key rotation status tracking, ETL/ELT job
-- registry, ML feature store registry, and institutional data-sharing
-- consent workflow. Cross-region replication remains explicitly
-- deferred (Track 3's own gating: no second-region commitment, no GCP
-- infra).

-- Key rotation registry: metadata/scheduling only. The actual master key
-- (core/api/src/security/envelope_encryption.rs) derives one HKDF-based
-- DEK per tenant with no existing key-versioning mechanism — rotating it
-- today is a big-bang operation (every derived DEK changes at once), not
-- a gradual per-key-version rotation. This table tracks rotation
-- SCHEDULE/HISTORY for audit/compliance purposes; it does not itself
-- implement a new key-versioning scheme in envelope_encryption.rs.
CREATE TABLE IF NOT EXISTS key_rotation_log (
    rotation_id     UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    key_scope       TEXT        NOT NULL DEFAULT 'master_key', -- master_key | pki_ca | pki_service_cert
    rotated_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    rotated_by      TEXT        NOT NULL,
    next_due_at     TIMESTAMPTZ,
    notes           TEXT
);

-- ETL/ELT job registry — declares pipeline runs and tracks their status;
-- does not reimplement the actual data-movement logic already scattered
-- across connectors (equity_jenga, kcb_buni, currency_worker, etc). Same
-- shape as backup_jobs (Track 2 Wave 6 depth pass).
CREATE TABLE IF NOT EXISTS data_pipeline_jobs (
    job_id          UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    pipeline_name   TEXT        NOT NULL, -- e.g. 'currency_rates_sync', 'bank_transaction_import'
    status          TEXT        NOT NULL DEFAULT 'running', -- running|completed|failed
    started_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    completed_at    TIMESTAMPTZ,
    rows_processed  BIGINT,
    error_message   TEXT
);
CREATE INDEX idx_data_pipeline_jobs_name ON data_pipeline_jobs(pipeline_name, started_at DESC);

-- ML feature store registry: a catalog extension (like data_catalog, but
-- for individual named features rather than whole datasets) — tracks
-- WHERE a feature comes from and how fresh it is, not a new compute
-- engine. A real feature computation still runs wherever it already runs
-- (Python workers, Rust fee formulas); this just registers it.
CREATE TABLE IF NOT EXISTS feature_definitions (
    feature_id       UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id        TEXT,       -- NULL = platform-wide feature (e.g. a shared credit-scoring feature)
    feature_name     TEXT        NOT NULL,
    description      TEXT,
    computation_source TEXT      NOT NULL, -- e.g. 'fee::credit_score', 'currency_worker.convert'
    source_dataset_id UUID        REFERENCES data_catalog(dataset_id),
    freshness_sla_hours INT       NOT NULL DEFAULT 24,
    last_computed_at  TIMESTAMPTZ,
    created_at        TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(tenant_id, feature_name)
);

-- Institutional data-sharing: consent-gated export/sharing-request
-- workflow (request -> tenant consent -> time-boxed signed export link).
-- Reuses existing envelope_encryption + integrations::storage rather than
-- inventing a new encryption/storage mechanism.
CREATE TABLE IF NOT EXISTS data_sharing_requests (
    request_id       UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id        TEXT        NOT NULL,
    requested_by     TEXT        NOT NULL, -- external party identifier (e.g. a bank/insurer's registered client id)
    dataset_id       UUID        REFERENCES data_catalog(dataset_id),
    purpose          TEXT        NOT NULL,
    status           TEXT        NOT NULL DEFAULT 'pending_consent', -- pending_consent|approved|denied|expired|fulfilled
    consented_by     TEXT,       -- the tenant user who granted consent
    consented_at     TIMESTAMPTZ,
    export_url       TEXT,       -- time-boxed signed link, once fulfilled
    export_expires_at TIMESTAMPTZ,
    created_at       TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_data_sharing_requests_tenant ON data_sharing_requests(tenant_id, status);

ALTER TABLE key_rotation_log ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS bypass_rls ON key_rotation_log;
CREATE POLICY bypass_rls ON key_rotation_log AS PERMISSIVE FOR ALL TO senti_rls_bypass USING (TRUE) WITH CHECK (TRUE);
DROP POLICY IF EXISTS read_all ON key_rotation_log;
CREATE POLICY read_all ON key_rotation_log AS PERMISSIVE FOR SELECT TO app_user USING (TRUE);

ALTER TABLE data_pipeline_jobs ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS bypass_rls ON data_pipeline_jobs;
CREATE POLICY bypass_rls ON data_pipeline_jobs AS PERMISSIVE FOR ALL TO senti_rls_bypass USING (TRUE) WITH CHECK (TRUE);
DROP POLICY IF EXISTS read_all ON data_pipeline_jobs;
CREATE POLICY read_all ON data_pipeline_jobs AS PERMISSIVE FOR SELECT TO app_user USING (TRUE);

ALTER TABLE feature_definitions ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS tenant_or_platform ON feature_definitions;
CREATE POLICY tenant_or_platform ON feature_definitions
    AS RESTRICTIVE FOR ALL TO app_user
    USING (tenant_id IS NULL OR tenant_id = current_tenant_id())
    WITH CHECK (tenant_id IS NULL OR tenant_id = current_tenant_id());
DROP POLICY IF EXISTS bypass_rls ON feature_definitions;
CREATE POLICY bypass_rls ON feature_definitions AS PERMISSIVE FOR ALL TO senti_rls_bypass USING (TRUE) WITH CHECK (TRUE);

ALTER TABLE data_sharing_requests ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS tenant_isolation ON data_sharing_requests;
CREATE POLICY tenant_isolation ON data_sharing_requests
    AS RESTRICTIVE FOR ALL TO app_user
    USING (tenant_id = current_tenant_id())
    WITH CHECK (tenant_id = current_tenant_id());
DROP POLICY IF EXISTS bypass_rls ON data_sharing_requests;
CREATE POLICY bypass_rls ON data_sharing_requests AS PERMISSIVE FOR ALL TO senti_rls_bypass USING (TRUE) WITH CHECK (TRUE);

GRANT SELECT, INSERT, UPDATE ON ALL TABLES IN SCHEMA public TO app_user;
GRANT USAGE ON ALL SEQUENCES IN SCHEMA public TO app_user;
