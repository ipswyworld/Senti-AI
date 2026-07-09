-- migrations/20250101000044_role_assignments_and_rls_fixes.sql
--
-- Two independent fixes found while reconciling the missing base schema
-- (see 20250100000001-20250100000020, recovered from the old
-- data/warehouse/postgres_migrations/ directory):
--
-- 1. team_role_assignments and jit_access_requests were originally part of
--    data/warehouse/postgres_migrations/20250101000016_superadmin_unified.sql,
--    but both FK-reference platform_roles(role_id) — and the authoritative
--    platform_roles now comes from this migrations/ directory's own
--    20250101000020_senti_control_center.sql, not the recovered warehouse
--    schema. They're created here, after platform_roles exists, instead of
--    in the recovered 20250100000016 file (which runs before it).
--
-- 2. A prior audit pass claimed 7 tables from 20250101000033/000034 (plugins,
--    semantic_commands, studio_agents, artifact_presence, business_units,
--    data_catalog, data_quality_checks) were missing RLS entirely. On direct
--    re-verification that was wrong for 4 of them — a whitespace-sensitive
--    grep produced a false negative; all 7 already have
--    `ENABLE ROW LEVEL SECURITY`, and plugins/semantic_commands/data_catalog/
--    data_quality_checks already have real policies too. The genuine gap,
--    found on closer inspection: studio_agents, artifact_presence, and
--    business_units have RLS *enabled* but zero policies defined for them —
--    which doesn't leak data cross-tenant (Postgres defaults to deny-all
--    with RLS on and no policy), but does mean app_user gets zero rows back
--    from all three tables, a functional break rather than a security hole.
--    Adding the standard tenant_isolation + bypass_rls pair here, matching
--    the pattern already used for their sibling tables in the same file.

-- ═══════════════════════════════════════════════════════════════
-- 1. ROLE ASSIGNMENTS (moved forward from the recovered warehouse schema)
-- ═══════════════════════════════════════════════════════════════

CREATE TABLE IF NOT EXISTS team_role_assignments (
    assignment_id   UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id         UUID        NOT NULL REFERENCES team_members(user_id) ON DELETE CASCADE,
    role_id         UUID        NOT NULL REFERENCES platform_roles(role_id),
    -- Scope constraints
    tenant_scope    TEXT,       -- NULL = all tenants, else specific tenant_id
    env_scope       TEXT,       -- NULL = all, else 'staging'|'production'|'dev'
    resource_scope  TEXT,       -- e.g. 'services/fee-engine'
    -- Lifecycle
    granted_by      UUID        REFERENCES team_members(user_id),
    granted_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    expires_at      TIMESTAMPTZ,
    is_jit          BOOLEAN     NOT NULL DEFAULT FALSE,  -- just-in-time elevated access
    jit_reason      TEXT,
    revoked_by      UUID        REFERENCES team_members(user_id),
    revoked_at      TIMESTAMPTZ,
    is_active       BOOLEAN     NOT NULL DEFAULT TRUE,
    UNIQUE(user_id, role_id, tenant_scope, env_scope)
);
CREATE INDEX idx_role_assign_user ON team_role_assignments(user_id, is_active);
CREATE INDEX idx_role_assign_role ON team_role_assignments(role_id);
CREATE INDEX idx_role_assign_jit  ON team_role_assignments(is_jit, expires_at) WHERE is_jit = TRUE;

CREATE TABLE IF NOT EXISTS jit_access_requests (
    jit_id          UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    requester_id    UUID        NOT NULL REFERENCES team_members(user_id),
    role_id         UUID        NOT NULL REFERENCES platform_roles(role_id),
    tenant_scope    TEXT,
    env_scope       TEXT,
    reason          TEXT        NOT NULL,
    duration_hrs    INT         NOT NULL DEFAULT 4,
    status          TEXT        NOT NULL DEFAULT 'pending', -- pending|approved|denied|expired|revoked
    approved_by     UUID        REFERENCES team_members(user_id),
    approved_at     TIMESTAMPTZ,
    denied_by       UUID        REFERENCES team_members(user_id),
    denied_at       TIMESTAMPTZ,
    deny_reason     TEXT,
    assignment_id   UUID        REFERENCES team_role_assignments(assignment_id),
    expires_at      TIMESTAMPTZ,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_jit_requester ON jit_access_requests(requester_id, status);
CREATE INDEX idx_jit_pending   ON jit_access_requests(status, created_at) WHERE status = 'pending';

ALTER TABLE team_role_assignments ENABLE ROW LEVEL SECURITY;
ALTER TABLE jit_access_requests   ENABLE ROW LEVEL SECURITY;

-- Both use tenant_scope (nullable — NULL means "all tenants", a staff-side
-- grant, not a per-tenant row), the same NULL-aware pattern as
-- plugins/semantic_commands/announcements elsewhere in this schema.
DROP POLICY IF EXISTS tenant_or_platform ON team_role_assignments;
CREATE POLICY tenant_or_platform ON team_role_assignments
    AS RESTRICTIVE FOR ALL TO app_user
    USING (tenant_scope IS NULL OR tenant_scope = current_tenant_id())
    WITH CHECK (tenant_scope IS NULL OR tenant_scope = current_tenant_id());
DROP POLICY IF EXISTS bypass_rls ON team_role_assignments;
CREATE POLICY bypass_rls ON team_role_assignments
    AS PERMISSIVE FOR ALL TO senti_rls_bypass USING (TRUE) WITH CHECK (TRUE);

DROP POLICY IF EXISTS tenant_or_platform ON jit_access_requests;
CREATE POLICY tenant_or_platform ON jit_access_requests
    AS RESTRICTIVE FOR ALL TO app_user
    USING (tenant_scope IS NULL OR tenant_scope = current_tenant_id())
    WITH CHECK (tenant_scope IS NULL OR tenant_scope = current_tenant_id());
DROP POLICY IF EXISTS bypass_rls ON jit_access_requests;
CREATE POLICY bypass_rls ON jit_access_requests
    AS PERMISSIVE FOR ALL TO senti_rls_bypass USING (TRUE) WITH CHECK (TRUE);

-- ═══════════════════════════════════════════════════════════════
-- 2. MISSING POLICIES ON RLS-ENABLED-BUT-POLICYLESS TABLES
-- ═══════════════════════════════════════════════════════════════

DROP POLICY IF EXISTS tenant_isolation ON studio_agents;
CREATE POLICY tenant_isolation ON studio_agents
    AS RESTRICTIVE FOR ALL TO app_user
    USING (tenant_id = current_tenant_id())
    WITH CHECK (tenant_id = current_tenant_id());
DROP POLICY IF EXISTS bypass_rls ON studio_agents;
CREATE POLICY bypass_rls ON studio_agents
    AS PERMISSIVE FOR ALL TO senti_rls_bypass USING (TRUE) WITH CHECK (TRUE);

DROP POLICY IF EXISTS tenant_isolation ON artifact_presence;
CREATE POLICY tenant_isolation ON artifact_presence
    AS RESTRICTIVE FOR ALL TO app_user
    USING (tenant_id = current_tenant_id())
    WITH CHECK (tenant_id = current_tenant_id());
DROP POLICY IF EXISTS bypass_rls ON artifact_presence;
CREATE POLICY bypass_rls ON artifact_presence
    AS PERMISSIVE FOR ALL TO senti_rls_bypass USING (TRUE) WITH CHECK (TRUE);

DROP POLICY IF EXISTS tenant_isolation ON business_units;
CREATE POLICY tenant_isolation ON business_units
    AS RESTRICTIVE FOR ALL TO app_user
    USING (tenant_id = current_tenant_id())
    WITH CHECK (tenant_id = current_tenant_id());
DROP POLICY IF EXISTS bypass_rls ON business_units;
CREATE POLICY bypass_rls ON business_units
    AS PERMISSIVE FOR ALL TO senti_rls_bypass USING (TRUE) WITH CHECK (TRUE);
