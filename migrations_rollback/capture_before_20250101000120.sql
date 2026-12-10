-- Pre-migration capture for 20250101000120_studio_agents_personal_namespace.sql
--
-- 120 is a data-only migration (UPDATE studio_agents SET is_active = FALSE WHERE tenant_id = 'personal'). Postgres
-- keeps no record of which rows it changed, so its down script can only reactivate rows that were captured here
-- BEFORE the forward migration ran. Run this immediately before applying 120 (the runbook's pre-migration step).
-- Idempotent: re-running adds nothing already captured. Lives outside public, so it never touches the app schema.

CREATE SCHEMA IF NOT EXISTS rollback_capture;

CREATE TABLE IF NOT EXISTS rollback_capture.m20250101000120_studio_agents (
    agent_id    UUID PRIMARY KEY,
    captured_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

INSERT INTO rollback_capture.m20250101000120_studio_agents (agent_id)
SELECT agent_id FROM studio_agents WHERE tenant_id = 'personal' AND is_active = TRUE
ON CONFLICT (agent_id) DO NOTHING;
