-- migrations/20250101000126_agent_audit_access_denied.sql
--
-- W21: a refused agent invocation leaves a durable audit row, not only a log line. Refusals come from the
-- tier gate on the public route, from the public route refusing an internal agent, and from the service-account
-- scope gate on the internal route (/internal/v2/agents/:key/invoke). A denied attempt on a privileged agent is
-- the event a security review needs to find, so it is stored next to the runs in agent_run_audit.
--
-- Adds one value, 'access_denied', to the kind CHECK; existing rows are unaffected.

ALTER TABLE agent_run_audit DROP CONSTRAINT IF EXISTS agent_run_audit_kind_check;
ALTER TABLE agent_run_audit ADD CONSTRAINT agent_run_audit_kind_check
    CHECK (kind IN ('run_started','llm_call','tool_allowed','tool_denied',
                    'tool_approval_required','tool_result','run_finished',
                    'access_denied'));
