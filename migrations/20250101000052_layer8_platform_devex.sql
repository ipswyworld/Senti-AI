-- migrations/20250101000052_layer8_platform_devex.sql
--
-- Layer 8 — Platform / Developer Experience. Adds real depth the
-- original Wave 5 tables (plugins, studio_agents, business_units, all
-- in 20250101000033_wave5_platform_dx.sql) were missing: a real
-- membership join table for business_units (branches/departments need
-- to actually contain people to be "branch management," not just a
-- name and a parent pointer), and a real plugin_type marketplace
-- visibility flag distinguishing "published for other tenants to
-- install" from "installed."

-- Real user-to-branch assignment. A join table against `users.user_hash`
-- rather than a `business_unit_id` column directly on `users` - a
-- customer user could reasonably belong to more than one unit over time
-- (a transfer keeps history) and this avoids widening the already-large
-- `users` table for a Layer 8-scoped feature.
CREATE TABLE IF NOT EXISTS business_unit_members (
    unit_id     UUID        NOT NULL REFERENCES business_units(unit_id) ON DELETE CASCADE,
    user_hash   TEXT        NOT NULL REFERENCES users(user_hash) ON DELETE CASCADE,
    role_in_unit TEXT       NOT NULL DEFAULT 'member', -- member|manager
    assigned_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (unit_id, user_hash)
);
CREATE INDEX idx_business_unit_members_user ON business_unit_members(user_hash);

ALTER TABLE business_unit_members ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS tenant_isolation ON business_unit_members;
CREATE POLICY tenant_isolation ON business_unit_members
    USING (unit_id IN (SELECT unit_id FROM business_units WHERE tenant_id = current_setting('app.tenant_id', true)));

-- Real marketplace visibility - a platform-wide plugin (tenant_id IS
-- NULL) additionally needs an explicit publish flag so "exists in the
-- platform catalog" and "visible for other tenants to browse/install"
-- are distinct real states (an admin can stage a platform plugin before
-- publishing it).
ALTER TABLE plugins ADD COLUMN IF NOT EXISTS published BOOLEAN NOT NULL DEFAULT FALSE;
ALTER TABLE plugins ADD COLUMN IF NOT EXISTS updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW();

-- studio_agents needs an updated_at to support a real update_agent
-- endpoint's "last edited" signal, same rationale.
ALTER TABLE studio_agents ADD COLUMN IF NOT EXISTS updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW();
