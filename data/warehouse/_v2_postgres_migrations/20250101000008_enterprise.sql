-- Model registry
CREATE TABLE IF NOT EXISTS model_versions (
    model_id        UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    name            TEXT         NOT NULL,
    version         TEXT         NOT NULL,
    base_model      TEXT         NOT NULL,
    status          TEXT         NOT NULL DEFAULT 'staging',
    description     TEXT,
    accuracy        FLOAT4,
    latency_ms      INT,
    trained_on      INT,
    artifact_path   TEXT,
    promoted_at     TIMESTAMPTZ,
    created_by      TEXT,
    created_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    UNIQUE(name, version)
);

-- A/B tests
CREATE TABLE IF NOT EXISTS ab_tests (
    test_id         UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    name            TEXT         NOT NULL,
    description     TEXT,
    model_a_id      UUID         REFERENCES model_versions(model_id),
    model_b_id      UUID         REFERENCES model_versions(model_id),
    traffic_split   INT          NOT NULL DEFAULT 50,  -- % to model B
    status          TEXT         NOT NULL DEFAULT 'draft',
    metric          TEXT         NOT NULL DEFAULT 'accuracy',
    winner          TEXT,
    started_at      TIMESTAMPTZ,
    ended_at        TIMESTAMPTZ,
    created_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);

-- A/B test results per turn
CREATE TABLE IF NOT EXISTS ab_results (
    result_id       UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    test_id         UUID         NOT NULL REFERENCES ab_tests(test_id),
    variant         TEXT         NOT NULL,  -- 'A' | 'B'
    user_hash       TEXT         NOT NULL,
    query_hash      TEXT         NOT NULL,
    fee_used        BOOLEAN      NOT NULL,
    confidence      FLOAT4,
    latency_ms      INT,
    thumbs_up       BOOLEAN,
    created_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);

-- Human review queue
CREATE TABLE IF NOT EXISTS review_queue (
    review_id       UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    user_hash       TEXT         NOT NULL,
    query_text      TEXT         NOT NULL,
    response_text   TEXT         NOT NULL,
    category        TEXT         NOT NULL DEFAULT 'flagged',
    flag_reason     TEXT,
    priority        TEXT         NOT NULL DEFAULT 'normal',
    status          TEXT         NOT NULL DEFAULT 'pending',
    reviewer_id     TEXT,
    reviewer_notes  TEXT,
    resolved_at     TIMESTAMPTZ,
    created_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_review_status ON review_queue(status, priority, created_at);

-- User feedback / NPS
CREATE TABLE IF NOT EXISTS user_feedback (
    feedback_id     UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    user_hash       TEXT         NOT NULL,
    feedback_type   TEXT         NOT NULL DEFAULT 'nps',
    score           INT,
    comment         TEXT,
    context         JSONB        NOT NULL DEFAULT '{}',
    created_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);

-- Issue reports
CREATE TABLE IF NOT EXISTS issue_reports (
    issue_id        UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    user_hash       TEXT,
    category        TEXT         NOT NULL,
    title           TEXT         NOT NULL,
    description     TEXT,
    priority        TEXT         NOT NULL DEFAULT 'normal',
    status          TEXT         NOT NULL DEFAULT 'open',
    assigned_to     TEXT,
    resolved_at     TIMESTAMPTZ,
    created_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);

-- Watchlist (AML/KYC)
CREATE TABLE IF NOT EXISTS watchlist_entries (
    entry_id        UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    user_hash       TEXT         NOT NULL,
    tenant_id       TEXT,
    list_type       TEXT         NOT NULL,  -- sanctions|pep|adverse_media|internal
    match_score     FLOAT4       NOT NULL,
    match_name      TEXT,
    source          TEXT,
    status          TEXT         NOT NULL DEFAULT 'pending_review',
    reviewer_id     TEXT,
    resolved_at     TIMESTAMPTZ,
    created_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_watchlist_user ON watchlist_entries(user_hash, status);

-- Evidence vault
CREATE TABLE IF NOT EXISTS evidence_vault (
    evidence_id     UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    user_hash       TEXT         NOT NULL,
    tenant_id       TEXT,
    doc_type        TEXT         NOT NULL,  -- kyc|aml|tax|audit|regulator
    storage_path    TEXT         NOT NULL,
    hash_sha256     TEXT         NOT NULL,
    uploaded_by     TEXT,
    verified        BOOLEAN      NOT NULL DEFAULT FALSE,
    expires_at      TIMESTAMPTZ,
    created_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);

-- Scheduled jobs
CREATE TABLE IF NOT EXISTS scheduled_jobs (
    job_id          UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    name            TEXT         NOT NULL,
    job_type        TEXT         NOT NULL,
    cron_expr       TEXT,
    next_run_at     TIMESTAMPTZ,
    last_run_at     TIMESTAMPTZ,
    last_status     TEXT,
    enabled         BOOLEAN      NOT NULL DEFAULT TRUE,
    created_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);

-- SLA timers
CREATE TABLE IF NOT EXISTS sla_timers (
    sla_id          UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    entity_type     TEXT         NOT NULL,  -- task|review|approval|ticket
    entity_id       UUID         NOT NULL,
    sla_hours       INT          NOT NULL,
    due_at          TIMESTAMPTZ  NOT NULL,
    breached        BOOLEAN      NOT NULL DEFAULT FALSE,
    resolved_at     TIMESTAMPTZ,
    created_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_sla_due ON sla_timers(due_at) WHERE breached = FALSE AND resolved_at IS NULL;

-- Changelog entries
CREATE TABLE IF NOT EXISTS changelog (
    change_id       UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    version         TEXT         NOT NULL,
    title           TEXT         NOT NULL,
    body            TEXT,
    change_type     TEXT         NOT NULL DEFAULT 'feature',
    published_at    TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);

-- Workflow automation rules
CREATE TABLE IF NOT EXISTS workflow_rules (
    rule_id         UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT         NOT NULL,
    name            TEXT         NOT NULL,
    trigger_event   TEXT         NOT NULL,
    conditions      JSONB        NOT NULL DEFAULT '{}',
    actions         JSONB        NOT NULL DEFAULT '[]',
    is_active       BOOLEAN      NOT NULL DEFAULT TRUE,
    created_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);

-- Reminders
CREATE TABLE IF NOT EXISTS reminders (
    reminder_id     UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    user_hash       TEXT         NOT NULL,
    title           TEXT         NOT NULL,
    body            TEXT,
    remind_at       TIMESTAMPTZ  NOT NULL,
    channels        TEXT[]       NOT NULL DEFAULT '{"InApp"}',
    sent            BOOLEAN      NOT NULL DEFAULT FALSE,
    created_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_reminders_due ON reminders(remind_at) WHERE sent = FALSE;
