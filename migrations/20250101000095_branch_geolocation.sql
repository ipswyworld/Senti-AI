-- migrations/20250101000095_branch_geolocation.sql
--
-- Geographic audit gap (task #330): branches had only a free-text `region`
-- label, never used in any query beyond an exact-match filter — no
-- coordinates anywhere, confirmed by grep before this migration. This adds
-- real latitude/longitude columns, set directly by the branch admin at
-- creation (no live geocoding call — this codebase has no geocoding API
-- credentials, so building against one would be exactly the kind of
-- fabricated integration the "no scaffolding" rule rejects; accepting
-- real, operator-supplied coordinates is honest and immediately useful).
ALTER TABLE branches
    ADD COLUMN IF NOT EXISTS latitude  DOUBLE PRECISION,
    ADD COLUMN IF NOT EXISTS longitude DOUBLE PRECISION;

ALTER TABLE branches
    ADD CONSTRAINT branches_lat_range CHECK (latitude  IS NULL OR (latitude  BETWEEN -90  AND 90));
ALTER TABLE branches
    ADD CONSTRAINT branches_lng_range CHECK (longitude IS NULL OR (longitude BETWEEN -180 AND 180));

CREATE INDEX IF NOT EXISTS idx_branches_geo ON branches(latitude, longitude)
    WHERE latitude IS NOT NULL AND longitude IS NOT NULL;
