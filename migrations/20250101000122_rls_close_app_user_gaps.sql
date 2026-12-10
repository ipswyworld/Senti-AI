-- P0-A (audit 2026-12-08): close the per-tenant tables that app_user could read in full.
--
-- 74 tables give app_user a PERMISSIVE USING (TRUE) policy. On 63 of them a RESTRICTIVE tenant policy narrows that
-- to the caller's tenant. On the other 11 nothing does. Nine of those hold platform-wide data with no tenant column
-- (backup_jobs, jurisdiction_rules, data_catalog_schema_versions, abac_policies, key_rotation_log, data_pipeline_jobs,
-- feature_values, data_governance_defaults, capacity_snapshots), where seeing every row is intended. Two hold
-- per-tenant rows: service_accounts and flag_evaluations. They get the same RESTRICTIVE tenant policy as the rest.
-- Rows with no tenant (platform-level service accounts, global flag evaluations) stay visible.
--
-- This changes nothing while the API connects as the table owner (which bypasses RLS). It takes effect for app_user,
-- the role the API moves to in the staged rollout (core/api/src/db/rls.rs). Service-account authentication looks
-- the key up before any tenant is known, so it must keep using the owner pool (state.pg), not pg_app.

DO $$
DECLARE t TEXT;
BEGIN
    FOREACH t IN ARRAY ARRAY['service_accounts', 'flag_evaluations'] LOOP
        IF to_regclass('public.' || t) IS NULL THEN
            CONTINUE;
        END IF;
        EXECUTE format('ALTER TABLE %I ENABLE ROW LEVEL SECURITY', t);
        EXECUTE format('DROP POLICY IF EXISTS tenant_isolation ON %I', t);
        EXECUTE format(
            'CREATE POLICY tenant_isolation ON %I AS RESTRICTIVE FOR ALL TO app_user '
            'USING (tenant_id IS NULL OR tenant_id = current_tenant_id()) '
            'WITH CHECK (tenant_id IS NULL OR tenant_id = current_tenant_id())', t);
    END LOOP;
END $$;
