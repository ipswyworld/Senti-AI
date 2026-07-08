-- migrations/20250101000026_chronos_time_policies.sql
--
-- Track 2 Wave 0.4: Chronos OrganizationTimePolicy + UserTimeProfile —
-- the two concrete gaps named against an otherwise-stable, ~80%-done
-- Chronos engine (platform/chronos/REMAINING_INTEGRATIONS.md doesn't list
-- these explicitly, but SENTI_TODO.md names them and they're genuinely
-- absent: platform/chronos itself is a deliberately pure, DB-free crate
-- — confirmed via its own Cargo.toml comment ("no dependency on tokio,
-- sqlx, or any network stack") — so per-tenant/per-user *persistence* of
-- time preferences was never going to live there. `OrganizationClock`
-- (platform/chronos/src/organization.rs) already has the real logic
-- (business hours, cutoff-time roll-forward, timezone conversion); what
-- was missing is a place to store one of these per tenant, and an
-- equivalent per-user preference record, both looked up by
-- core/api/src/chronos_policy.rs (new).

CREATE TABLE IF NOT EXISTS organization_time_policies (
    tenant_id           TEXT        PRIMARY KEY REFERENCES tenants(tenant_id),
    timezone            TEXT        NOT NULL DEFAULT 'Africa/Nairobi',
    business_hours_start TIME       NOT NULL DEFAULT '08:00:00',
    business_hours_end  TIME        NOT NULL DEFAULT '17:00:00',
    cutoff_time         TIME        NOT NULL DEFAULT '15:30:00',
    calendar_code       TEXT        NOT NULL DEFAULT 'KE', -- business_day/holiday calendar code (platform/chronos::business_day)
    updated_by          TEXT,
    updated_at          TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS user_time_profiles (
    user_hash           TEXT        PRIMARY KEY REFERENCES users(user_hash),
    tenant_id           TEXT        NOT NULL,
    timezone            TEXT        NOT NULL DEFAULT 'Africa/Nairobi',
    locale               TEXT        NOT NULL DEFAULT 'en-KE',
    quiet_hours_start    TIME,       -- NULL = no quiet-hours preference set
    quiet_hours_end      TIME,
    updated_at           TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_user_time_profiles_tenant ON user_time_profiles(tenant_id);

-- Both tenant-scoped, same standard RLS pattern used throughout this schema.
ALTER TABLE organization_time_policies ENABLE ROW LEVEL SECURITY;
ALTER TABLE user_time_profiles         ENABLE ROW LEVEL SECURITY;

DO $policies$ DECLARE
    tbl TEXT;
    tbls TEXT[] := ARRAY['organization_time_policies', 'user_time_profiles'];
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

GRANT SELECT, INSERT, UPDATE ON ALL TABLES IN SCHEMA public TO app_user;
GRANT USAGE ON ALL SEQUENCES IN SCHEMA public TO app_user;
