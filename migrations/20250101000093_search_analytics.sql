-- migrations/20250101000093_search_analytics.sql
--
-- Search audit gap (task #327): universal_search.rs had no record of what
-- people actually searched for or whether they found anything — a
-- zero-result query is exactly the signal that tells you what content or
-- indexing is missing, and it was being thrown away on every request.
CREATE TABLE IF NOT EXISTS search_query_log (
    log_id          BIGSERIAL   PRIMARY KEY,
    user_hash       TEXT,
    tenant_id       TEXT,
    query           TEXT        NOT NULL,
    result_count    INT         NOT NULL,
    sources_matched TEXT[]      NOT NULL DEFAULT '{}',
    searched_at     TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_search_query_log_zero_results
    ON search_query_log(tenant_id, searched_at DESC) WHERE result_count = 0;
CREATE INDEX IF NOT EXISTS idx_search_query_log_time
    ON search_query_log(searched_at DESC);

ALTER TABLE search_query_log ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS tenant_isolation ON search_query_log;
CREATE POLICY tenant_isolation ON search_query_log
    AS RESTRICTIVE FOR ALL TO app_user
    USING (tenant_id IS NULL OR tenant_id = current_tenant_id())
    WITH CHECK (tenant_id IS NULL OR tenant_id = current_tenant_id());
DROP POLICY IF EXISTS bypass_rls ON search_query_log;
CREATE POLICY bypass_rls ON search_query_log AS PERMISSIVE FOR ALL TO senti_rls_bypass USING (TRUE) WITH CHECK (TRUE);

GRANT SELECT, INSERT, UPDATE ON ALL TABLES IN SCHEMA public TO app_user;
GRANT USAGE ON ALL SEQUENCES IN SCHEMA public TO app_user;
