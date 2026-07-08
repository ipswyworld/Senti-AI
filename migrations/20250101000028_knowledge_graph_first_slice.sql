-- migrations/20250101000028_knowledge_graph_first_slice.sql
--
-- Track 2 Wave 1.7: Knowledge Graph — first slice.
--
-- Confirmed genuinely greenfield before this migration: `intelligence/
-- knowledge_graph/` is empty, and — contrary to what an earlier research
-- pass into this Track 2 plan assumed — `knowledge/kag/{knowledge_graph,
-- ontology,traversal_engine}/`, `knowledge/graph/`, `knowledge/dag/*`, and
-- `knowledge/cag/*` are ALSO all completely empty directories. The only
-- real content anywhere under `knowledge/` is
-- `knowledge/ingestion/data_pipeline/config.py` — a web-scraping/training-
-- corpus config (source URLs, rate limits, finance keyword lists,
-- SUPERPACK_DOMAINS) for Track 4's Shujaa training data, not any kind of
-- existing graph engine. There was nothing here to "consolidate" — this
-- is a from-scratch build, corrected from the plan's original framing.
--
-- Generic entity/relationship model (not finance-specific) so World Model
-- (Track 2 Wave 3.18), Company Memory (Wave 3.22), Sentinel's graph engine
-- (Wave 3.23), and Superpacks (Wave 3.17) can all build their own
-- specialized views on top of the same underlying graph rather than each
-- inventing a separate one.

CREATE TABLE IF NOT EXISTS kg_entities (
    entity_id       UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT        NOT NULL,
    entity_type     TEXT        NOT NULL,  -- e.g. person|business|tax_rule|regulation|instrument|account|market_symbol — open vocabulary, not an enum, since new domains introduce new types over time
    name            TEXT        NOT NULL,
    -- Stable dedup key within (tenant_id, entity_type) — e.g. a KRA PIN
    -- for a business entity, an ISIN for an instrument. Nullable because
    -- not every entity type has an obvious natural key.
    canonical_key   TEXT,
    properties      JSONB       NOT NULL DEFAULT '{}',
    source          TEXT,       -- where this entity came from (a doc, a tool call, manual entry)
    confidence      REAL        NOT NULL DEFAULT 1.0,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_kg_entities_tenant_type ON kg_entities(tenant_id, entity_type);
CREATE UNIQUE INDEX idx_kg_entities_canonical ON kg_entities(tenant_id, entity_type, canonical_key) WHERE canonical_key IS NOT NULL;

CREATE TABLE IF NOT EXISTS kg_relationships (
    relationship_id  UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id        TEXT        NOT NULL,
    from_entity_id   UUID        NOT NULL REFERENCES kg_entities(entity_id) ON DELETE CASCADE,
    to_entity_id     UUID        NOT NULL REFERENCES kg_entities(entity_id) ON DELETE CASCADE,
    relationship_type TEXT       NOT NULL, -- e.g. owns|employs|guarantees|subject_to|located_in|correlates_with
    properties       JSONB       NOT NULL DEFAULT '{}',
    source           TEXT,
    confidence       REAL        NOT NULL DEFAULT 1.0,
    created_at       TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_kg_rel_tenant_from ON kg_relationships(tenant_id, from_entity_id);
CREATE INDEX idx_kg_rel_tenant_to   ON kg_relationships(tenant_id, to_entity_id);
CREATE INDEX idx_kg_rel_type        ON kg_relationships(tenant_id, relationship_type);

ALTER TABLE kg_entities      ENABLE ROW LEVEL SECURITY;
ALTER TABLE kg_relationships ENABLE ROW LEVEL SECURITY;

DO $policies$ DECLARE
    tbl TEXT;
    tbls TEXT[] := ARRAY['kg_entities', 'kg_relationships'];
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
