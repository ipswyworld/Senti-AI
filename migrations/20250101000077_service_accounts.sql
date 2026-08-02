-- Real Service Accounts for machine-to-machine auth. Audit gap: "No
-- service_account table/files anywhere" - and a real, more serious gap
-- found while building this: core/api/src/api/handlers/ledger.rs's
-- /internal/ledger/post and /internal/ledger/reverse had ZERO
-- authentication of any kind (no Claims, no API key check, nothing) -
-- any caller who can reach the route could post arbitrary GL journal
-- entries, protected only by the network boundary (K8s NetworkPolicy /
-- Istio mesh membership). This table + the ServiceAccount extractor
-- (core/api/src/auth/service_account.rs) close both: a real principal
-- for machine callers, and real credential-checked auth on the highest-
-- risk previously-open internal routes.
CREATE TABLE IF NOT EXISTS service_accounts (
    service_account_id UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    name                TEXT        NOT NULL UNIQUE,
    -- SHA-256 hex digest of the real secret - the secret itself is shown
    -- to the caller exactly once at creation time and never stored,
    -- same discipline as every other API-key/secret table in this schema.
    secret_hash         TEXT        NOT NULL,
    tenant_id           TEXT,       -- NULL = platform-wide service account
    scopes              TEXT[]      NOT NULL DEFAULT '{}',
    active              BOOLEAN     NOT NULL DEFAULT TRUE,
    created_at          TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    created_by          TEXT,
    last_used_at        TIMESTAMPTZ,
    revoked_at          TIMESTAMPTZ
);
CREATE INDEX idx_service_accounts_active ON service_accounts(active) WHERE active = TRUE;

ALTER TABLE service_accounts ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS bypass_rls ON service_accounts;
CREATE POLICY bypass_rls ON service_accounts AS PERMISSIVE FOR ALL TO senti_rls_bypass USING (TRUE) WITH CHECK (TRUE);
-- Service accounts are a platform-admin concern (created/managed via
-- /api/v2/admin/*, same as staff accounts), not a per-tenant-visible
-- resource - only the bypass role and the app's own auth-check queries
-- touch this table directly.
DROP POLICY IF EXISTS app_access ON service_accounts;
CREATE POLICY app_access ON service_accounts
    AS PERMISSIVE FOR ALL TO app_user USING (TRUE) WITH CHECK (TRUE);
