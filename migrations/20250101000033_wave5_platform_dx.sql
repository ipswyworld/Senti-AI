-- migrations/20250101000033_wave5_platform_dx.sql
--
-- Track 2 Wave 5: Platform / Developer Experience — Plugin SDK, Semantic
-- Command System, AI Studio, AI-native Collaboration (presence-only first
-- slice, not full CRDT), Business Units. GraphQL/gRPC surfaces
-- deliberately not built (demand-driven per the plan, no real consumer
-- identified yet).

-- Plugin SDK: a plugin manifest, distinct from mcp_connections (a plugin
-- MAY register an MCP connection if it exposes tools, but a plugin can
-- also just be a dashboard/workflow template with no tools at all).
CREATE TABLE IF NOT EXISTS plugins (
    plugin_id       UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT,       -- NULL = platform-wide (marketplace) plugin, not tenant-specific
    plugin_key      TEXT        NOT NULL UNIQUE,
    display_name    TEXT        NOT NULL,
    description     TEXT,
    plugin_type     TEXT        NOT NULL, -- agent|dashboard|connector|workflow|industry_pack
    version         TEXT        NOT NULL DEFAULT '1.0.0',
    manifest        JSONB       NOT NULL DEFAULT '{}', -- entry points, required capabilities, config schema
    mcp_connection_id UUID      REFERENCES mcp_connections(connection_id),
    is_active       BOOLEAN     NOT NULL DEFAULT TRUE,
    installed_by    TEXT,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_plugins_tenant ON plugins(tenant_id, plugin_type);

-- Semantic Command System: natural-language phrase -> automation trigger.
CREATE TABLE IF NOT EXISTS semantic_commands (
    command_id      UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT,       -- NULL = platform-wide command
    phrase_patterns  TEXT[]      NOT NULL, -- e.g. ARRAY['pay salaries','run payroll']
    action_type      TEXT        NOT NULL, -- start_workflow|create_goal|call_tool
    action_ref       TEXT        NOT NULL, -- workflow definition_name / goal template / tool_name
    requires_approval BOOLEAN    NOT NULL DEFAULT FALSE,
    created_at       TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- AI Studio: user-configurable agent definitions, generalizing the
-- Digital Worker persona concept (Wave 3.21) into something a caller can
-- create without a code change.
CREATE TABLE IF NOT EXISTS studio_agents (
    agent_id        UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT        NOT NULL,
    agent_key       TEXT        NOT NULL,
    display_name    TEXT        NOT NULL,
    description     TEXT,
    system_prompt   TEXT,
    allowed_tools   TEXT[]      NOT NULL DEFAULT '{}',
    trigger_keywords TEXT[]     NOT NULL DEFAULT '{}',
    created_by      TEXT,
    is_active       BOOLEAN     NOT NULL DEFAULT TRUE,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(tenant_id, agent_key)
);

-- AI-native Collaboration: presence/locking first slice (who's viewing or
-- editing an artifact right now) — not full CRDT/OT co-editing, which
-- needs a real-time sync layer this sandbox can't build and verify
-- end-to-end in one pass. This is the honest, buildable first slice.
CREATE TABLE IF NOT EXISTS artifact_presence (
    presence_id     UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT        NOT NULL,
    artifact_ref     TEXT        NOT NULL, -- e.g. a created_file path from Response Composer, or a goal_id/workflow instance_id
    user_hash        TEXT        NOT NULL,
    mode             TEXT        NOT NULL DEFAULT 'viewing', -- viewing|editing
    last_seen_at     TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(tenant_id, artifact_ref, user_hash)
);
CREATE INDEX idx_artifact_presence_ref ON artifact_presence(tenant_id, artifact_ref);

-- Business Units / Branch Management
CREATE TABLE IF NOT EXISTS business_units (
    unit_id         UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT        NOT NULL,
    parent_unit_id  UUID        REFERENCES business_units(unit_id) ON DELETE SET NULL,
    name            TEXT        NOT NULL,
    unit_type       TEXT        NOT NULL DEFAULT 'branch', -- branch|department|region|subsidiary
    is_active       BOOLEAN     NOT NULL DEFAULT TRUE,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_business_units_tenant ON business_units(tenant_id, parent_unit_id);

ALTER TABLE plugins            ENABLE ROW LEVEL SECURITY;
ALTER TABLE semantic_commands   ENABLE ROW LEVEL SECURITY;
ALTER TABLE studio_agents       ENABLE ROW LEVEL SECURITY;
ALTER TABLE artifact_presence   ENABLE ROW LEVEL SECURITY;
ALTER TABLE business_units      ENABLE ROW LEVEL SECURITY;

-- plugins/semantic_commands are nullable-tenant (NULL = platform-wide),
-- so the standard exact-equality macro is wrong here — same NULL-aware
-- pattern as `announcements` from Track 1's RLS remediation.
DROP POLICY IF EXISTS tenant_or_platform ON plugins;
CREATE POLICY tenant_or_platform ON plugins
    AS RESTRICTIVE FOR ALL TO app_user
    USING (tenant_id IS NULL OR tenant_id = current_tenant_id())
    WITH CHECK (tenant_id IS NULL OR tenant_id = current_tenant_id());
DROP POLICY IF EXISTS bypass_rls ON plugins;
CREATE POLICY bypass_rls ON plugins AS PERMISSIVE FOR ALL TO senti_rls_bypass USING (TRUE) WITH CHECK (TRUE);

DROP POLICY IF EXISTS tenant_or_platform ON semantic_commands;
CREATE POLICY tenant_or_platform ON semantic_commands
    AS RESTRICTIVE FOR ALL TO app_user
    USING (tenant_id IS NULL OR tenant_id = current_tenant_id())
    WITH CHECK (tenant_id IS NULL OR tenant_id = current_tenant_id());
DROP POLICY IF EXISTS bypass_rls ON semantic_commands;
CREATE POLICY bypass_rls ON semantic_commands AS PERMISSIVE FOR ALL TO senti_rls_bypass USING (TRUE) WITH CHECK (TRUE);

DO $policies$ DECLARE
    tbl TEXT;
    tbls TEXT[] := ARRAY['studio_agents', 'artifact_presence', 'business_units'];
BEGIN
    FOREACH tbl IN ARRAY tbls LOOP
        EXECUTE format('
            DROP POLICY IF EXISTS tenant_isolation ON %I;
            CREATE POLICY tenant_isolation ON %I
                AS RESTRICTIVE FOR ALL TO app_user
                USING (tenant_id = current_tenant_id())
                WITH CHECK (tenant_id = current_tenant_id());
        ', tbl, tbl);
        EXECUTE format('
            DROP POLICY IF EXISTS bypass_rls ON %I;
            CREATE POLICY bypass_rls ON %I
                AS PERMISSIVE FOR ALL TO senti_rls_bypass
                USING (TRUE) WITH CHECK (TRUE);
        ', tbl, tbl);
    END LOOP;
END $policies$;

GRANT SELECT, INSERT, UPDATE ON ALL TABLES IN SCHEMA public TO app_user;
GRANT USAGE ON ALL SEQUENCES IN SCHEMA public TO app_user;
