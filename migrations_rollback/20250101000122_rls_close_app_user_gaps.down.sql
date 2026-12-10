-- DOWN for 20250101000122_rls_close_app_user_gaps.sql   (runbook: docs/runbooks/migration_rollback.md)
--
-- Drops the RESTRICTIVE tenant policy 122 added to service_accounts and flag_evaluations.
--
-- SECURITY: after this, app_user can read every tenant's service accounts and flag evaluations again (the P0-A
-- finding 122 closed). Only acceptable while the API still connects as the table owner (which bypasses RLS) and
-- DB_ENFORCE_RLS is off. Prefer a forward fix.
-- Idempotent. Roll back 124 and 123 first (strict reverse order).

BEGIN;

DO $$
DECLARE t TEXT;
BEGIN
    FOREACH t IN ARRAY ARRAY['service_accounts', 'flag_evaluations'] LOOP
        IF to_regclass('public.' || t) IS NOT NULL THEN
            EXECUTE format('DROP POLICY IF EXISTS tenant_isolation ON %I', t);
        END IF;
    END LOOP;

    IF to_regclass('public._sqlx_migrations') IS NOT NULL THEN
        DELETE FROM _sqlx_migrations WHERE version = 20250101000122;
    END IF;
END $$;

COMMIT;
