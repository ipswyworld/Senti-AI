-- migrations/20250101000032_continuous_learning_system.sql
--
-- Track 2 Wave 3.26: Continuous Learning System — operational rule
-- learning (distinct from Track 4's model training). Sequenced here
-- because it needs Decision Log (exists) and Company Memory (Wave 3.22,
-- built earlier in this same pass) to actually learn from. Tracks
-- candidate operational rules through Observation -> Evaluation -> Human
-- Approval -> Testing -> Deployment using the state_machine primitive
-- (Wave 1.6).

CREATE TABLE IF NOT EXISTS rule_candidates (
    candidate_id    UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT        NOT NULL,
    -- What pattern prompted this candidate rule, and where it came from —
    -- typically a recurring Sentinel detection or a cluster of similar
    -- decision_log entries.
    source_type     TEXT        NOT NULL, -- sentinel_detection|decision_pattern|manual
    source_ref       TEXT,
    proposed_rule    TEXT        NOT NULL, -- plain-language description of the candidate rule
    current_state    TEXT        NOT NULL DEFAULT 'observed',
    -- observed|evaluating|pending_approval|approved|rejected|testing|deployed
    evidence         JSONB       NOT NULL DEFAULT '{}',
    reviewed_by      TEXT,
    created_at       TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at       TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_rule_candidates_tenant ON rule_candidates(tenant_id, current_state);

ALTER TABLE rule_candidates ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS tenant_isolation ON rule_candidates;
CREATE POLICY tenant_isolation ON rule_candidates
    AS RESTRICTIVE FOR ALL TO app_user
    USING (tenant_id = current_tenant_id())
    WITH CHECK (tenant_id = current_tenant_id());
DROP POLICY IF EXISTS bypass_rls ON rule_candidates;
CREATE POLICY bypass_rls ON rule_candidates
    AS PERMISSIVE FOR ALL TO senti_rls_bypass USING (TRUE) WITH CHECK (TRUE);

GRANT SELECT, INSERT, UPDATE ON ALL TABLES IN SCHEMA public TO app_user;
GRANT USAGE ON ALL SEQUENCES IN SCHEMA public TO app_user;
