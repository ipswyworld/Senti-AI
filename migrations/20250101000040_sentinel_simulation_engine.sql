-- migrations/20250101000040_sentinel_simulation_engine.sql
--
-- Sentinel Simulation Engine — deterministic synthetic-transaction-
-- scenario generator (no ML/GNN — that's explicitly blocked on Track 4's
-- unbuilt training pipeline, see the completion plan's own note). Lets
-- the Rule/Behavioral/Graph engines be validated against known-shape
-- test data without contaminating real production data or reporting.

ALTER TABLE payment_link_transactions ADD COLUMN IF NOT EXISTS is_simulated BOOLEAN NOT NULL DEFAULT FALSE;
COMMENT ON COLUMN payment_link_transactions.is_simulated IS
    'TRUE for synthetic rows inserted by the Sentinel Simulation Engine (core/api/src/sentinel_simulation.rs). Every production detection query in sentinel.rs must exclude is_simulated = TRUE rows.';

CREATE TABLE IF NOT EXISTS sentinel_simulation_runs (
    run_id          UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT        NOT NULL,
    typology        TEXT        NOT NULL, -- structuring|mule_account|account_takeover
    synthetic_subject_ref TEXT  NOT NULL, -- the fabricated payer_phone used for this run, so cleanup/lookup is scoped precisely
    expected_rule_names   TEXT[] NOT NULL, -- which detect_* rules SHOULD fire for this typology
    actual_rule_names_fired TEXT[],       -- filled in once run_simulation actually executes detection
    passed          BOOLEAN,              -- NULL until evaluated; TRUE if actual matches (is a superset of) expected
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    evaluated_at    TIMESTAMPTZ
);
CREATE INDEX idx_sentinel_sim_runs_tenant ON sentinel_simulation_runs(tenant_id, created_at DESC);

ALTER TABLE sentinel_simulation_runs ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS tenant_isolation ON sentinel_simulation_runs;
CREATE POLICY tenant_isolation ON sentinel_simulation_runs
    AS RESTRICTIVE FOR ALL TO app_user
    USING (tenant_id = current_tenant_id())
    WITH CHECK (tenant_id = current_tenant_id());
DROP POLICY IF EXISTS bypass_rls ON sentinel_simulation_runs;
CREATE POLICY bypass_rls ON sentinel_simulation_runs AS PERMISSIVE FOR ALL TO senti_rls_bypass USING (TRUE) WITH CHECK (TRUE);

GRANT SELECT, INSERT, UPDATE ON ALL TABLES IN SCHEMA public TO app_user;
GRANT USAGE ON ALL SEQUENCES IN SCHEMA public TO app_user;
