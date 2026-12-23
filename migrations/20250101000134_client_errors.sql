-- migrations/20250101000134_client_errors.sql
--
-- A-20: crashes and errors reported by the mobile apps. One row per distinct problem per release, counted, so a
-- crash loop on one phone cannot fill the table. No user identifier is stored; the apps remove tokens, phone
-- numbers and other long digit runs before sending, and the server does it again.

CREATE TABLE IF NOT EXISTS client_errors (
    app            TEXT        NOT NULL,
    release        TEXT        NOT NULL DEFAULT '',
    -- sha256 of app, name, message and first stack frame, computed by the server.
    fingerprint    TEXT        NOT NULL,
    level          TEXT        NOT NULL CHECK (level IN ('fatal', 'error', 'warning')),
    name           TEXT        NOT NULL,
    message        TEXT        NOT NULL,
    stack          TEXT,
    seen_count     BIGINT      NOT NULL DEFAULT 1,
    first_seen_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    last_seen_at   TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (app, release, fingerprint)
);
CREATE INDEX IF NOT EXISTS idx_client_errors_recent ON client_errors (last_seen_at DESC);
CREATE INDEX IF NOT EXISTS idx_client_errors_first ON client_errors (first_seen_at DESC);

-- Staff-only: no app_user policy, so a customer connection sees nothing.
ALTER TABLE client_errors ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS bypass_rls ON client_errors;
CREATE POLICY bypass_rls ON client_errors AS PERMISSIVE FOR ALL TO senti_rls_bypass USING (TRUE) WITH CHECK (TRUE);
