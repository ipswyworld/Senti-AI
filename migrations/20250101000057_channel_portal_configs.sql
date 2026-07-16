-- Layer 14 (channels/portal/): real schema for tenant-facing channel
-- self-service configuration. Distinct from the existing
-- channel_identities table (that maps one inbound channel_id to a
-- user_hash - the customer-facing identity side, already real) and
-- omni_events (already real, per-event idempotency/audit log) - this is
-- the tenant-level "which channels do I have configured, with what
-- credentials, and how much have I used them" surface, confirmed to not
-- exist anywhere before this migration.

CREATE TABLE IF NOT EXISTS tenant_channel_configs (
    config_id       UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT         NOT NULL,
    channel_type    TEXT         NOT NULL,  -- matches ChannelType::as_str() values: telegram|whatsapp|sms|email|push|web|api
    encrypted_credential TEXT,               -- envelope_encryption::EncryptionState-encrypted (api key/webhook secret), NULL if not needed
    webhook_url     TEXT,
    enabled         BOOLEAN      NOT NULL DEFAULT TRUE,
    created_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    updated_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    UNIQUE (tenant_id, channel_type)
);

CREATE TABLE IF NOT EXISTS channel_usage_log (
    log_id       UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id    TEXT         NOT NULL,
    channel_type TEXT         NOT NULL,
    operation    TEXT         NOT NULL,  -- send|receive
    occurred_at  TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_tenant_channel_configs_tenant ON tenant_channel_configs(tenant_id);
CREATE INDEX IF NOT EXISTS idx_channel_usage_log_tenant_channel ON channel_usage_log(tenant_id, channel_type, occurred_at);
