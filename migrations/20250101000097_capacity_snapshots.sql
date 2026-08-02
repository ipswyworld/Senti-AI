-- migrations/20250101000097_capacity_snapshots.sql
--
-- Operations audit gap (task #334): the DR runbook's own capacity-planning
-- section is flagged as "unmeasured" (docs/runbooks/disaster_recovery.md)
-- and grep confirmed no capacity-planning module existed anywhere in
-- core/api/src. This table stores real point-in-time Postgres capacity
-- snapshots (DB size, connection usage, largest tables) so growth can be
-- computed from real history instead of a single unmeasured guess.
CREATE TABLE IF NOT EXISTS capacity_snapshots (
    snapshot_id       BIGSERIAL   PRIMARY KEY,
    db_size_bytes     BIGINT      NOT NULL,
    active_connections INT        NOT NULL,
    max_connections    INT        NOT NULL,
    largest_tables     JSONB      NOT NULL DEFAULT '[]', -- [{table, size_bytes}]
    captured_at        TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_capacity_snapshots_time ON capacity_snapshots(captured_at DESC);

ALTER TABLE capacity_snapshots ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS read_all ON capacity_snapshots;
CREATE POLICY read_all ON capacity_snapshots AS PERMISSIVE FOR SELECT TO app_user USING (TRUE);
DROP POLICY IF EXISTS insert_all ON capacity_snapshots;
CREATE POLICY insert_all ON capacity_snapshots AS PERMISSIVE FOR INSERT TO app_user WITH CHECK (TRUE);
DROP POLICY IF EXISTS bypass_rls ON capacity_snapshots;
CREATE POLICY bypass_rls ON capacity_snapshots AS PERMISSIVE FOR ALL TO senti_rls_bypass USING (TRUE) WITH CHECK (TRUE);

GRANT SELECT, INSERT, UPDATE ON ALL TABLES IN SCHEMA public TO app_user;
GRANT USAGE ON ALL SEQUENCES IN SCHEMA public TO app_user;
