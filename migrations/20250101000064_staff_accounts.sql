-- Real staff/admin authentication for Senti Control Centre - previously
-- did not exist at all. Confirmed by direct trace: senti_control_centre's
-- Login.tsx posted email/password to POST /api/v2/auth/login, whose only
-- registered handler (auth::personal_login) requires a phone number and
-- issues a personal-tier JWT - structurally incapable of authenticating
-- staff. The frontend's role check (`resp.user?.role === 'cto' | 'sre' |
-- 'superadmin'`) checked a field the real response never has, always
-- failed, and fell through to an *unconditional* client-side mock-auth
-- bypass (no dev-only gate) in every build including production.
--
-- role values are the role keys already defined in
-- senti_control_centre/src/lib/roles.ts's ~215-role catalog (e.g.
-- 'superadmin', 'cto', 'sre', 'ciso') - this table doesn't duplicate
-- that catalog, it just records which one key each real staff member
-- holds.

CREATE TABLE IF NOT EXISTS staff_accounts (
    staff_id        UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    email           TEXT        NOT NULL UNIQUE,
    password_hash   TEXT        NOT NULL,
    display_name    TEXT        NOT NULL,
    role            TEXT        NOT NULL,
    is_active       BOOLEAN     NOT NULL DEFAULT TRUE,
    mfa_enabled     BOOLEAN     NOT NULL DEFAULT FALSE,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    last_login_at   TIMESTAMPTZ
);

CREATE INDEX IF NOT EXISTS idx_staff_accounts_email ON staff_accounts(LOWER(email));
CREATE INDEX IF NOT EXISTS idx_staff_accounts_role ON staff_accounts(role) WHERE is_active = TRUE;
