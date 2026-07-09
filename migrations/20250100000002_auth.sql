-- Users table already exists from init migration.
-- Add auth-specific columns.

ALTER TABLE users
    ADD COLUMN IF NOT EXISTS name_display   TEXT,
    ADD COLUMN IF NOT EXISTS last_login_at  TIMESTAMPTZ,
    ADD COLUMN IF NOT EXISTS login_count    INT NOT NULL DEFAULT 0;

-- Passkey credentials (one user can have multiple devices)
CREATE TABLE IF NOT EXISTS passkey_credentials (
    credential_id   TEXT        PRIMARY KEY,
    user_hash       TEXT        NOT NULL REFERENCES users(user_hash) ON DELETE CASCADE,
    public_key      TEXT        NOT NULL,
    sign_count      BIGINT      NOT NULL DEFAULT 0,
    device_name     TEXT,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    last_used_at    TIMESTAMPTZ
);
CREATE INDEX IF NOT EXISTS idx_passkey_user
    ON passkey_credentials(user_hash);

-- Pending passkey challenges (short TTL — cleaned up by cron)
CREATE TABLE IF NOT EXISTS passkey_challenges (
    challenge   TEXT        PRIMARY KEY,
    user_hash   TEXT,
    purpose     TEXT        NOT NULL,  -- register | authenticate
    expires_at  TIMESTAMPTZ NOT NULL DEFAULT NOW() + INTERVAL '5 minutes',
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- OIDC sessions (for business SSO flows)
CREATE TABLE IF NOT EXISTS oidc_states (
    state       TEXT        PRIMARY KEY,
    tenant_id   TEXT        NOT NULL,
    provider    TEXT        NOT NULL,
    redirect_uri TEXT       NOT NULL,
    expires_at  TIMESTAMPTZ NOT NULL DEFAULT NOW() + INTERVAL '10 minutes',
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Tenants table (for business + institutional)
CREATE TABLE IF NOT EXISTS tenants (
    tenant_id       TEXT        PRIMARY KEY DEFAULT gen_random_uuid()::TEXT,
    name            TEXT        NOT NULL,
    tier            TEXT        NOT NULL DEFAULT 'business',
    product_name    TEXT        NOT NULL DEFAULT 'Senti AI',
    is_active       BOOLEAN     NOT NULL DEFAULT TRUE,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Tenant members
CREATE TABLE IF NOT EXISTS tenant_members (
    user_hash   TEXT        NOT NULL REFERENCES users(user_hash),
    tenant_id   TEXT        NOT NULL REFERENCES tenants(tenant_id),
    role        TEXT        NOT NULL DEFAULT 'member',
    joined_at   TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (user_hash, tenant_id)
);

-- User sessions table
CREATE TABLE IF NOT EXISTS user_sessions (
    session_id      UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id         TEXT         NOT NULL REFERENCES users(user_hash) ON DELETE CASCADE,
    token_jti       TEXT         UNIQUE,
    expires_at      TIMESTAMPTZ  NOT NULL,
    created_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);

