-- migrations/20250101000059_request_replay_log.sql
--
-- Final Remediation Part 4 (task #101): real request/response capture for
-- replay/debugging. Keyed by the same request_id
-- core/api/src/observability/request_tracing.rs already generates/
-- propagates (tower_http's SetRequestIdLayer/PropagateRequestIdLayer,
-- real, already wired) - not a second id scheme. Bodies are masked via
-- observability::pii::sanitize_log_message (real regex substitution,
-- fixed same pass - was previously a documented-but-unapplied no-op)
-- and size-capped before storage, and this table has no RLS tenant
-- policy of its own restricting reads by design: it's an ops/debugging
-- surface, gated by the real admin-only route registration instead (see
-- core/api/src/observability/replay.rs).

CREATE TABLE IF NOT EXISTS request_replay_log (
    request_id      UUID        PRIMARY KEY,
    tenant_id       TEXT,
    method          TEXT        NOT NULL,
    path            TEXT        NOT NULL,
    request_headers JSONB,
    request_body    TEXT,        -- PII-masked, size-capped (see replay.rs::MAX_CAPTURED_BODY_BYTES)
    response_status INTEGER,
    response_body   TEXT,        -- PII-masked, size-capped
    latency_ms      INTEGER,
    captured_at     TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_request_replay_log_captured_at
    ON request_replay_log (captured_at DESC);

CREATE INDEX IF NOT EXISTS idx_request_replay_log_tenant
    ON request_replay_log (tenant_id);

-- Retention: replay capture is a debugging aid, not an audit-of-record
-- (that's audit_chain_log's job, already real) - old entries are safe to
-- prune. No automatic job wired here (matches this table's own narrow,
-- opt-in-sample-rate scope) but the index above makes a future
-- `DELETE ... WHERE captured_at < NOW() - INTERVAL '30 days'` cheap
-- whenever that retention job is added.
