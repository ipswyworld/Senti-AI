-- Documents
CREATE TABLE IF NOT EXISTS documents (
    doc_id         UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    user_hash      TEXT         NOT NULL,
    thread_id      UUID         REFERENCES threads(thread_id) ON DELETE SET NULL,
    filename       TEXT         NOT NULL,
    mime_type      TEXT         NOT NULL,
    storage_path   TEXT         NOT NULL,
    extracted_text TEXT,
    size_bytes     BIGINT       NOT NULL DEFAULT 0,
    status         TEXT         NOT NULL DEFAULT 'processing',
    created_at     TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_docs_user
    ON documents(user_hash, created_at DESC);
CREATE INDEX IF NOT EXISTS idx_docs_thread
    ON documents(thread_id);

-- Tasks (approval state machine)
CREATE TABLE IF NOT EXISTS tasks (
    task_id        UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    user_hash      TEXT         NOT NULL,
    tenant_id      TEXT,
    thread_id      UUID         REFERENCES threads(thread_id),
    task_type      TEXT         NOT NULL,
    status         TEXT         NOT NULL DEFAULT 'pending',
    priority       INT          NOT NULL DEFAULT 5,
    payload        JSONB        NOT NULL DEFAULT '{}',
    result         JSONB,
    requires_role  TEXT         NOT NULL DEFAULT 'approver',
    approved_by    TEXT,
    rejection_note TEXT,
    expires_at     TIMESTAMPTZ  NOT NULL DEFAULT NOW() + INTERVAL '72 hours',
    created_at     TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    updated_at     TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_tasks_tenant_status
    ON tasks(tenant_id, status, priority DESC);
CREATE INDEX IF NOT EXISTS idx_tasks_user
    ON tasks(user_hash, created_at DESC);
