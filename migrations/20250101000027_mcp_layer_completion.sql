-- migrations/20250101000027_mcp_layer_completion.sql
--
-- Track 2 Wave 1.8: MCP Layer completion.
--
-- `mcp_connections` already existed (registration storage) and
-- `core::mcp_client::loader::load_mcp_tools` already reads
-- `discovered_tools` — but nothing ever actually populated
-- `discovered_tools` by calling a connected server (no real "discovery"),
-- there was no way to enable/disable individual tools on a connection
-- (all-or-nothing at the connection level via `is_active`), and no
-- version tracking when a server's tool schema changed on re-discovery.
-- This migration adds exactly those three things; `connectors/ai/mcp/
-- {registry,server,discovery,permissions,quotas,caching,authentication,
-- health,versioning,audit}/`'s emptiness noted in SENTI_TODO.md is
-- addressed here for registry/discovery/permissions/versioning — quotas/
-- caching/authentication/health/audit are left for a later pass (this is
-- the "first slice," per the Track 2 plan's own sequencing principle).

ALTER TABLE mcp_connections ADD COLUMN IF NOT EXISTS schema_version INT NOT NULL DEFAULT 1;
ALTER TABLE mcp_connections ADD COLUMN IF NOT EXISTS last_discovered_at TIMESTAMPTZ;

CREATE TABLE IF NOT EXISTS mcp_tool_permissions (
    permission_id   UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    connection_id   UUID        NOT NULL REFERENCES mcp_connections(connection_id) ON DELETE CASCADE,
    tool_name       TEXT        NOT NULL,
    is_enabled      BOOLEAN     NOT NULL DEFAULT TRUE,
    disabled_by     TEXT,
    disabled_at     TIMESTAMPTZ,
    UNIQUE(connection_id, tool_name)
);
CREATE INDEX idx_mcp_tool_permissions_conn ON mcp_tool_permissions(connection_id);

CREATE TABLE IF NOT EXISTS mcp_tool_schema_history (
    history_id      UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    connection_id   UUID        NOT NULL REFERENCES mcp_connections(connection_id) ON DELETE CASCADE,
    schema_version  INT         NOT NULL,
    tools_snapshot  JSONB       NOT NULL,
    discovered_at   TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_mcp_schema_history_conn ON mcp_tool_schema_history(connection_id, schema_version DESC);
