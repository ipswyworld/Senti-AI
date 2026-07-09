-- migrations/20250101000036_data_platform_depth.sql
--
-- Deepens the Data Platform subsystem (Track 2 Wave 6's catalog +
-- quality-check first slice) with schema evolution tracking and a
-- backup/DR job status registry — two of the concrete gaps named in the
-- Data Platform backlog item ("schema evolution, backup/DR... catalog+
-- lineage") beyond what the first slice covered.

-- Schema evolution: every time a data_catalog entry's schema_definition
-- changes, snapshot the prior version here before overwriting it, so
-- "what did this dataset's schema look like 6 months ago" is answerable.
CREATE TABLE IF NOT EXISTS data_catalog_schema_versions (
    version_id      UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    dataset_id      UUID        NOT NULL REFERENCES data_catalog(dataset_id) ON DELETE CASCADE,
    schema_definition JSONB     NOT NULL,
    changed_by      TEXT,
    change_summary  TEXT,
    recorded_at     TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_schema_versions_dataset ON data_catalog_schema_versions(dataset_id, recorded_at DESC);

-- Backup/DR job status registry. This tracks the STATUS of backup runs
-- (whatever actually performs the backup — a cron job invoking pg_dump,
-- a managed cloud snapshot service, etc. — records its result here);
-- it does not itself perform backups. That execution layer is a separate,
-- infra-level piece not built in this pass.
CREATE TABLE IF NOT EXISTS backup_jobs (
    job_id          UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    scope           TEXT        NOT NULL, -- e.g. 'postgres_full', 'clickhouse_full', dataset_id as text for a partial backup
    status          TEXT        NOT NULL DEFAULT 'running', -- running|completed|failed
    started_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    completed_at    TIMESTAMPTZ,
    size_bytes      BIGINT,
    storage_location TEXT,
    retention_until  TIMESTAMPTZ,
    error_message    TEXT
);
CREATE INDEX idx_backup_jobs_status ON backup_jobs(status, started_at DESC);

-- Both are platform-wide (no tenant scoping — this is operational/infra
-- metadata about the platform itself, not tenant business data), so RLS
-- here is bypass-only, consistent with jurisdiction_rules' pattern.
ALTER TABLE data_catalog_schema_versions ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS bypass_rls ON data_catalog_schema_versions;
CREATE POLICY bypass_rls ON data_catalog_schema_versions AS PERMISSIVE FOR ALL TO senti_rls_bypass USING (TRUE) WITH CHECK (TRUE);
DROP POLICY IF EXISTS read_all ON data_catalog_schema_versions;
CREATE POLICY read_all ON data_catalog_schema_versions AS PERMISSIVE FOR SELECT TO app_user USING (TRUE);

ALTER TABLE backup_jobs ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS bypass_rls ON backup_jobs;
CREATE POLICY bypass_rls ON backup_jobs AS PERMISSIVE FOR ALL TO senti_rls_bypass USING (TRUE) WITH CHECK (TRUE);
DROP POLICY IF EXISTS read_all ON backup_jobs;
CREATE POLICY read_all ON backup_jobs AS PERMISSIVE FOR SELECT TO app_user USING (TRUE);

GRANT SELECT, INSERT, UPDATE ON ALL TABLES IN SCHEMA public TO app_user;
GRANT USAGE ON ALL SEQUENCES IN SCHEMA public TO app_user;
