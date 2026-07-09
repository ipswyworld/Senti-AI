-- migrations/20250101000037_collaboration_edit_log.sql
--
-- Deepens AI-native Collaboration (Track 2 Wave 5's presence-only first
-- slice) with an append-only edit/comment log per artifact — the
-- backlog's "tracking who-changed-what/pending approvals/conflicts"
-- language, still short of real-time multi-party co-editing (which needs
-- a CRDT/OT sync layer not built here) but a genuine step beyond
-- presence-awareness alone: a durable history of what changed, who
-- changed it, and what's still pending resolution.

CREATE TABLE IF NOT EXISTS artifact_edit_log (
    entry_id        UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT        NOT NULL,
    artifact_ref     TEXT        NOT NULL,
    user_hash        TEXT        NOT NULL,
    entry_type       TEXT        NOT NULL DEFAULT 'comment', -- comment|suggestion|change|approval_request
    content          TEXT        NOT NULL,
    -- For suggestion/change entries: what field/section this touches, so
    -- a conflicting concurrent edit to the SAME field can be surfaced
    -- (append-only log + this pointer is how "conflict" is detected here,
    -- rather than real-time operational transform).
    target_field     TEXT,
    resolved         BOOLEAN     NOT NULL DEFAULT FALSE,
    resolved_by      TEXT,
    resolved_at      TIMESTAMPTZ,
    created_at       TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_artifact_edit_log_ref ON artifact_edit_log(tenant_id, artifact_ref, created_at DESC);

ALTER TABLE artifact_edit_log ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS tenant_isolation ON artifact_edit_log;
CREATE POLICY tenant_isolation ON artifact_edit_log
    AS RESTRICTIVE FOR ALL TO app_user
    USING (tenant_id = current_tenant_id())
    WITH CHECK (tenant_id = current_tenant_id());
DROP POLICY IF EXISTS bypass_rls ON artifact_edit_log;
CREATE POLICY bypass_rls ON artifact_edit_log AS PERMISSIVE FOR ALL TO senti_rls_bypass USING (TRUE) WITH CHECK (TRUE);

GRANT SELECT, INSERT, UPDATE ON ALL TABLES IN SCHEMA public TO app_user;
GRANT USAGE ON ALL SEQUENCES IN SCHEMA public TO app_user;
