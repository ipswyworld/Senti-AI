-- #222: Staff session/device management + passkeys in Control Centre.
--
-- Mirrors the real personal-tier tables one-for-one (see
-- migrations/20250100000002_auth.sql's passkey_credentials/user_sessions,
-- plus the later ALTER TABLE user_sessions columns added in
-- 20250100000020_sentibusiness_extended.sql), with the FK swapped to
-- staff_accounts.staff_id instead of users.user_hash - staff_accounts
-- (migrations/20250101000064_staff_accounts.sql) has no session/passkey
-- concept at all today, so Login.tsx's staff flow has nothing equivalent
-- to apps/web/personal's SecuritySection.jsx to show.
--
-- Renumbered from 20250101000065 to 20250101000066: 000065 was already
-- claimed by migrations/20250101000065_branches.sql (task #211, branch-
-- scoped RBAC), and sqlx's migrator requires unique numeric version
-- prefixes - two files sharing 000065 would fail to apply. This file's
-- content is otherwise unchanged.
--
-- NOT applied by this session - review and run manually.

-- Staff passkey credentials (one staff member can register multiple
-- devices, same shape as passkey_credentials).
CREATE TABLE IF NOT EXISTS staff_passkey_credentials (
    credential_id   TEXT        PRIMARY KEY,
    staff_id        UUID        NOT NULL REFERENCES staff_accounts(staff_id) ON DELETE CASCADE,
    public_key      TEXT        NOT NULL,
    sign_count      BIGINT      NOT NULL DEFAULT 0,
    device_name     TEXT,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    last_used_at    TIMESTAMPTZ
);
CREATE INDEX IF NOT EXISTS idx_staff_passkey_staff
    ON staff_passkey_credentials(staff_id);

-- Staff sessions - same real columns user_sessions ended up with across
-- its base migration + the later ALTER TABLE additions (login_method,
-- login_ip, login_user_agent, logout_at, logout_reason, last_active_at),
-- collapsed into one CREATE TABLE here since this is a new table (no
-- need to replay the ALTER TABLE history).
CREATE TABLE IF NOT EXISTS staff_sessions (
    session_id          UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    staff_id             UUID         NOT NULL REFERENCES staff_accounts(staff_id) ON DELETE CASCADE,
    token_jti            TEXT         UNIQUE,
    expires_at           TIMESTAMPTZ  NOT NULL,
    login_method         TEXT         DEFAULT 'password',   -- password | passkey
    login_ip              INET,
    login_user_agent      TEXT,
    logout_at             TIMESTAMPTZ,
    logout_reason         TEXT,       -- user | expired | force | inactivity
    last_active_at        TIMESTAMPTZ,
    created_at            TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_staff_sessions_staff
    ON staff_sessions(staff_id) WHERE logout_at IS NULL;
