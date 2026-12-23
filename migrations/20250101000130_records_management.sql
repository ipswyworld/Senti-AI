-- migrations/20250101000130_records_management.sql
--
-- Phase 12 (docs/architecture/new_additions.md): company records and the financial knowledge vault.
--
-- Separate from `documents` on purpose: a `documents` row is private to the person who uploaded it for a chat
-- (row-level policy on user_hash), while a record belongs to the workspace and outlives whoever filed it.
--   space = 'operational'  invoices, contracts, statements: things that happened
--   space = 'knowledge'    policies, tax guidance, procedures: things people look up

CREATE TABLE IF NOT EXISTS records (
    record_id        UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id        TEXT        NOT NULL,
    space            TEXT        NOT NULL DEFAULT 'operational' CHECK (space IN ('operational', 'knowledge')),
    title            TEXT        NOT NULL,
    folder_path      TEXT        NOT NULL DEFAULT '/',
    document_type    TEXT        NOT NULL DEFAULT 'other',
    department       TEXT,
    financial_year   INT,
    status           TEXT        NOT NULL DEFAULT 'draft' CHECK (status IN ('draft', 'review', 'approved', 'archived')),
    -- Manager or higher (or the person who filed it) only.
    confidential     BOOLEAN     NOT NULL DEFAULT FALSE,
    current_version  INT         NOT NULL DEFAULT 1,
    owner_hash       TEXT        NOT NULL,
    checked_out_by   TEXT,
    checked_out_at   TIMESTAMPTZ,
    retain_until     DATE,
    legal_hold       BOOLEAN     NOT NULL DEFAULT FALSE,
    legal_hold_note  TEXT,
    linked_type      TEXT        CHECK (linked_type IN ('sales_invoice', 'supplier_invoice', 'purchase_order')),
    linked_id        UUID,
    -- What the filing step read from the text: {document_type, confidence, reference, date, total}
    extracted        JSONB       NOT NULL DEFAULT '{}',
    approved_by      TEXT,
    approved_at      TIMESTAMPTZ,
    created_at       TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at       TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CHECK ((linked_type IS NULL) = (linked_id IS NULL))
);
CREATE INDEX IF NOT EXISTS idx_records_browse ON records (tenant_id, space, folder_path, updated_at DESC);
CREATE INDEX IF NOT EXISTS idx_records_link ON records (tenant_id, linked_type, linked_id) WHERE linked_id IS NOT NULL;

-- Versions are only ever added. storage_key is unique, so no upload can overwrite an earlier one.
CREATE TABLE IF NOT EXISTS record_versions (
    record_id       UUID        NOT NULL REFERENCES records(record_id) ON DELETE CASCADE,
    version         INT         NOT NULL,
    tenant_id       TEXT        NOT NULL,
    filename        TEXT        NOT NULL,
    mime_type       TEXT        NOT NULL,
    size_bytes      BIGINT      NOT NULL,
    sha256          TEXT        NOT NULL,
    storage_key     TEXT        NOT NULL UNIQUE,
    storage_bucket  TEXT,
    text_content    TEXT,
    note            TEXT,
    uploaded_by     TEXT        NOT NULL,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (record_id, version)
);
-- left(): one tsvector is limited to 1 MB, and an index error would refuse the upload.
CREATE INDEX IF NOT EXISTS idx_record_versions_text
    ON record_versions USING GIN (to_tsvector('simple', left(COALESCE(text_content, ''), 200000)));

CREATE TABLE IF NOT EXISTS record_events (
    event_id     UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    -- No foreign key: the trail of a deleted record stays.
    record_id    UUID        NOT NULL,
    tenant_id    TEXT        NOT NULL,
    action       TEXT        NOT NULL,
    detail       JSONB       NOT NULL DEFAULT '{}',
    actor        TEXT        NOT NULL,
    occurred_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_record_events ON record_events (tenant_id, record_id, occurred_at DESC);

DO $$
DECLARE t TEXT;
BEGIN
    FOREACH t IN ARRAY ARRAY['records', 'record_versions', 'record_events'] LOOP
        EXECUTE format('ALTER TABLE %I ENABLE ROW LEVEL SECURITY', t);
        EXECUTE format('DROP POLICY IF EXISTS tenant_isolation ON %I', t);
        EXECUTE format('CREATE POLICY tenant_isolation ON %I AS RESTRICTIVE FOR ALL TO app_user
                        USING (tenant_id = current_tenant_id()) WITH CHECK (tenant_id = current_tenant_id())', t);
        EXECUTE format('DROP POLICY IF EXISTS app_user_permissive ON %I', t);
        EXECUTE format('CREATE POLICY app_user_permissive ON %I AS PERMISSIVE FOR ALL TO app_user USING (TRUE) WITH CHECK (TRUE)', t);
        EXECUTE format('DROP POLICY IF EXISTS bypass_rls ON %I', t);
        EXECUTE format('CREATE POLICY bypass_rls ON %I AS PERMISSIVE FOR ALL TO senti_rls_bypass USING (TRUE) WITH CHECK (TRUE)', t);
    END LOOP;
END $$;
GRANT SELECT, INSERT, UPDATE, DELETE ON records, record_versions TO app_user;
GRANT SELECT, INSERT ON record_events TO app_user;
