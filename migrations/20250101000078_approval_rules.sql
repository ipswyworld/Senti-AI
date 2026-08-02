-- Real business-user approval-rule engine (audit gap: "Rule Engine
-- PARTIAL - AI-safety policy eval is real, no business-user 'IF X THEN
-- require approval' builder"). Before this, approvals.rs::submit_approval
-- only ever accepted one of 6 hardcoded operation_type strings - there
-- was no way for a tenant admin to define "if a journal_reverse exceeds
-- 500,000 KES, require approval" without a code change. This table +
-- core/api/src/api/handlers/approvals.rs::operation_requires_approval()
-- is that real, queryable rule.
CREATE TABLE IF NOT EXISTS approval_rules (
    rule_id        UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id      TEXT,       -- NULL = platform-wide rule
    operation_type TEXT        NOT NULL,
    -- Real condition: operation_data[field_name] `comparator` threshold.
    -- Kept to a single numeric comparison per rule (not a full
    -- expression language) - a business user composes multiple rules per
    -- operation_type rather than one rule needing boolean logic inside
    -- itself; the evaluator ORs across all active rules for the same
    -- operation_type.
    field_name     TEXT        NOT NULL DEFAULT 'amount_kes',
    comparator     TEXT        NOT NULL DEFAULT 'gt' CHECK (comparator IN ('gt', 'gte')),
    threshold      NUMERIC     NOT NULL,
    active         BOOLEAN     NOT NULL DEFAULT TRUE,
    created_at     TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    created_by     TEXT
);
CREATE INDEX idx_approval_rules_lookup ON approval_rules(operation_type, active) WHERE active = TRUE;

ALTER TABLE approval_rules ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS tenant_or_platform ON approval_rules;
CREATE POLICY tenant_or_platform ON approval_rules
    AS RESTRICTIVE FOR ALL TO app_user
    USING (tenant_id IS NULL OR tenant_id = current_tenant_id())
    WITH CHECK (tenant_id IS NULL OR tenant_id = current_tenant_id());
DROP POLICY IF EXISTS bypass_rls ON approval_rules;
CREATE POLICY bypass_rls ON approval_rules AS PERMISSIVE FOR ALL TO senti_rls_bypass USING (TRUE) WITH CHECK (TRUE);
