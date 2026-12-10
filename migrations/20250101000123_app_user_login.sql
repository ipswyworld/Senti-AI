-- P0-A stage 2 (audit 2026-12-08): the RLS-restricted role must be able to connect for the API's tenant-scoped pool
-- (DATABASE_URL_APP, core/api/src/db/rls.rs). LOGIN only: the password is set by operations outside the migrations
--     ALTER ROLE app_user PASSWORD '<secret>';
-- so no secret is committed. Without a password, password authentication still refuses it.
DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'app_user') THEN
        ALTER ROLE app_user LOGIN;
    END IF;
END $$;
