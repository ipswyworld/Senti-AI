-- migrations/20250101000102_tenant_dek_registry.sql
--
-- Multi-tenancy audit gap closed: envelope_encryption.rs's DEK was
-- HKDF-derived from ONE master key for every tenant
-- (Hkdf::<Sha256>::new(Some(tenant_id.as_bytes()), &self.master_key)) -
-- real per-tenant keys in the sense that each tenant gets a different
-- 32-byte value, but all of them are deterministically re-derivable from
-- a single master key. A master-key compromise (or a KMS misconfiguration
-- that exposes it) instantly compromises every tenant's data at once,
-- with no way to revoke/rotate one tenant's key independently of every
-- other tenant's.
--
-- This table stores a genuinely independently-generated (OsRng, not
-- HKDF) random DEK per tenant, wrapped (KMS-encrypted when KMS_KEY_NAME
-- is configured, or master-key-AES-wrapped locally otherwise - same
-- honest KMS/local fallback discipline init_encryption() already uses).
-- Compromising one tenant's wrapped DEK reveals nothing about any other
-- tenant's, and a tenant's key can be rotated/revoked independently.
CREATE TABLE IF NOT EXISTS tenant_dek_registry (
    tenant_id    TEXT        PRIMARY KEY,
    wrapped_dek  TEXT        NOT NULL, -- base64: KMS ciphertext, or local nonce||AES-GCM(master_key, dek)
    wrap_method  TEXT        NOT NULL, -- 'kms' | 'local'
    created_at   TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    rotated_at   TIMESTAMPTZ
);

ALTER TABLE tenant_dek_registry ENABLE ROW LEVEL SECURITY;
-- No app_user policy at all, deliberately: a wrapped DEK is exactly the
-- kind of row that should never be reachable through the ordinary
-- tenant-scoped app connection, even read-only - only the RLS-bypass
-- role (used by envelope_encryption.rs's own pool connection) can touch
-- this table.
DROP POLICY IF EXISTS bypass_rls ON tenant_dek_registry;
CREATE POLICY bypass_rls ON tenant_dek_registry AS PERMISSIVE FOR ALL TO senti_rls_bypass USING (TRUE) WITH CHECK (TRUE);
