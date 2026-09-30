-- migrations/20250100000017_security_audit_fixes.sql
-- Recovered from data/warehouse/postgres_migrations/20250101000017_security_audit_fixes.sql.
-- Two lines removed: `ALTER TABLE team_role_assignments ENABLE ROW LEVEL SECURITY;` and
-- `ALTER TABLE jit_access_requests ENABLE ROW LEVEL SECURITY;` — those two tables were moved
-- to migrations/20250101000044_role_assignments_and_rls_fixes.sql (they FK-reference
-- platform_roles, which doesn't exist yet at this point in the migration order; RLS is now
-- enabled alongside their CREATE TABLE in that later file instead).

-- ═══════════════════════════════════════════════════════════════
-- 1. RLS POLICY TYPE FIXES
-- Ensure app_user has permissive policies so that restrictive policies can apply.
-- ═══════════════════════════════════════════════════════════════

DO $permissive_policies$ DECLARE
    tbl TEXT;
    tbls TEXT[] := ARRAY[
        'canonical_invoices','canonical_payments','canonical_customers',
        'gl_journal_entries','gl_account_balances','gl_accounts',
        'payroll_runs','payroll_slips','employees',
        'treasury_accounts','treasury_transactions',
        'credit_profiles','credit_applications',
        'pos_transactions','pos_sessions',
        'inventory_movements','inventory_products','inventory_stock',
        'purchase_orders','sacco_members','sacco_loans',
        'erp_sync_log','erp_conflicts','erp_connections',
        'approval_requests','approval_audit_log',
        'security_events','validation_violations'
    ];
BEGIN
    FOREACH tbl IN ARRAY tbls LOOP
        EXECUTE format('
            DROP POLICY IF EXISTS app_user_permissive ON %I;
            CREATE POLICY app_user_permissive ON %I
                AS PERMISSIVE
                FOR ALL
                TO app_user
                USING (TRUE)
                WITH CHECK (TRUE);
        ', tbl, tbl);
    END LOOP;
END $permissive_policies$;

-- ═══════════════════════════════════════════════════════════════
-- 2. ENABLE RLS ON LATER MIGRATION TABLES
-- ═══════════════════════════════════════════════════════════════

ALTER TABLE nhif_claims                 ENABLE ROW LEVEL SECURITY;
ALTER TABLE pharmacy_drug_categories    ENABLE ROW LEVEL SECURITY;
ALTER TABLE pharmacy_drugs              ENABLE ROW LEVEL SECURITY;
ALTER TABLE pharmacy_inventory          ENABLE ROW LEVEL SECURITY;
ALTER TABLE pharmacy_prescriptions      ENABLE ROW LEVEL SECURITY;
ALTER TABLE pharmacy_dispensing         ENABLE ROW LEVEL SECURITY;
ALTER TABLE pharmacy_controlled_log     ENABLE ROW LEVEL SECURITY;
ALTER TABLE clinic_patients             ENABLE ROW LEVEL SECURITY;
ALTER TABLE clinic_staff                ENABLE ROW LEVEL SECURITY;
ALTER TABLE clinic_visits               ENABLE ROW LEVEL SECURITY;
ALTER TABLE clinic_vitals               ENABLE ROW LEVEL SECURITY;
ALTER TABLE clinic_lab_tests            ENABLE ROW LEVEL SECURITY;
ALTER TABLE clinic_lab_requests         ENABLE ROW LEVEL SECURITY;
ALTER TABLE clinic_lab_results          ENABLE ROW LEVEL SECURITY;
ALTER TABLE esg_reports                 ENABLE ROW LEVEL SECURITY;
ALTER TABLE consent_records             ENABLE ROW LEVEL SECURITY;
ALTER TABLE legal_holds                 ENABLE ROW LEVEL SECURITY;
ALTER TABLE data_retention_policies     ENABLE ROW LEVEL SECURITY;

-- Apply standard tenant-isolation macro to newer tenant-scoped tables
DO $new_policies$ DECLARE
    tbl TEXT;
    tbls TEXT[] := ARRAY[
        'nhif_claims', 'pharmacy_drug_categories', 'pharmacy_drugs',
        'pharmacy_inventory', 'pharmacy_prescriptions', 'pharmacy_dispensing',
        'pharmacy_controlled_log', 'clinic_patients', 'clinic_staff',
        'clinic_visits', 'clinic_vitals', 'clinic_lab_tests',
        'clinic_lab_requests', 'clinic_lab_results', 'esg_reports',
        'consent_records', 'legal_holds', 'data_retention_policies'
    ];
BEGIN
    FOREACH tbl IN ARRAY tbls LOOP
        -- Restrictive policy: filters by current_tenant_id()
        EXECUTE format('
            DROP POLICY IF EXISTS tenant_isolation ON %I;
            CREATE POLICY tenant_isolation ON %I
                AS RESTRICTIVE
                FOR ALL
                TO app_user
                USING (tenant_id = current_tenant_id())
                WITH CHECK (tenant_id = current_tenant_id());
        ', tbl, tbl);

        -- Permissive policy: defaults to true so restrictive runs
        EXECUTE format('
            DROP POLICY IF EXISTS app_user_permissive ON %I;
            CREATE POLICY app_user_permissive ON %I
                AS PERMISSIVE
                FOR ALL
                TO app_user
                USING (TRUE)
                WITH CHECK (TRUE);
        ', tbl, tbl);

        -- Bypass RLS for migrations/admin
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
END $new_policies$;

-- Grant privileges for new tables
GRANT SELECT, INSERT, UPDATE, DELETE ON ALL TABLES IN SCHEMA public TO app_user;
GRANT USAGE ON ALL SEQUENCES IN SCHEMA public TO app_user;

-- ═══════════════════════════════════════════════════════════════
-- 3. USER-SPECIFIC TABLES RLS POLICIES
-- ═══════════════════════════════════════════════════════════════

ALTER TABLE user_memory                  ENABLE ROW LEVEL SECURITY;
ALTER TABLE threads                      ENABLE ROW LEVEL SECURITY;
ALTER TABLE messages                     ENABLE ROW LEVEL SECURITY;
ALTER TABLE documents                    ENABLE ROW LEVEL SECURITY;

DO $user_policies$ DECLARE
    tbl TEXT;
    tbls TEXT[] := ARRAY['user_memory', 'threads', 'messages', 'documents'];
BEGIN
    FOREACH tbl IN ARRAY tbls LOOP
        -- `messages` has no user_hash column (it is scoped through threads), so this policy cannot be
        -- created on it and a fresh database aborted here. Skip tables without the column;
        -- 20250101000022_rls_coverage_remediation.sql adds messages' correct join-based policy.
        IF EXISTS (SELECT 1 FROM information_schema.columns
                   WHERE table_schema = current_schema() AND table_name = tbl AND column_name = 'user_hash') THEN
            EXECUTE format('
                DROP POLICY IF EXISTS user_isolation ON %I;
                CREATE POLICY user_isolation ON %I
                    AS RESTRICTIVE
                    FOR ALL
                    TO app_user
                    USING (user_hash = current_user_id());
            ', tbl, tbl);
        END IF;

        EXECUTE format('
            DROP POLICY IF EXISTS app_user_permissive ON %I;
            CREATE POLICY app_user_permissive ON %I
                AS PERMISSIVE
                FOR ALL
                TO app_user
                USING (TRUE)
                WITH CHECK (TRUE);
        ', tbl, tbl);
    END LOOP;
END $user_policies$;

-- ═══════════════════════════════════════════════════════════════
-- 4. FINANCIAL PRECISION TYPE CONVERSIONS
-- Convert subscription price, amount, and max_loan_amount to NUMERIC(18,2).
-- ═══════════════════════════════════════════════════════════════

ALTER TABLE senti_subscriptions ALTER COLUMN price TYPE NUMERIC(18,2);
ALTER TABLE subscriptions ALTER COLUMN amount TYPE NUMERIC(18,2);
ALTER TABLE tenant_policies ALTER COLUMN max_loan_amount TYPE NUMERIC(18,2);

-- ═══════════════════════════════════════════════════════════════
-- 5. ROLE TABLE TENANT SCOPE ENHANCEMENT
-- Make tenant_id in user_roles NULL-able instead of default empty string.
-- ═══════════════════════════════════════════════════════════════

-- tenant_id is part of the primary key (user_hash, role, tenant_id), and a PK column cannot be NULL-able, so
-- DROP NOT NULL aborted a fresh database here. Replace the PK with an equivalent uniqueness rule that treats
-- NULL (global scope) as one distinct scope, then relax the column.
ALTER TABLE user_roles DROP CONSTRAINT IF EXISTS user_roles_pkey;
CREATE UNIQUE INDEX IF NOT EXISTS user_roles_scope_uniq ON user_roles (user_hash, role, COALESCE(tenant_id, ''));
ALTER TABLE user_roles ALTER COLUMN tenant_id DROP DEFAULT;
ALTER TABLE user_roles ALTER COLUMN tenant_id DROP NOT NULL;
UPDATE user_roles SET tenant_id = NULL WHERE tenant_id = '';

-- ═══════════════════════════════════════════════════════════════
-- 6. PII CLEANUP & ENVELOPE ENCRYPTION DEPRECATION
-- Clear plaintext columns after confirming shadow columns are loaded.
-- ═══════════════════════════════════════════════════════════════

UPDATE clinic_patients SET national_id = NULL WHERE national_id_enc IS NOT NULL;
UPDATE clinic_patients SET nhif_number = NULL WHERE nhif_number_enc IS NOT NULL;
UPDATE employees SET id_number = NULL WHERE id_number_enc IS NOT NULL;
UPDATE employees SET kra_pin = NULL WHERE kra_pin_enc IS NOT NULL;
UPDATE employees SET bank_account = NULL WHERE bank_account_enc IS NOT NULL;
UPDATE employees SET mpesa_number = NULL WHERE mpesa_number_enc IS NOT NULL;
UPDATE canonical_customers SET tax_number = NULL WHERE tax_number_enc IS NOT NULL;
