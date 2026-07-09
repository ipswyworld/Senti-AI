-- migrations/20250100000016_team_members_and_platform_ops.sql
-- Recovered from data/warehouse/postgres_migrations/20250101000016_superadmin_unified.sql
-- (the old, unapplied parallel migration directory) as part of reconciling the
-- real `migrations/` directory, which was missing its entire base schema
-- (users/tenants/team_members/etc. — everything migrations/20250101000020+
-- assume already exist via foreign key).
--
-- Three sections were deliberately REMOVED from the original file, not just
-- copied forward:
--   1. platform_roles CREATE TABLE + seed INSERT — migrations/20250101000020
--      creates its own, newer, authoritative platform_roles (10 columns:
--      role_id, role_key, display_name, category, description, risk_level,
--      requires_approval, default_template, is_active, created_at) with a
--      different/updated role catalog. Since both used
--      `CREATE TABLE IF NOT EXISTS`, keeping this original 14-column version
--      here (with requires_mfa/is_system_role/max_session_hrs/nav_sections/
--      allowed_actions instead of default_template) would make it win by
--      running first, causing migration 20's CREATE to silently no-op and
--      its INSERT (which references the now-missing default_template column)
--      to fail outright.
--   2. team_role_assignments and jit_access_requests — both FK-reference
--      platform_roles(role_id). Since the authoritative platform_roles now
--      comes from migrations/20250101000020 (which runs AFTER this file in
--      sort order), these two tables were moved forward into
--      migrations/20250101000044_role_assignments_and_rls_fixes.sql instead,
--      alongside the RLS policies that would otherwise reference them before
--      they exist.
--
-- Everything else below (team_members, cloud_providers, global_feature_flags,
-- platform_changelog, announcements) is unchanged from the original file.

-- ═══════════════════════════════════════════════════════════════
-- TEAM MEMBERS — work email + immutable employee ID
-- ═══════════════════════════════════════════════════════════════

CREATE TABLE IF NOT EXISTS team_members (
    user_id         UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    employee_id     TEXT        NOT NULL UNIQUE,  -- SENTI-00001, never changes
    work_email      TEXT        NOT NULL UNIQUE,  -- login identity, can change
    first_name      TEXT        NOT NULL,
    last_name       TEXT        NOT NULL,
    display_name    TEXT        GENERATED ALWAYS AS (first_name || ' ' || last_name) STORED,
    department      TEXT,
    team            TEXT,
    job_title       TEXT,
    staff_code      TEXT,                         -- optional org-specific code
    phone           TEXT,
    avatar_url      TEXT,
    status          TEXT        NOT NULL DEFAULT 'active', -- active|suspended|offboarded
    mfa_enabled     BOOLEAN     NOT NULL DEFAULT FALSE,
    sso_provider    TEXT,                         -- google|microsoft|okta|none
    sso_subject     TEXT,                         -- SSO subject claim
    last_login_at   TIMESTAMPTZ,
    last_login_ip   TEXT,
    invited_by      UUID        REFERENCES team_members(user_id),
    invited_at      TIMESTAMPTZ,
    onboarded_at    TIMESTAMPTZ,
    offboarded_at   TIMESTAMPTZ,
    offboarded_by   UUID        REFERENCES team_members(user_id),
    notes           TEXT,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_team_email    ON team_members(work_email);
CREATE INDEX idx_team_status   ON team_members(status);
CREATE INDEX idx_team_dept     ON team_members(department, team);

-- Auto-generate employee_id sequence
CREATE SEQUENCE IF NOT EXISTS employee_id_seq START 1;
CREATE OR REPLACE FUNCTION generate_employee_id()
RETURNS TRIGGER LANGUAGE plpgsql AS $$
BEGIN
    IF NEW.employee_id IS NULL OR NEW.employee_id = '' THEN
        NEW.employee_id := 'SENTI-' || LPAD(nextval('employee_id_seq')::TEXT, 5, '0');
    END IF;
    RETURN NEW;
END;
$$;
CREATE OR REPLACE TRIGGER before_insert_team_member
    BEFORE INSERT ON team_members
    FOR EACH ROW EXECUTE FUNCTION generate_employee_id();

-- ═══════════════════════════════════════════════════════════════
-- PROVIDER REGISTRY
-- ═══════════════════════════════════════════════════════════════

CREATE TABLE IF NOT EXISTS cloud_providers (
    provider_id     UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    name            TEXT        NOT NULL,             -- AWS Production
    provider_type   TEXT        NOT NULL,             -- aws|gcp|azure|oracle|digitalocean|hetzner|hf_spaces|on_prem
    region          TEXT,
    account_id      TEXT,                             -- AWS account ID, GCP project ID, etc.
    status          TEXT        NOT NULL DEFAULT 'active',
    node_count      INT         NOT NULL DEFAULT 0,
    cost_today_usd  NUMERIC(12,2),
    cost_mtd_usd    NUMERIC(12,2),
    credentials_ref TEXT,                             -- Secrets Manager key path
    config          JSONB       NOT NULL DEFAULT '{}',
    last_synced_at  TIMESTAMPTZ,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

INSERT INTO cloud_providers (name, provider_type, region, status) VALUES
    ('On-Premises Primary', 'on_prem',   'Nairobi, KE',   'active'),
    ('HuggingFace Spaces',  'hf_spaces', 'Global',        'active'),
    ('AWS East Africa',     'aws',       'af-south-1',    'pending'),
    ('Oracle Cloud KE',     'oracle',    'me-jeddah-1',   'pending'),
    ('GCP Africa',          'gcp',       'africa-south1', 'pending')
ON CONFLICT DO NOTHING;

-- ═══════════════════════════════════════════════════════════════
-- FEATURE FLAGS
-- ═══════════════════════════════════════════════════════════════

CREATE TABLE IF NOT EXISTS global_feature_flags (
    flag_id         UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    key             TEXT        NOT NULL UNIQUE,
    name            TEXT        NOT NULL,
    description     TEXT,
    enabled_global  BOOLEAN     NOT NULL DEFAULT FALSE,
    rollout_percent INT         NOT NULL DEFAULT 0,   -- 0-100
    tenant_overrides JSONB      NOT NULL DEFAULT '{}', -- {tenant_id: true|false}
    tier_overrides  JSONB       NOT NULL DEFAULT '{}', -- {personal: false, business: true}
    created_by      UUID        REFERENCES team_members(user_id),
    updated_by      UUID        REFERENCES team_members(user_id),
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- ═══════════════════════════════════════════════════════════════
-- CHANGELOG
-- ═══════════════════════════════════════════════════════════════

CREATE TABLE IF NOT EXISTS platform_changelog (
    change_id       UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    version         TEXT        NOT NULL,
    title           TEXT        NOT NULL,
    description     TEXT,
    change_type     TEXT        NOT NULL DEFAULT 'feature', -- feature|fix|security|breaking|deprecation
    affected_areas  TEXT[]      NOT NULL DEFAULT '{}',
    deployed_by     UUID        REFERENCES team_members(user_id),
    deployed_at     TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- ═══════════════════════════════════════════════════════════════
-- ANNOUNCEMENTS
-- ═══════════════════════════════════════════════════════════════

CREATE TABLE IF NOT EXISTS announcements (
    announcement_id UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT,       -- NULL = all tenants
    title           TEXT        NOT NULL,
    body            TEXT        NOT NULL,
    type            TEXT        NOT NULL DEFAULT 'info', -- info|warning|critical|maintenance
    target_roles    TEXT[]      NOT NULL DEFAULT '{}',   -- empty = all users
    show_from       TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    show_until      TIMESTAMPTZ,
    created_by      UUID        REFERENCES team_members(user_id),
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_announce_tenant ON announcements(tenant_id, show_from, show_until);
