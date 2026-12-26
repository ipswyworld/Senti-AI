-- migrations/20250101000132_platform_ops.sql
--
-- Phases 5-9 (docs/architecture/new_additions.md): the staff side. One connector registry for outside tools instead
-- of an integration per tool, CI runs read through it (release timeline, test health), the product roadmap, and
-- customer support tickets.

CREATE TABLE IF NOT EXISTS connectors (
    connector_key   TEXT        PRIMARY KEY,
    display_name    TEXT        NOT NULL,
    category        TEXT        NOT NULL,
    -- http_health: GET base_url, healthy on 2xx.  github_actions: base_url is owner/repo.
    kind            TEXT        NOT NULL CHECK (kind IN ('http_health', 'github_actions')),
    base_url        TEXT        NOT NULL,
    -- "Open in tool" link for staff.
    open_url        TEXT,
    enabled         BOOLEAN     NOT NULL DEFAULT TRUE,
    health_status   TEXT        NOT NULL DEFAULT 'unknown' CHECK (health_status IN ('unknown', 'healthy', 'failing')),
    last_error      TEXT,
    last_sync_at    TIMESTAMPTZ,
    created_by      TEXT        NOT NULL,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS connector_metrics (
    connector_key  TEXT             NOT NULL REFERENCES connectors(connector_key) ON DELETE CASCADE,
    metric         TEXT             NOT NULL,
    value          DOUBLE PRECISION NOT NULL,
    recorded_at    TIMESTAMPTZ      NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_connector_metrics ON connector_metrics (connector_key, metric, recorded_at DESC);

CREATE TABLE IF NOT EXISTS ci_runs (
    connector_key  TEXT        NOT NULL REFERENCES connectors(connector_key) ON DELETE CASCADE,
    run_id         BIGINT      NOT NULL,
    workflow       TEXT        NOT NULL,
    branch         TEXT,
    commit_sha     TEXT        NOT NULL,
    title          TEXT,
    event          TEXT,
    status         TEXT        NOT NULL,
    conclusion     TEXT,
    url            TEXT,
    started_at     TIMESTAMPTZ NOT NULL,
    updated_at     TIMESTAMPTZ NOT NULL,
    PRIMARY KEY (connector_key, run_id)
);
CREATE INDEX IF NOT EXISTS idx_ci_runs_recent ON ci_runs (started_at DESC);

CREATE TABLE IF NOT EXISTS roadmap_items (
    item_id      UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    title        TEXT        NOT NULL,
    detail       TEXT,
    area         TEXT        NOT NULL DEFAULT 'general',
    stage        TEXT        NOT NULL DEFAULT 'idea' CHECK (stage IN ('idea', 'planned', 'building', 'released', 'dropped')),
    target_date  DATE,
    created_by   TEXT        NOT NULL,
    created_at   TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at   TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS support_tickets (
    ticket_id     UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    user_hash     TEXT        NOT NULL,
    tenant_id     TEXT,
    subject       TEXT        NOT NULL,
    body          TEXT        NOT NULL,
    priority      TEXT        NOT NULL DEFAULT 'normal' CHECK (priority IN ('low', 'normal', 'high', 'urgent')),
    status        TEXT        NOT NULL DEFAULT 'open' CHECK (status IN ('open', 'in_progress', 'waiting_on_customer', 'resolved')),
    assigned_to   TEXT,
    -- Shown to the customer.
    reply         TEXT,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    first_reply_at TIMESTAMPTZ,
    resolved_at   TIMESTAMPTZ,
    updated_at    TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_support_queue ON support_tickets (status, priority, created_at);
CREATE INDEX IF NOT EXISTS idx_support_mine ON support_tickets (user_hash, created_at DESC);

-- Staff-only tables: no app_user policy, so a customer connection sees nothing.
DO $$
DECLARE t TEXT;
BEGIN
    FOREACH t IN ARRAY ARRAY['connectors', 'connector_metrics', 'ci_runs', 'roadmap_items', 'support_tickets'] LOOP
        EXECUTE format('ALTER TABLE %I ENABLE ROW LEVEL SECURITY', t);
        EXECUTE format('DROP POLICY IF EXISTS bypass_rls ON %I', t);
        EXECUTE format('CREATE POLICY bypass_rls ON %I AS PERMISSIVE FOR ALL TO senti_rls_bypass USING (TRUE) WITH CHECK (TRUE)', t);
    END LOOP;
END $$;
-- A customer sees and opens their own tickets.
DROP POLICY IF EXISTS own_tickets ON support_tickets;
CREATE POLICY own_tickets ON support_tickets AS PERMISSIVE FOR ALL TO app_user
    USING (user_hash = current_user_id()) WITH CHECK (user_hash = current_user_id());
GRANT SELECT, INSERT ON support_tickets TO app_user;
