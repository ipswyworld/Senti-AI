-- migrations/20250101000107_cell_registry.sql
--
-- Cell architecture gap closed (task #356): blast-radius isolation for a
-- billions-of-users target. `cells` is the real inventory of independent
-- deployment slices (see infrastructure/terraform/modules/cell); today
-- there is exactly one real cell (the single existing deployment,
-- backfilled below as 'default') - this is honest about that, the same
-- way tenant_shard_map (#355) backfills every tenant onto the one real
-- shard that exists.
--
-- shard_cell_map ties a shard (tenant_shard_map.shard_id) to the cell
-- that owns it, rather than duplicating a cell_id column onto every
-- tenant row - a cell owns a set of shards, not individual tenants
-- directly, so tenant -> shard -> cell stays a clean join instead of two
-- assignments that could drift out of sync with each other.
CREATE TABLE IF NOT EXISTS cells (
    cell_id       TEXT        PRIMARY KEY, -- e.g. 'default', 'ke-1', 'eu-1'
    region        TEXT        NOT NULL,
    status        TEXT        NOT NULL DEFAULT 'active', -- active|degraded|draining|offline
    capacity_max_tenants INT,
    last_health_check_at TIMESTAMPTZ,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS shard_cell_map (
    shard_id  INT  PRIMARY KEY,
    cell_id   TEXT NOT NULL REFERENCES cells(cell_id)
);

-- Real backfill: the one shard that exists (shard 0, per #355) belongs to
-- the one cell that exists (this deployment).
INSERT INTO cells (cell_id, region, status, last_health_check_at)
VALUES ('default', 'unspecified', 'active', NOW())
ON CONFLICT (cell_id) DO NOTHING;

INSERT INTO shard_cell_map (shard_id, cell_id)
VALUES (0, 'default')
ON CONFLICT (shard_id) DO NOTHING;

ALTER TABLE cells ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS bypass_rls ON cells;
CREATE POLICY bypass_rls ON cells AS PERMISSIVE FOR ALL TO senti_rls_bypass USING (TRUE) WITH CHECK (TRUE);

ALTER TABLE shard_cell_map ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS bypass_rls ON shard_cell_map;
CREATE POLICY bypass_rls ON shard_cell_map AS PERMISSIVE FOR ALL TO senti_rls_bypass USING (TRUE) WITH CHECK (TRUE);
