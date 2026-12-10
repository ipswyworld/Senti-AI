-- DOWN for 20250101000119_ontology_rls_and_uniqueness.sql   (runbook: docs/runbooks/migration_rollback.md)
--
-- Reverses the schema changes of 119:
--   * drops the app_user PERMISSIVE policy on kg_entities / kg_relationships (app_user sees no graph rows again)
--   * drops the unique edge index on kg_relationships (idempotency goes back to the advisory lock in code)
--   * removes row-level security and the three policies from bank_statement_lines
--   * revokes the table grants 119 added
--
-- NOT reversible: 119 deleted duplicate kg_relationships rows (kept the oldest). Those rows are gone; they were
-- duplicates by definition, so nothing is lost semantically. A byte-exact restore needs the pre-migration backup.
--
-- SECURITY: rolling this back re-opens bank_statement_lines to every tenant for app_user. Prefer a forward fix.
-- Idempotent. Roll back 124..120 first (strict reverse order).

BEGIN;

DROP POLICY IF EXISTS app_user_permissive ON kg_entities;
DROP POLICY IF EXISTS app_user_permissive ON kg_relationships;

DROP INDEX IF EXISTS uq_kg_relationships_edge;

DROP POLICY IF EXISTS tenant_isolation    ON bank_statement_lines;
DROP POLICY IF EXISTS app_user_permissive ON bank_statement_lines;
DROP POLICY IF EXISTS bypass_rls          ON bank_statement_lines;
ALTER TABLE bank_statement_lines DISABLE ROW LEVEL SECURITY;

-- Before 119, app_user held SELECT, INSERT, UPDATE on these three tables (from earlier migrations) and 119 added
-- DELETE; senti_rls_bypass held nothing. Revoke exactly what 119 added.
DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'app_user') THEN
        REVOKE DELETE ON kg_entities, kg_relationships, bank_statement_lines FROM app_user;
    END IF;
    IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'senti_rls_bypass') THEN
        REVOKE SELECT, INSERT, UPDATE, DELETE ON kg_entities, kg_relationships, bank_statement_lines FROM senti_rls_bypass;
    END IF;
END $$;

DO $$
BEGIN
    IF to_regclass('public._sqlx_migrations') IS NOT NULL THEN
        DELETE FROM _sqlx_migrations WHERE version = 20250101000119;
    END IF;
END $$;

COMMIT;
