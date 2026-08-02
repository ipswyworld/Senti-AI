-- migrations/20250101000096_flag_evaluations.sql
--
-- Analytics audit gap (task #331): feature_flags.rs's resolve_flag/
-- is_enabled never logged anything — a flag could be checked thousands of
-- times a day with zero record of which flags were actually evaluated, by
-- whom, or what the outcome was. Without this, "can we delete this flag
-- yet" or "is the rollout actually reaching who we think it is" had no
-- real answer.
CREATE TABLE IF NOT EXISTS flag_evaluations (
    eval_id      BIGSERIAL   PRIMARY KEY,
    flag_key     TEXT        NOT NULL,
    tenant_id    TEXT,
    tier         TEXT,
    enabled      BOOLEAN     NOT NULL,
    evaluated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_flag_evaluations_key_time
    ON flag_evaluations(flag_key, evaluated_at DESC);

ALTER TABLE flag_evaluations ENABLE ROW LEVEL SECURITY;
-- Platform-wide data (which flags are live where), not tenant data, same
-- reasoning as data_governance_defaults' read_all policy — access control
-- for the admin-only read endpoint is enforced in the Rust handler
-- (staff role check), not via RLS tenant scoping, since this table has no
-- meaningful tenant_id to scope by (evaluations span every tenant).
DROP POLICY IF EXISTS read_all ON flag_evaluations;
CREATE POLICY read_all ON flag_evaluations AS PERMISSIVE FOR SELECT TO app_user USING (TRUE);
DROP POLICY IF EXISTS insert_own ON flag_evaluations;
CREATE POLICY insert_own ON flag_evaluations AS PERMISSIVE FOR INSERT TO app_user WITH CHECK (TRUE);
DROP POLICY IF EXISTS bypass_rls ON flag_evaluations;
CREATE POLICY bypass_rls ON flag_evaluations AS PERMISSIVE FOR ALL TO senti_rls_bypass USING (TRUE) WITH CHECK (TRUE);

GRANT SELECT, INSERT, UPDATE ON ALL TABLES IN SCHEMA public TO app_user;
GRANT USAGE ON ALL SEQUENCES IN SCHEMA public TO app_user;
