-- P0-A stage 2 (audit 2026-12-08): what the end-to-end run as app_user (DB_ENFORCE_RLS=1) found.
--
-- (1) Grants. Newer tables (agent_usage_daily, agent_schedules, ...) were never granted to app_user, so the RLS pool
--     got "permission denied". app_user now has DML on every table and sequence, including future ones. Row-level
--     security still decides which ROWS it reaches; on a table without RLS this is the same access the owner role
--     has today.
-- (2) Policy pairs. Postgres needs at least one PERMISSIVE policy to let a row through; a RESTRICTIVE policy only
--     narrows. Tables with a RESTRICTIVE app_user policy and no PERMISSIVE one (studio_agents, tenant_members, ...)
--     therefore showed app_user nothing. They get the same app_user_permissive USING (TRUE) the other tables have,
--     so the RESTRICTIVE tenant policy is what applies.
-- (3) tenant_members. Its RESTRICTIVE policy allowed only the caller's own rows, so an admin could not list the
--     workspace's members. It now allows the members of the current workspace and the caller's own memberships
--     (needed to switch workspaces).

GRANT SELECT, INSERT, UPDATE, DELETE ON ALL TABLES IN SCHEMA public TO app_user;
GRANT USAGE, SELECT ON ALL SEQUENCES IN SCHEMA public TO app_user;
ALTER DEFAULT PRIVILEGES IN SCHEMA public GRANT SELECT, INSERT, UPDATE, DELETE ON TABLES TO app_user;
ALTER DEFAULT PRIVILEGES IN SCHEMA public GRANT USAGE, SELECT ON SEQUENCES TO app_user;

DO $$
DECLARE t TEXT;
BEGIN
    FOR t IN
        SELECT c.relname
        FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace
        WHERE n.nspname = 'public' AND c.relkind IN ('r', 'p') AND c.relrowsecurity
          AND EXISTS (SELECT 1 FROM pg_policies p WHERE p.schemaname = 'public' AND p.tablename = c.relname
                        AND p.permissive = 'RESTRICTIVE' AND ('app_user' = ANY(p.roles) OR 'public' = ANY(p.roles)))
          AND NOT EXISTS (SELECT 1 FROM pg_policies p WHERE p.schemaname = 'public' AND p.tablename = c.relname
                        AND p.permissive = 'PERMISSIVE' AND ('app_user' = ANY(p.roles) OR 'public' = ANY(p.roles)))
    LOOP
        EXECUTE format('CREATE POLICY app_user_permissive ON %I AS PERMISSIVE FOR ALL TO app_user USING (TRUE) WITH CHECK (TRUE)', t);
    END LOOP;
END $$;

DO $$
BEGIN
    IF to_regclass('public.tenant_members') IS NOT NULL THEN
        DROP POLICY IF EXISTS tenant_members_self_access ON tenant_members;
        DROP POLICY IF EXISTS tenant_members_scope ON tenant_members;
        CREATE POLICY tenant_members_scope ON tenant_members AS RESTRICTIVE FOR ALL TO app_user
            USING (tenant_id = current_tenant_id() OR user_hash = current_user_id())
            WITH CHECK (tenant_id = current_tenant_id());
    END IF;
END $$;
