-- migrations/20250101000045_mcp_layer_quotas_caching_auth_health_audit.sql
--
-- Track 2 [AI/LLM Infrastructure] #14 (MCP Layer completion), second pass.
-- 20250101000027_mcp_layer_completion.sql's own comment left quotas/
-- caching/authentication/health/audit explicitly for later ("this is the
-- first slice") - this is that later pass. Five of the ten named
-- connectors/ai/mcp/{...}/ sub-components; `server` (Senti acting as an
-- MCP server rather than a client) is a separate, larger concern not
-- attempted here.

-- ── QUOTAS ────────────────────────────────────────────────────────
-- Per-connection call-rate limits. A usage log (not just a counter) so
-- "calls in the last N minutes" can be computed exactly on read rather
-- than trusting a counter that could drift from crashes/races - the same
-- reasoning payment_link_reversals used for an auditable trail over a
-- mutable running total.
CREATE TABLE IF NOT EXISTS mcp_connection_quotas (
    connection_id       UUID        PRIMARY KEY REFERENCES mcp_connections(connection_id) ON DELETE CASCADE,
    max_calls_per_minute INT        NOT NULL DEFAULT 60,
    max_calls_per_day    INT        NOT NULL DEFAULT 10000,
    updated_at           TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS mcp_tool_call_log (
    call_id       UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    connection_id UUID        NOT NULL REFERENCES mcp_connections(connection_id) ON DELETE CASCADE,
    tool_name     TEXT        NOT NULL,
    called_at     TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    -- populated after the call resolves; NULL while in flight so a quota
    -- check can also see "how many calls are currently outstanding"
    succeeded     BOOLEAN,
    latency_ms    INT,
    error_summary TEXT
);
CREATE INDEX idx_mcp_call_log_conn_time ON mcp_tool_call_log(connection_id, called_at DESC);

-- ── CACHING ───────────────────────────────────────────────────────
-- Tool-call result cache, keyed by connection + tool + a hash of the
-- request args (not the raw args, to keep the key bounded and avoid
-- storing potentially sensitive args twice). TTL is per-entry, not
-- global, since different tools have very different staleness
-- tolerances (a static reference-data tool vs. a live balance lookup).
CREATE TABLE IF NOT EXISTS mcp_tool_cache (
    cache_key     TEXT        PRIMARY KEY, -- connection_id:tool_name:args_hash
    connection_id UUID        NOT NULL REFERENCES mcp_connections(connection_id) ON DELETE CASCADE,
    tool_name     TEXT        NOT NULL,
    args_hash     TEXT        NOT NULL,
    result        JSONB       NOT NULL,
    cached_at     TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    expires_at    TIMESTAMPTZ NOT NULL
);
CREATE INDEX idx_mcp_tool_cache_expiry ON mcp_tool_cache(expires_at);

-- ── AUTHENTICATION ───────────────────────────────────────────────────
-- mcp_connections already stores access_token/refresh_token/auth_type -
-- what's missing is expiry tracking so a caller can tell "this token is
-- about to expire, refresh it" before a call fails with 401, rather than
-- discovering expiry reactively.
ALTER TABLE mcp_connections ADD COLUMN IF NOT EXISTS token_expires_at TIMESTAMPTZ;
ALTER TABLE mcp_connections ADD COLUMN IF NOT EXISTS last_token_refresh_at TIMESTAMPTZ;
ALTER TABLE mcp_connections ADD COLUMN IF NOT EXISTS token_refresh_failures INT NOT NULL DEFAULT 0;

-- ── HEALTH ────────────────────────────────────────────────────────
-- Periodic health-check history, mirroring the pattern
-- models/senti_ml/markets/sources/source_registry.py's health_check()
-- already uses for market data sources (test_connection() per source,
-- recorded outcome) - same idea, applied to MCP connections instead.
CREATE TABLE IF NOT EXISTS mcp_health_checks (
    check_id      UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    connection_id UUID        NOT NULL REFERENCES mcp_connections(connection_id) ON DELETE CASCADE,
    checked_at    TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    is_healthy    BOOLEAN     NOT NULL,
    latency_ms    INT,
    error_summary TEXT
);
CREATE INDEX idx_mcp_health_checks_conn_time ON mcp_health_checks(connection_id, checked_at DESC);

-- Denormalized current-status columns on mcp_connections itself, updated
-- alongside every health check row - lets a caller check "is this
-- connection healthy right now" with a single-row lookup instead of
-- always querying the check-history table.
ALTER TABLE mcp_connections ADD COLUMN IF NOT EXISTS is_healthy BOOLEAN;
ALTER TABLE mcp_connections ADD COLUMN IF NOT EXISTS last_health_check_at TIMESTAMPTZ;
ALTER TABLE mcp_connections ADD COLUMN IF NOT EXISTS consecutive_health_failures INT NOT NULL DEFAULT 0;

-- ── AUDIT ─────────────────────────────────────────────────────────
-- Lifecycle and administrative events for an MCP connection - registration,
-- deregistration, permission changes, quota changes - distinct from
-- mcp_tool_call_log (which is call-level telemetry) and from the
-- Track 0 root audit/ Decision Log (which aggregates across the whole
-- platform, not MCP-specific). This is the MCP-scoped raw event writer,
-- same split as agents/base/audit.rs vs. swarms/governance/audit.rs vs.
-- the root audit/ aggregator.
CREATE TABLE IF NOT EXISTS mcp_audit_log (
    audit_id      UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    connection_id UUID        REFERENCES mcp_connections(connection_id) ON DELETE SET NULL,
    event_type    TEXT        NOT NULL, -- registered|deregistered|permission_changed|quota_changed|token_refreshed
    actor         TEXT        NOT NULL,
    detail        JSONB,
    occurred_at   TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_mcp_audit_log_conn_time ON mcp_audit_log(connection_id, occurred_at DESC);
