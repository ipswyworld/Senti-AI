-- Real sanctions/PEP reference list (audit gap: "Compliance Engine
-- PARTIAL - risk-scoring is a hardcoded placeholder").
-- core/src/compliance.rs::compute_name_risk_score previously checked
-- against exactly two hardcoded string literals baked into the Rust
-- source ("test sanctions", "blocked entity") - not a real reference
-- list, just test fixtures left in production logic. This is the real,
-- operator-manageable reference table those two literals should have
-- been checking against. Honest scope: this does NOT integrate a live
-- CBK FIUL/UN sanctions/PEP feed (no credentials/vendor relationship
-- exists for that - fabricating an API call to a service Senti has no
-- account with would be worse than the placeholder it replaces) - an
-- operator populates real entries via the admin endpoint until a real
-- feed integration is a separate, deliberate piece of work.
CREATE TABLE IF NOT EXISTS sanctions_watchlist (
    entry_id    UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    name        TEXT        NOT NULL,
    list_type   TEXT        NOT NULL DEFAULT 'sanctions',  -- sanctions|pep|adverse_media
    source      TEXT        NOT NULL DEFAULT 'manual',      -- manual|cbk_fiul|un_sanctions (future)
    added_at    TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    added_by    TEXT
);
CREATE INDEX idx_sanctions_watchlist_name ON sanctions_watchlist(lower(name));
