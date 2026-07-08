-- migrations/20250101000023_retention_execution.sql
--
-- Track 1 Phase 5.20: supporting tables for the retention policy
-- execution engine (core/api/src/compliance/retention.rs).
--
-- `retention_sweep_log` — audit trail of every sweep run: which policy
-- fired, what action, how many rows affected, when. Itself
-- compliance-relevant evidence ("we did in fact delete this data on
-- schedule per policy X").
--
-- `retention_archive_log` — destination for the `archive` action: a JSON
-- snapshot of each archived row, taken immediately before the original
-- row is deleted from its source table.

CREATE TABLE IF NOT EXISTS retention_sweep_log (
    sweep_log_id    UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT        NOT NULL,
    entity_type     TEXT        NOT NULL,
    action          TEXT        NOT NULL, -- delete|anonymize|archive
    rows_affected   BIGINT      NOT NULL DEFAULT 0,
    swept_at        TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_retention_sweep_tenant ON retention_sweep_log(tenant_id, entity_type, swept_at DESC);

CREATE TABLE IF NOT EXISTS retention_archive_log (
    archive_id      UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT        NOT NULL,
    entity_type     TEXT        NOT NULL,
    entity_id       TEXT        NOT NULL, -- original row's PK, stringified (PK column varies by source table)
    snapshot        JSONB       NOT NULL, -- full row_to_json() snapshot taken immediately before delete
    archived_at     TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_retention_archive_tenant ON retention_archive_log(tenant_id, entity_type, archived_at DESC);
CREATE INDEX idx_retention_archive_entity ON retention_archive_log(entity_type, entity_id);

-- Both are tenant-scoped audit tables — same RLS pattern as everywhere
-- else in this schema (see 20250101000022_rls_coverage_remediation.sql).
ALTER TABLE retention_sweep_log    ENABLE ROW LEVEL SECURITY;
ALTER TABLE retention_archive_log  ENABLE ROW LEVEL SECURITY;

DO $policies$ DECLARE
    tbl TEXT;
    tbls TEXT[] := ARRAY['retention_sweep_log', 'retention_archive_log'];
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
