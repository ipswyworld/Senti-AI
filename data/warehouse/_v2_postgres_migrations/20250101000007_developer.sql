-- API keys (hashed — full key shown only at creation)
CREATE TABLE IF NOT EXISTS api_keys (
    key_id          UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    user_hash       TEXT         NOT NULL REFERENCES users(user_hash),
    tenant_id       TEXT,
    key_prefix      TEXT         NOT NULL,     -- "sk_live_xxxxxxxx" prefix for display
    key_hash        TEXT         NOT NULL UNIQUE,
    name            TEXT         NOT NULL,
    environment     TEXT         NOT NULL DEFAULT 'production',
    permissions     TEXT[]       NOT NULL DEFAULT '{"read"}',
    rate_limit_rpm  INT          NOT NULL DEFAULT 60,
    rate_limit_rpd  INT          NOT NULL DEFAULT 1000,
    last_used_at    TIMESTAMPTZ,
    expires_at      TIMESTAMPTZ,
    is_active       BOOLEAN      NOT NULL DEFAULT TRUE,
    created_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    revoked_at      TIMESTAMPTZ,
    revoked_reason  TEXT
);
CREATE INDEX IF NOT EXISTS idx_api_keys_user   ON api_keys(user_hash, is_active);
CREATE INDEX IF NOT EXISTS idx_api_keys_prefix ON api_keys(key_prefix);
CREATE INDEX IF NOT EXISTS idx_api_keys_hash   ON api_keys(key_hash) WHERE is_active = TRUE;

-- Webhook endpoints registered by developers
CREATE TABLE IF NOT EXISTS webhook_endpoints (
    endpoint_id     UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    user_hash       TEXT         NOT NULL,
    tenant_id       TEXT,
    url             TEXT         NOT NULL,
    secret          TEXT         NOT NULL,
    events          TEXT[]       NOT NULL DEFAULT '{}',
    is_active       BOOLEAN      NOT NULL DEFAULT TRUE,
    failure_count   INT          NOT NULL DEFAULT 0,
    last_triggered  TIMESTAMPTZ,
    created_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    UNIQUE(user_hash, url)
);
CREATE INDEX IF NOT EXISTS idx_webhooks_user ON webhook_endpoints(user_hash, is_active);

-- Webhook delivery log with retry tracking
CREATE TABLE IF NOT EXISTS webhook_deliveries (
    delivery_id     UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    endpoint_id     UUID         NOT NULL REFERENCES webhook_endpoints(endpoint_id),
    event_type      TEXT         NOT NULL,
    payload         JSONB        NOT NULL,
    signature       TEXT         NOT NULL,
    status_code     INT,
    response_body   TEXT,
    attempt         INT          NOT NULL DEFAULT 1,
    next_retry_at   TIMESTAMPTZ,
    delivered_at    TIMESTAMPTZ,
    created_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_deliveries_endpoint ON webhook_deliveries(endpoint_id, created_at DESC);
CREATE INDEX IF NOT EXISTS idx_deliveries_retry    ON webhook_deliveries(next_retry_at)
    WHERE status_code IS NULL OR status_code NOT BETWEEN 200 AND 299;

-- Sandbox sessions (isolated from production data)
CREATE TABLE IF NOT EXISTS sandbox_sessions (
    session_id      UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    user_hash       TEXT         NOT NULL,
    api_key_id      UUID         REFERENCES api_keys(key_id),
    expires_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW() + INTERVAL '24 hours',
    request_count   INT          NOT NULL DEFAULT 0,
    created_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);

-- Status page incidents
CREATE TABLE IF NOT EXISTS status_incidents (
    incident_id     UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    title           TEXT         NOT NULL,
    status          TEXT         NOT NULL DEFAULT 'investigating',
    severity        TEXT         NOT NULL DEFAULT 'minor',
    affected_systems TEXT[]      NOT NULL DEFAULT '{}',
    body            TEXT,
    resolved_at     TIMESTAMPTZ,
    created_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    updated_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);

-- API usage metrics per key (for developer dashboard)
CREATE TABLE IF NOT EXISTS api_usage_log (
    id              BIGSERIAL    PRIMARY KEY,
    key_id          UUID         NOT NULL REFERENCES api_keys(key_id),
    user_hash       TEXT         NOT NULL,
    endpoint        TEXT         NOT NULL,
    method          TEXT         NOT NULL,
    status_code     INT          NOT NULL,
    latency_ms      INT,
    request_size    INT,
    response_size   INT,
    created_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_usage_key_time ON api_usage_log(key_id, created_at DESC);
