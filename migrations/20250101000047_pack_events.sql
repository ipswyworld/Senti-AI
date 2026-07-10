-- migrations/20250101000047_pack_events.sql
--
-- Open Items: packs/pack_common/ shared contract layer - the "events/"
-- piece. core/api/src/plugin_sdk.rs's install/uninstall handlers had no
-- lifecycle event trail before this (confirmed directly) - just a row
-- insert/update on `plugins` with no history of what happened when or
-- why. This is genuinely new persisted history, not a re-labeling of an
-- existing table.

CREATE TABLE IF NOT EXISTS pack_events (
    event_id      UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    pack_id       UUID        NOT NULL REFERENCES plugins(plugin_id) ON DELETE CASCADE,
    kind          TEXT        NOT NULL, -- installed|activated|deactivated|uninstalled|upgrade_started|upgrade_completed|failed
    detail        JSONB,
    actor         TEXT,
    occurred_at   TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_pack_events_pack_time ON pack_events(pack_id, occurred_at DESC);
