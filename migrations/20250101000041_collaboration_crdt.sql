-- migrations/20250101000041_collaboration_crdt.sql
--
-- AI-native Collaboration: real CRDT co-editing backend. Stores the full
-- encoded Yjs/yrs document state per artifact (simplest correct approach
-- for a first slice — not an append-only diff log). The append-only
-- edit log (artifact_edit_log) and presence tracking (artifact_presence)
-- from the earlier depth pass are UNCHANGED and complementary: presence
-- shows who's looking, the edit log shows discrete comments/suggestions,
-- and this CRDT document is the actual shared, live-editable content.

CREATE TABLE IF NOT EXISTS collaboration_documents (
    artifact_ref     TEXT        PRIMARY KEY,
    tenant_id        TEXT        NOT NULL,
    document_state   BYTEA       NOT NULL,
    updated_at       TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_collaboration_documents_tenant ON collaboration_documents(tenant_id);

ALTER TABLE collaboration_documents ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS tenant_isolation ON collaboration_documents;
CREATE POLICY tenant_isolation ON collaboration_documents
    AS RESTRICTIVE FOR ALL TO app_user
    USING (tenant_id = current_tenant_id())
    WITH CHECK (tenant_id = current_tenant_id());
DROP POLICY IF EXISTS bypass_rls ON collaboration_documents;
CREATE POLICY bypass_rls ON collaboration_documents AS PERMISSIVE FOR ALL TO senti_rls_bypass USING (TRUE) WITH CHECK (TRUE);

GRANT SELECT, INSERT, UPDATE ON ALL TABLES IN SCHEMA public TO app_user;
GRANT USAGE ON ALL SEQUENCES IN SCHEMA public TO app_user;
