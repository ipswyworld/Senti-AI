-- migrations/20250101000049_identity_graph.sql
--
-- SENTI_TODO.md Track 2 [AI/LLM Infrastructure] #61: Identity Graph -
-- genuinely new (confirmed: no identity_graph/identity_resolution table
-- existed anywhere in migrations/ before this one). identity_clusters
-- is the canonical "this is one real person/business" anchor;
-- identity_records holds every raw record from every source system,
-- each linked to the cluster it was resolved into (or NULL if it's a
-- fuzzy-only candidate awaiting human review, per core::identity_graph::
-- match_records' own documented "fuzzy match doesn't auto-merge" rule).

CREATE TABLE IF NOT EXISTS identity_clusters (
    cluster_id   UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id     TEXT        NOT NULL,
    display_name    TEXT,
    created_at        TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS identity_records (
    record_id       UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id         TEXT        NOT NULL,
    cluster_id          UUID        REFERENCES identity_clusters(cluster_id) ON DELETE SET NULL,
    source_system         TEXT        NOT NULL,
    source_ref               TEXT        NOT NULL,
    full_name                   TEXT,
    phone                          TEXT,
    national_id                       TEXT,
    kra_pin                              TEXT,
    email                                   TEXT,
    -- How this record was resolved: exact_national_id|exact_kra_pin|
    -- exact_phone|exact_email|fuzzy_name|new_cluster - the real audit
    -- trail for why a record ended up where it did, not just the
    -- end state.
    match_strength                            TEXT,
    matched_against_record_id                    UUID,
    needs_review                                    BOOLEAN     NOT NULL DEFAULT FALSE,
    created_at                                         TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_identity_records_tenant ON identity_records(tenant_id, cluster_id);
CREATE INDEX idx_identity_records_review ON identity_records(tenant_id, needs_review) WHERE needs_review = TRUE;

ALTER TABLE identity_clusters ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS tenant_isolation ON identity_clusters;
CREATE POLICY tenant_isolation ON identity_clusters
    AS RESTRICTIVE FOR ALL TO app_user
    USING (tenant_id = current_tenant_id())
    WITH CHECK (tenant_id = current_tenant_id());
DROP POLICY IF EXISTS bypass_rls ON identity_clusters;
CREATE POLICY bypass_rls ON identity_clusters
    AS PERMISSIVE FOR ALL TO senti_rls_bypass USING (TRUE) WITH CHECK (TRUE);

ALTER TABLE identity_records ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS tenant_isolation ON identity_records;
CREATE POLICY tenant_isolation ON identity_records
    AS RESTRICTIVE FOR ALL TO app_user
    USING (tenant_id = current_tenant_id())
    WITH CHECK (tenant_id = current_tenant_id());
DROP POLICY IF EXISTS bypass_rls ON identity_records;
CREATE POLICY bypass_rls ON identity_records
    AS PERMISSIVE FOR ALL TO senti_rls_bypass USING (TRUE) WITH CHECK (TRUE);

GRANT SELECT, INSERT, UPDATE ON ALL TABLES IN SCHEMA public TO app_user;
GRANT USAGE ON ALL SEQUENCES IN SCHEMA public TO app_user;
