-- migrations/20250101000030_planning_execution_engine.sql
--
-- Track 2 Wave 2.13: Planning & Execution Engine — first slice.
--
-- Built fresh here rather than extending `swarms/missions/` — that crate
-- has the right file scaffolding (`planner.rs`, `decomposition.rs`,
-- `dependency_graph.rs`, `execution_plan.rs`) but every one of those
-- specific files is a 3-4 line stub (confirmed by reading them directly),
-- and the crate is part of the dormant swarm/agent System B (zero Cargo
-- dependency from core/api, per Track 1's finding) — extending a stub
-- inside a disconnected crate would produce more dead code, not a working
-- planning engine. Same precedent as the Policy Engine (Wave 1.10):
-- build fresh in the live path.
--
-- Goal decomposition here is caller-specified (the caller provides the
-- ordered sub-steps), not LLM-driven auto-decomposition — that's real
-- future work needing inference-layer integration, out of scope for a
-- first slice that needs to actually track and execute goals today.

CREATE TABLE IF NOT EXISTS goals (
    goal_id         UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT        NOT NULL,
    parent_goal_id  UUID        REFERENCES goals(goal_id) ON DELETE CASCADE,
    description     TEXT        NOT NULL,
    status          TEXT        NOT NULL DEFAULT 'pending', -- pending|in_progress|completed|failed|cancelled
    created_by      TEXT,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    completed_at    TIMESTAMPTZ
);
CREATE INDEX idx_goals_tenant  ON goals(tenant_id, status);
CREATE INDEX idx_goals_parent  ON goals(parent_goal_id);

CREATE TABLE IF NOT EXISTS goal_steps (
    step_id         UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    goal_id         UUID        NOT NULL REFERENCES goals(goal_id) ON DELETE CASCADE,
    tenant_id       TEXT        NOT NULL,
    sequence_order  INT         NOT NULL,
    description     TEXT        NOT NULL,
    tool_name       TEXT,       -- optional: a core::tools::registry tool this step executes
    tool_params     JSONB       NOT NULL DEFAULT '{}',
    status          TEXT        NOT NULL DEFAULT 'pending', -- pending|in_progress|completed|failed|skipped
    result          JSONB,
    error           TEXT,
    started_at      TIMESTAMPTZ,
    completed_at    TIMESTAMPTZ,
    UNIQUE(goal_id, sequence_order)
);
CREATE INDEX idx_goal_steps_goal ON goal_steps(goal_id, sequence_order);

ALTER TABLE goals      ENABLE ROW LEVEL SECURITY;
ALTER TABLE goal_steps ENABLE ROW LEVEL SECURITY;

DROP POLICY IF EXISTS tenant_isolation ON goals;
CREATE POLICY tenant_isolation ON goals
    AS RESTRICTIVE FOR ALL TO app_user
    USING (tenant_id = current_tenant_id())
    WITH CHECK (tenant_id = current_tenant_id());
DROP POLICY IF EXISTS bypass_rls ON goals;
CREATE POLICY bypass_rls ON goals
    AS PERMISSIVE FOR ALL TO senti_rls_bypass USING (TRUE) WITH CHECK (TRUE);

DROP POLICY IF EXISTS tenant_isolation ON goal_steps;
CREATE POLICY tenant_isolation ON goal_steps
    AS RESTRICTIVE FOR ALL TO app_user
    USING (tenant_id = current_tenant_id())
    WITH CHECK (tenant_id = current_tenant_id());
DROP POLICY IF EXISTS bypass_rls ON goal_steps;
CREATE POLICY bypass_rls ON goal_steps
    AS PERMISSIVE FOR ALL TO senti_rls_bypass USING (TRUE) WITH CHECK (TRUE);

GRANT SELECT, INSERT, UPDATE ON ALL TABLES IN SCHEMA public TO app_user;
GRANT USAGE ON ALL SEQUENCES IN SCHEMA public TO app_user;
