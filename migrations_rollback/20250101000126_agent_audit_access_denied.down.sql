-- DOWN for 20250101000126_agent_audit_access_denied.sql   (runbook: docs/runbooks/migration_rollback.md)
--
-- Restores the kind CHECK from 20250101000111. Rows of kind 'access_denied' would violate it, so they are moved
-- to rollback_capture first (outside public; re-insert them after re-applying 126 if they are needed).

CREATE SCHEMA IF NOT EXISTS rollback_capture;
CREATE TABLE IF NOT EXISTS rollback_capture.m20250101000126_access_denied
    (LIKE agent_run_audit INCLUDING DEFAULTS);

INSERT INTO rollback_capture.m20250101000126_access_denied
SELECT * FROM agent_run_audit WHERE kind = 'access_denied';
DELETE FROM agent_run_audit WHERE kind = 'access_denied';

ALTER TABLE agent_run_audit DROP CONSTRAINT IF EXISTS agent_run_audit_kind_check;
ALTER TABLE agent_run_audit ADD CONSTRAINT agent_run_audit_kind_check
    CHECK (kind IN ('run_started','llm_call','tool_allowed','tool_denied',
                    'tool_approval_required','tool_result','run_finished'));
