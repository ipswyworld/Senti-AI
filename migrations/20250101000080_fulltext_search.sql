-- Real full-text search (audit gap: "Search Index PARTIAL - ILIKE only,
-- self-documented"; "Full-Text Search MISSING as full-text"). Postgres
-- already has real, native full-text search (tsvector/GIN + ranking) -
-- no new infrastructure needed, just using what's already there instead
-- of ILIKE substring scans. Scoped to the two tables universal_search.rs
-- searches that hold real free-text CONTENT (decision rationale,
-- knowledge article bodies) - the other four tables it searches
-- (compliance_cases, customer_onboarding, kg_entities) hold short
-- reference/name fields where ILIKE prefix/substring matching is
-- already the right tool, not a document-ranking problem.
ALTER TABLE decision_log ADD COLUMN IF NOT EXISTS search_vector tsvector
    GENERATED ALWAYS AS (to_tsvector('english', coalesce(title, '') || ' ' || coalesce(description, ''))) STORED;
CREATE INDEX IF NOT EXISTS idx_decision_log_fts ON decision_log USING gin(search_vector);

ALTER TABLE knowledge_hub_articles ADD COLUMN IF NOT EXISTS search_vector tsvector
    GENERATED ALWAYS AS (to_tsvector('english', coalesce(title, '') || ' ' || coalesce(body, ''))) STORED;
CREATE INDEX IF NOT EXISTS idx_knowledge_hub_articles_fts ON knowledge_hub_articles USING gin(search_vector);
