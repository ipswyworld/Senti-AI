-- migrations/20250101000125_agent_missions.sql
--
-- Mission dispatch (MASTER_WORK_QUEUE W24 + W10). A mission is a goal handed to one agent or to a small swarm of agents
-- (tasks with dependencies). core/api/src/agent_missions.rs validates it with swarms/control_plane's SwarmCoordinator,
-- runs each task ON DEMAND through agent_invocation::run_platform_agent_for_mission (the same governed path as an
-- interactive call: tier check, daily budget, bounded steps, approval gate, audit with mission_id, memory), and moves
-- the mission through swarms/control_plane's MissionDispatchState transition table.
--
--   agent_missions             one row per mission; status is a MissionDispatchState name. Owned by user_hash (named so
--                              the DSR coverage check requires it in "download my data" and in account erasure).
--   agent_mission_tasks        one row per agent invocation in the mission; depends_on = indices of earlier tasks.
--   agent_mission_checkpoints  durable, tenant-scoped checkpoint trail (planning.rs's in-process CheckpointSystem is
--                              lost on restart and carries no tenant, so missions keep theirs here).
-- Tasks and checkpoints are deleted with their mission (ON DELETE CASCADE).

CREATE TABLE IF NOT EXISTS agent_missions (
    mission_id    UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_key    TEXT         NOT NULL,
    user_hash     TEXT         NOT NULL,
    caller_tier   TEXT         NOT NULL,
    tenant_id     TEXT,
    goal          TEXT         NOT NULL CHECK (length(goal) BETWEEN 1 AND 4000),
    status        TEXT         NOT NULL DEFAULT 'queued'
                               CHECK (status IN ('queued','dispatched','running','paused','completed','failed','cancelled')),
    plan          JSONB        NOT NULL DEFAULT '{}'::jsonb,
    result        JSONB,
    error         TEXT,
    created_at    TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    updated_at    TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    started_at    TIMESTAMPTZ,
    finished_at   TIMESTAMPTZ
);
CREATE INDEX IF NOT EXISTS idx_agent_missions_owner  ON agent_missions (tenant_key, user_hash, created_at DESC);
CREATE INDEX IF NOT EXISTS idx_agent_missions_active ON agent_missions (status) WHERE status IN ('queued','dispatched','running');

CREATE TABLE IF NOT EXISTS agent_mission_tasks (
    mission_id           UUID         NOT NULL REFERENCES agent_missions(mission_id) ON DELETE CASCADE,
    task_index           INT          NOT NULL CHECK (task_index >= 0),
    tenant_key           TEXT         NOT NULL,
    agent_key            TEXT         NOT NULL,
    input                TEXT         NOT NULL CHECK (length(input) BETWEEN 1 AND 4000),
    depends_on           INT[]        NOT NULL DEFAULT '{}',
    status               TEXT         NOT NULL DEFAULT 'pending'
                                      CHECK (status IN ('pending','running','completed','failed','approval_pending','skipped','cancelled')),
    attempts             INT          NOT NULL DEFAULT 0,
    run_id               UUID,
    stop_reason          TEXT,
    response             TEXT,
    approval_request_id  UUID,
    error                TEXT,
    started_at           TIMESTAMPTZ,
    finished_at          TIMESTAMPTZ,
    PRIMARY KEY (mission_id, task_index)
);

CREATE TABLE IF NOT EXISTS agent_mission_checkpoints (
    checkpoint_id  BIGSERIAL    PRIMARY KEY,
    mission_id     UUID         NOT NULL REFERENCES agent_missions(mission_id) ON DELETE CASCADE,
    tenant_key     TEXT         NOT NULL,
    state          TEXT         NOT NULL,
    detail         JSONB        NOT NULL DEFAULT '{}'::jsonb,
    recorded_at    TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_agent_mission_checkpoints ON agent_mission_checkpoints (mission_id, checkpoint_id);

-- Same tenant/personal-user isolation pair as agent_schedules (migration 118 / policy pairs in 124).
DO $$
DECLARE t TEXT;
BEGIN
    FOREACH t IN ARRAY ARRAY['agent_missions', 'agent_mission_tasks', 'agent_mission_checkpoints'] LOOP
        EXECUTE format('ALTER TABLE %I ENABLE ROW LEVEL SECURITY', t);
        EXECUTE format('DROP POLICY IF EXISTS tenant_isolation ON %I', t);
        EXECUTE format($p$CREATE POLICY tenant_isolation ON %I AS RESTRICTIVE FOR ALL TO app_user
                         USING (tenant_key = current_tenant_id() OR tenant_key = 'personal:' || current_user_id())
                         WITH CHECK (tenant_key = current_tenant_id() OR tenant_key = 'personal:' || current_user_id())$p$, t);
        EXECUTE format('DROP POLICY IF EXISTS app_user_permissive ON %I', t);
        EXECUTE format('CREATE POLICY app_user_permissive ON %I AS PERMISSIVE FOR ALL TO app_user USING (TRUE) WITH CHECK (TRUE)', t);
        EXECUTE format('DROP POLICY IF EXISTS bypass_rls ON %I', t);
        EXECUTE format('CREATE POLICY bypass_rls ON %I AS PERMISSIVE FOR ALL TO senti_rls_bypass USING (TRUE) WITH CHECK (TRUE)', t);
        EXECUTE format('GRANT SELECT, INSERT, UPDATE, DELETE ON %I TO app_user', t);
    END LOOP;
END $$;
GRANT USAGE, SELECT ON SEQUENCE agent_mission_checkpoints_checkpoint_id_seq TO app_user;
