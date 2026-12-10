-- DOWN for 20250101000123_app_user_login.sql   (runbook: docs/runbooks/migration_rollback.md)
--
-- Takes LOGIN away from app_user again.
--
-- CLUSTER-WIDE: roles are global to the Postgres cluster, not per database. Every database on the server (staging
-- and production sharing one instance, for example) loses app_user logins at once.
-- OUTAGE RISK: if the API's tenant-scoped pool (DATABASE_URL_APP, core/api/src/db/rls.rs) connects as app_user,
-- it fails to connect after this. Switch the API back to the owner pool (unset DATABASE_URL_APP / DB_ENFORCE_RLS)
-- and deploy that BEFORE running this script.
-- The password operations set with ALTER ROLE app_user PASSWORD is left in place (harmless without LOGIN); this
-- script never touches secrets.
-- Idempotent. Roll back 124 first (strict reverse order).

BEGIN;

DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'app_user') THEN
        ALTER ROLE app_user NOLOGIN;
    END IF;

    IF to_regclass('public._sqlx_migrations') IS NOT NULL THEN
        DELETE FROM _sqlx_migrations WHERE version = 20250101000123;
    END IF;
END $$;

COMMIT;
