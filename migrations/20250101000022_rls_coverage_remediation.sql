-- migrations/20250101000022_rls_coverage_remediation.sql
--
-- Track 1 Phase 5.19: RLS coverage remediation.
--
-- An exhaustive audit of all 21 prior migration files (both
-- data/warehouse/postgres_migrations/*.sql and migrations/*.sql) found:
--   1. ~46 tenant-scoped tables (plain `tenant_id TEXT` column, same shape
--      current_tenant_id() already returns) with ZERO row-level security —
--      no ENABLE ROW LEVEL SECURITY, no policy at all. Anyone connecting as
--      app_user could read/write across every tenant on these tables.
--   2. Three tables where RLS is already ENABLED but have NO POLICY at
--      all (tenant_members, team_role_assignments, jit_access_requests) —
--      arguably worse than #1, since this silently blocks 100% of access
--      including the app's own bypass role, for the same reason: nobody
--      ever finished writing their policy.
--   3. One outright bug: migration 20250101000017_security_audit_fixes.sql
--      swept `messages` into a `user_hash = current_user_id()` policy
--      group, but the `messages` table (from 20250101000001_init.sql) has
--      no `user_hash` column at all — that CREATE POLICY would fail with
--      "column does not exist" if that migration is ever re-run fresh
--      against a clean database. Fixed here via a corrected join-based
--      policy (same pattern as the existing gl_lines_via_journal /
--      slips_via_run policies), not by touching the original migration
--      file (migrations are append-only history).
--   4. `announcements.tenant_id` is nullable with NULL meaning "broadcast
--      to all tenants" — a straight equality policy would incorrectly
--      hide broadcast announcements from everyone. Never had RLS at all;
--      added here with the correct NULL-aware policy.
--   5. audit_chain_log's existing policy inlines
--      current_setting('app.tenant_id', TRUE) instead of calling
--      current_tenant_id() — functionally identical, normalized here for
--      consistency/searchability, not a security fix.
--
-- Not fixed here (separate, non-RLS issues spawned as follow-ups):
--   - `market_news` has two incompatible CREATE TABLE definitions
--     (20250101000009 and 20250101000018_senti_markets_full) that collide
--     via IF NOT EXISTS — a schema reconciliation decision, not an RLS gap.
--
-- All new policies follow the exact established pattern from
-- 20250101000013_security_hardening.sql / 20250101000017_security_audit_fixes.sql:
-- a RESTRICTIVE `tenant_isolation` policy scoping app_user to
-- `tenant_id = current_tenant_id()`, plus a PERMISSIVE `bypass_rls` policy
-- for the senti_rls_bypass role (migrations/admin jobs only).

-- ═══════════════════════════════════════════════════════════════
-- STEP 1 — Enable RLS on every tenant-scoped table found with none
-- ═══════════════════════════════════════════════════════════════

-- From 20250101000002_auth.sql
ALTER TABLE oidc_states                 ENABLE ROW LEVEL SECURITY;

-- From 20250101000004_capabilities.sql
ALTER TABLE tenant_capabilities         ENABLE ROW LEVEL SECURITY;
ALTER TABLE tenant_policies             ENABLE ROW LEVEL SECURITY;
ALTER TABLE feature_flags               ENABLE ROW LEVEL SECURITY;

-- From 20250101000008_enterprise.sql
ALTER TABLE watchlist_entries           ENABLE ROW LEVEL SECURITY;
ALTER TABLE evidence_vault              ENABLE ROW LEVEL SECURITY;
ALTER TABLE workflow_rules              ENABLE ROW LEVEL SECURITY;

-- From 20250101000009_senti_markets_global.sql
ALTER TABLE market_watchlists           ENABLE ROW LEVEL SECURITY;
ALTER TABLE market_portfolios           ENABLE ROW LEVEL SECURITY;

-- From 20250101000010_platform_complete.sql
ALTER TABLE session_audit               ENABLE ROW LEVEL SECURITY;
ALTER TABLE tenant_branding             ENABLE ROW LEVEL SECURITY;
ALTER TABLE tenant_profiles             ENABLE ROW LEVEL SECURITY;
ALTER TABLE portal_configs              ENABLE ROW LEVEL SECURITY;
ALTER TABLE user_portal_assignments     ENABLE ROW LEVEL SECURITY;
ALTER TABLE tenant_roles                ENABLE ROW LEVEL SECURITY;
ALTER TABLE ict_admin_audit             ENABLE ROW LEVEL SECURITY;
ALTER TABLE dashboard_configs           ENABLE ROW LEVEL SECURITY;
ALTER TABLE item_activations            ENABLE ROW LEVEL SECURITY;
ALTER TABLE mcp_connections             ENABLE ROW LEVEL SECURITY;
ALTER TABLE item_usage_events           ENABLE ROW LEVEL SECURITY;
ALTER TABLE senti_subscriptions         ENABLE ROW LEVEL SECURITY;
ALTER TABLE fee_calculation_log         ENABLE ROW LEVEL SECURITY;
ALTER TABLE notification_log            ENABLE ROW LEVEL SECURITY;
ALTER TABLE compliance_records          ENABLE ROW LEVEL SECURITY;
ALTER TABLE analytics_snapshots         ENABLE ROW LEVEL SECURITY;

-- From 20250101000011_erp_integration_engine.sql (sibling tables
-- canonical_customers/invoices/payments already got RLS in 013 — these
-- three were left out, apparently an oversight)
ALTER TABLE canonical_accounts          ENABLE ROW LEVEL SECURITY;
ALTER TABLE canonical_journal_entries   ENABLE ROW LEVEL SECURITY;
ALTER TABLE canonical_products          ENABLE ROW LEVEL SECURITY;

-- From 20250101000012_extended_sentibusiness.sql
ALTER TABLE fiscal_periods              ENABLE ROW LEVEL SECURITY;
ALTER TABLE pos_terminals               ENABLE ROW LEVEL SECURITY;
ALTER TABLE fnb_tables                  ENABLE ROW LEVEL SECURITY;
ALTER TABLE fnb_orders                  ENABLE ROW LEVEL SECURITY;
ALTER TABLE service_appointments        ENABLE ROW LEVEL SECURITY;
ALTER TABLE cash_flow_forecasts         ENABLE ROW LEVEL SECURITY;

-- From 20250101000014_pharmacy_clinic_verticals.sql (nhif_claims, which
-- references this, already got RLS in 017 — this one didn't)
ALTER TABLE nhif_schemes                ENABLE ROW LEVEL SECURITY;

-- From 20250101000018_senti_markets_full.sql
ALTER TABLE watchlists                  ENABLE ROW LEVEL SECURITY;
ALTER TABLE screener_configs             ENABLE ROW LEVEL SECURITY;
ALTER TABLE trade_plans                 ENABLE ROW LEVEL SECURITY;
ALTER TABLE portfolio_snapshots         ENABLE ROW LEVEL SECURITY;

-- From 20250101000019_sentibusiness_extended.sql — the largest single
-- gap, and financially highest-risk (M-Pesa collection + supplier banking
-- data with zero tenant isolation)
ALTER TABLE expense_categories          ENABLE ROW LEVEL SECURITY;
ALTER TABLE expense_claims              ENABLE ROW LEVEL SECURITY;
ALTER TABLE ocr_documents               ENABLE ROW LEVEL SECURITY;
ALTER TABLE ocr_mapping_rules           ENABLE ROW LEVEL SECURITY;
ALTER TABLE budgets                     ENABLE ROW LEVEL SECURITY;
ALTER TABLE suppliers                   ENABLE ROW LEVEL SECURITY;
ALTER TABLE supplier_invoices           ENABLE ROW LEVEL SECURITY;
ALTER TABLE supplier_payments           ENABLE ROW LEVEL SECURITY;
ALTER TABLE payment_links               ENABLE ROW LEVEL SECURITY;
ALTER TABLE payment_link_transactions   ENABLE ROW LEVEL SECURITY;
ALTER TABLE sandbox_environments        ENABLE ROW LEVEL SECURITY;
ALTER TABLE webhook_simulator_events    ENABLE ROW LEVEL SECURITY;
ALTER TABLE session_audit_trail         ENABLE ROW LEVEL SECURITY;
ALTER TABLE data_lineage                ENABLE ROW LEVEL SECURITY;

-- From migrations/20250101000021_mpesa_idempotency.sql
ALTER TABLE payment_link_reversals      ENABLE ROW LEVEL SECURITY;

-- ═══════════════════════════════════════════════════════════════
-- STEP 2 — Apply the standard tenant_isolation + bypass_rls pair to
-- every table enabled above (all plain `tenant_id TEXT` columns, same
-- macro as 20250101000013_security_hardening.sql / ...017)
-- ═══════════════════════════════════════════════════════════════

DO $policies$ DECLARE
    tbl TEXT;
    tbls TEXT[] := ARRAY[
        'oidc_states',
        'tenant_capabilities','tenant_policies','feature_flags',
        'watchlist_entries','evidence_vault','workflow_rules',
        'market_watchlists','market_portfolios',
        'session_audit','tenant_branding','tenant_profiles',
        'portal_configs','user_portal_assignments','tenant_roles',
        'ict_admin_audit','dashboard_configs','item_activations',
        'mcp_connections','item_usage_events','senti_subscriptions',
        'fee_calculation_log','notification_log','compliance_records',
        'analytics_snapshots',
        'canonical_accounts','canonical_journal_entries','canonical_products',
        'fiscal_periods','pos_terminals','fnb_tables','fnb_orders',
        'service_appointments','cash_flow_forecasts',
        'nhif_schemes',
        'watchlists','screener_configs','trade_plans','portfolio_snapshots',
        'expense_categories','expense_claims','ocr_documents',
        'ocr_mapping_rules','budgets','suppliers','supplier_invoices',
        'supplier_payments','payment_links','payment_link_transactions',
        'sandbox_environments','webhook_simulator_events',
        'session_audit_trail','data_lineage',
        'payment_link_reversals'
    ];
BEGIN
    FOREACH tbl IN ARRAY tbls LOOP
        EXECUTE format('
            DROP POLICY IF EXISTS tenant_isolation ON %I;
            CREATE POLICY tenant_isolation ON %I
                AS RESTRICTIVE
                FOR ALL
                TO app_user
                USING (tenant_id = current_tenant_id())
                WITH CHECK (tenant_id = current_tenant_id());
        ', tbl, tbl);

        EXECUTE format('
            DROP POLICY IF EXISTS bypass_rls ON %I;
            CREATE POLICY bypass_rls ON %I
                AS PERMISSIVE
                FOR ALL
                TO senti_rls_bypass
                USING (TRUE)
                WITH CHECK (TRUE);
        ', tbl, tbl);
    END LOOP;
END $policies$;

-- ═══════════════════════════════════════════════════════════════
-- STEP 3 — Special-case tables: non-standard scoping columns or
-- previously-broken/missing policies
-- ═══════════════════════════════════════════════════════════════

-- tenant_members: RLS was enabled in 013 but never got a policy — every
-- query against it as app_user has been silently returning zero rows.
-- A user should see their own tenant memberships.
DROP POLICY IF EXISTS tenant_members_self_access ON tenant_members;
CREATE POLICY tenant_members_self_access ON tenant_members
    AS RESTRICTIVE FOR ALL TO app_user
    USING (user_hash::TEXT = current_user_id());

DROP POLICY IF EXISTS bypass_rls ON tenant_members;
CREATE POLICY bypass_rls ON tenant_members
    AS PERMISSIVE FOR ALL TO senti_rls_bypass
    USING (TRUE) WITH CHECK (TRUE);

-- team_role_assignments / jit_access_requests: RLS enabled in 017 but
-- never got a policy (same silent-lockout bug as tenant_members above).
-- These aren't customer-tenant data — they're internal staff access
-- grants (team_members / platform_roles), scoped by `tenant_scope`
-- (nullable = all tenants) rather than a customer `tenant_id`. The
-- correct restriction here is self-access: a staff member sees grants
-- made TO them or BY them, not an arbitrary tenant match. Full
-- cross-staff visibility for admin review goes through senti_rls_bypass,
-- consistent with how every other internal-tooling table in this schema
-- is modeled.
-- These two tables are created LATER, in 20250101000044, which also enables RLS and writes their policies.
-- On a fresh database they do not exist yet here, so the statements below aborted init; apply them only
-- where the tables already exist.
DO $rls_late_tables$ BEGIN
IF to_regclass('team_role_assignments') IS NOT NULL AND to_regclass('jit_access_requests') IS NOT NULL THEN

DROP POLICY IF EXISTS team_role_assignments_self_access ON team_role_assignments;
CREATE POLICY team_role_assignments_self_access ON team_role_assignments
    AS RESTRICTIVE FOR ALL TO app_user
    USING (
        user_id::TEXT = current_user_id()
        OR granted_by::TEXT = current_user_id()
    );

DROP POLICY IF EXISTS bypass_rls ON team_role_assignments;
CREATE POLICY bypass_rls ON team_role_assignments
    AS PERMISSIVE FOR ALL TO senti_rls_bypass
    USING (TRUE) WITH CHECK (TRUE);

DROP POLICY IF EXISTS jit_access_requests_self_access ON jit_access_requests;
CREATE POLICY jit_access_requests_self_access ON jit_access_requests
    AS RESTRICTIVE FOR ALL TO app_user
    USING (
        requester_id::TEXT = current_user_id()
        OR approved_by::TEXT = current_user_id()
        OR denied_by::TEXT = current_user_id()
    );

DROP POLICY IF EXISTS bypass_rls ON jit_access_requests;
CREATE POLICY bypass_rls ON jit_access_requests
    AS PERMISSIVE FOR ALL TO senti_rls_bypass
    USING (TRUE) WITH CHECK (TRUE);

END IF;
END $rls_late_tables$;

-- messages: fix the bug from 20250101000017_security_audit_fixes.sql,
-- which generated `USING (user_hash = current_user_id())` for this table
-- via its user_memory/threads/messages/documents loop — messages has no
-- user_hash column (only thread_id, role, content). That CREATE POLICY
-- would fail outright against a clean database. Correct scoping is via
-- the parent thread, same pattern as gl_lines_via_journal/slips_via_run.
DROP POLICY IF EXISTS user_isolation ON messages;
CREATE POLICY messages_via_thread ON messages
    AS RESTRICTIVE FOR ALL TO app_user
    USING (
        EXISTS (
            SELECT 1 FROM threads t
            WHERE t.thread_id = messages.thread_id
              AND t.user_hash = current_user_id()
        )
    );

DROP POLICY IF EXISTS bypass_rls ON messages;
CREATE POLICY bypass_rls ON messages
    AS PERMISSIVE FOR ALL TO senti_rls_bypass
    USING (TRUE) WITH CHECK (TRUE);

-- announcements: tenant_id is nullable, NULL means "broadcast to all
-- tenants" — never had RLS at all. A straight equality policy would
-- incorrectly hide broadcasts from every tenant, so this needs the
-- NULL-aware OR rather than the standard macro.
ALTER TABLE announcements ENABLE ROW LEVEL SECURITY;

DROP POLICY IF EXISTS announcements_tenant_or_broadcast ON announcements;
CREATE POLICY announcements_tenant_or_broadcast ON announcements
    AS RESTRICTIVE FOR ALL TO app_user
    USING (tenant_id IS NULL OR tenant_id = current_tenant_id())
    WITH CHECK (tenant_id IS NULL OR tenant_id = current_tenant_id());

DROP POLICY IF EXISTS bypass_rls ON announcements;
CREATE POLICY bypass_rls ON announcements
    AS PERMISSIVE FOR ALL TO senti_rls_bypass
    USING (TRUE) WITH CHECK (TRUE);

-- ═══════════════════════════════════════════════════════════════
-- STEP 4 — Style normalization (not a security fix): audit_chain_log's
-- policy inlined current_setting() directly instead of calling
-- current_tenant_id(). Same behavior, normalized for consistency.
-- ═══════════════════════════════════════════════════════════════

DROP POLICY IF EXISTS tenant_isolation ON audit_chain_log;
CREATE POLICY tenant_isolation ON audit_chain_log
    AS RESTRICTIVE FOR ALL TO app_user
    USING (tenant_id = current_tenant_id())
    WITH CHECK (tenant_id = current_tenant_id());

DROP POLICY IF EXISTS bypass_rls ON audit_chain_log;
CREATE POLICY bypass_rls ON audit_chain_log
    AS PERMISSIVE FOR ALL TO senti_rls_bypass
    USING (TRUE) WITH CHECK (TRUE);

-- ═══════════════════════════════════════════════════════════════
-- STEP 5 — Re-apply the baseline privilege grant.
--
-- `GRANT ... ON ALL TABLES IN SCHEMA public` (as originally run in
-- 20250101000013_security_hardening.sql) only affects tables that existed
-- at the moment it executed. Every table created in a later migration
-- (014, 016, 018, 019, 020, 021, and this one) never actually received
-- these grants — meaning app_user may not have had SELECT/INSERT/UPDATE
-- privileges on most of the tables this migration just added RLS to,
-- independent of the RLS policies themselves. Re-running this is
-- idempotent and safe.
-- ═══════════════════════════════════════════════════════════════

GRANT SELECT, INSERT, UPDATE ON ALL TABLES IN SCHEMA public TO app_user;
GRANT USAGE ON ALL SEQUENCES IN SCHEMA public TO app_user;
