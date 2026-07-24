-- migrations/20250101000069_capacity_and_migration_freeze.sql
--
-- Task #242 (MSME/Institutional platform): capacity-limit gating and
-- the Business -> Institutional export/handoff. Small, additive schema
-- change on top of tenant_workspace_config (20250101000067) rather
-- than overloading its existing JSONB columns with an unrelated
-- concept - a migration freeze is a real, distinct state transition,
-- not a feature toggle or theme setting, so it gets real typed columns.

ALTER TABLE tenant_workspace_config
    ADD COLUMN IF NOT EXISTS frozen_for_migration BOOLEAN     NOT NULL DEFAULT FALSE,
    ADD COLUMN IF NOT EXISTS export_ledger_hash   TEXT,
    ADD COLUMN IF NOT EXISTS export_staged_at     TIMESTAMPTZ;

CREATE INDEX IF NOT EXISTS idx_tenant_workspace_config_frozen
    ON tenant_workspace_config (frozen_for_migration) WHERE frozen_for_migration = TRUE;
