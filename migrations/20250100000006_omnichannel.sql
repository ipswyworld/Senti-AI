-- Channel identities: one user_hash → many channel IDs
CREATE TABLE IF NOT EXISTS channel_identities (
    id              BIGSERIAL    PRIMARY KEY,
    user_hash       TEXT         NOT NULL REFERENCES users(user_hash),
    channel_type    TEXT         NOT NULL,  -- telegram|whatsapp|sms|email|push|web
    channel_id      TEXT         NOT NULL,  -- telegram chat_id, phone, email, FCM token
    is_primary      BOOLEAN      NOT NULL DEFAULT FALSE,
    verified        BOOLEAN      NOT NULL DEFAULT FALSE,
    metadata        JSONB        NOT NULL DEFAULT '{}',
    created_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    last_used_at    TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    UNIQUE(channel_type, channel_id)
);
CREATE INDEX IF NOT EXISTS idx_channel_user ON channel_identities(user_hash, channel_type);
CREATE INDEX IF NOT EXISTS idx_channel_lookup ON channel_identities(channel_type, channel_id);

-- Omnichannel events (normalized from all channels)
CREATE TABLE IF NOT EXISTS omni_events (
    event_id         UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    idempotency_key  TEXT         NOT NULL UNIQUE,
    user_hash        TEXT,
    tenant_id        TEXT,
    channel_type     TEXT         NOT NULL,
    channel_id       TEXT         NOT NULL,
    conversation_id  UUID,
    event_type       TEXT         NOT NULL,  -- message|command|file|approval|etc
    payload          JSONB        NOT NULL DEFAULT '{}',
    raw_message_id   TEXT,
    processed        BOOLEAN      NOT NULL DEFAULT FALSE,
    created_at       TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_omni_idempotency ON omni_events(idempotency_key);
CREATE INDEX IF NOT EXISTS idx_omni_channel ON omni_events(channel_type, channel_id, created_at DESC);

-- Notification preferences per user per channel
CREATE TABLE IF NOT EXISTS notification_prefs (
    user_hash       TEXT         NOT NULL,
    channel_type    TEXT         NOT NULL,
    event_type      TEXT         NOT NULL,  -- rate_change|par_breach|approval|reminder
    enabled         BOOLEAN      NOT NULL DEFAULT TRUE,
    updated_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    PRIMARY KEY (user_hash, channel_type, event_type)
);

-- Subscriptions (for subscription intelligence)
CREATE TABLE IF NOT EXISTS subscriptions (
    sub_id          UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    user_hash       TEXT         NOT NULL,
    tenant_id       TEXT,
    merchant        TEXT         NOT NULL,
    product_name    TEXT,
    amount          FLOAT8       NOT NULL,
    currency        TEXT         NOT NULL DEFAULT 'KES',
    cadence         TEXT         NOT NULL,  -- monthly|weekly|annual|quarterly
    next_renewal_at TIMESTAMPTZ,
    last_charged_at TIMESTAMPTZ,
    status          TEXT         NOT NULL DEFAULT 'active',  -- active|trial|paused|cancelled|failed|suspicious
    payment_source  TEXT,        -- mpesa|card|bank
    category        TEXT,        -- saas|utility|subscription|insurance
    is_business     BOOLEAN      NOT NULL DEFAULT FALSE,
    confidence      FLOAT4       NOT NULL DEFAULT 0.8,
    cancellation_path TEXT,
    alert_days_before INT        NOT NULL DEFAULT 3,
    created_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    updated_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_subs_user ON subscriptions(user_hash, status, next_renewal_at);
