-- Enable pgcrypto for gen_random_uuid()
CREATE EXTENSION IF NOT EXISTS pgcrypto;

-- Users
CREATE TABLE IF NOT EXISTS users (
    user_hash   TEXT        PRIMARY KEY,
    tier        TEXT        NOT NULL DEFAULT 'personal',
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    is_active   BOOLEAN     NOT NULL DEFAULT TRUE
);

-- User memory (structured domain facts)
-- UNIQUE on user_hash so ON CONFLICT works
CREATE TABLE IF NOT EXISTS user_memory (
    id              BIGSERIAL    PRIMARY KEY,
    user_hash       TEXT         NOT NULL UNIQUE,  -- ← UNIQUE added
    core_facts      JSONB        NOT NULL DEFAULT '{}',
    active_workflow_json TEXT,
    updated_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_user_memory_hash
    ON user_memory(user_hash);

-- Threads (persistent chat)
CREATE TABLE IF NOT EXISTS threads (
    thread_id       UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    user_hash       TEXT         NOT NULL,
    tenant_id       TEXT,
    thread_type     TEXT         NOT NULL DEFAULT 'chat',
    title           TEXT,
    status          TEXT         NOT NULL DEFAULT 'active',
    context_summary TEXT,
    summary_version INT          NOT NULL DEFAULT 0,
    created_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    last_active_at  TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_threads_user
    ON threads(user_hash, last_active_at DESC);

-- Messages
CREATE TABLE IF NOT EXISTS messages (
    message_id      UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    thread_id       UUID         NOT NULL REFERENCES threads(thread_id)
                                 ON DELETE CASCADE,
    role            TEXT         NOT NULL CHECK (role IN ('user','assistant','system')),
    content         TEXT         NOT NULL,
    structured_json JSONB,
    intent          TEXT,
    latency_ms      INT,
    created_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_messages_thread
    ON messages(thread_id, created_at);

-- Audit log (append-only — no DELETE, no UPDATE)
CREATE TABLE IF NOT EXISTS audit_log (
    id              BIGSERIAL    PRIMARY KEY,
    request_id      UUID         NOT NULL,
    user_hash       TEXT,
    tenant_id       TEXT,
    action          TEXT         NOT NULL,
    source          TEXT,
    pipeline_id     TEXT,
    tier_used       TEXT,
    experts_used    TEXT,
    metadata_json   JSONB,
    created_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_audit_request
    ON audit_log(request_id);
CREATE INDEX IF NOT EXISTS idx_audit_user
    ON audit_log(user_hash, created_at DESC);

-- Decision records (Tier 3 memory, append-only)
CREATE TABLE IF NOT EXISTS decision_records (
    id          UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    user_hash   TEXT         NOT NULL,
    tenant_id   TEXT,
    intent      TEXT         NOT NULL,
    inputs      JSONB        NOT NULL DEFAULT '{}',
    outputs     JSONB        NOT NULL DEFAULT '{}',
    source      TEXT         NOT NULL,
    created_at  TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_decisions_user
    ON decision_records(user_hash, intent, created_at DESC);
