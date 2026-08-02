-- migrations/20250101000104_risk_register_change_management.sql
--
-- Governance audit gap closed (task #352): the platform had real
-- maker-checker approval gates for specific high-risk actions
-- (jurisdiction rule changes, credit limits, journal reversals) but
-- nothing tracked risk as a standing, reviewable inventory, and nothing
-- recorded the "what changed, who approved it, can we roll it back"
-- history a real change-management process needs - the kind of artifact
-- an auditor or a new hire asks for and finds nothing.

-- Standing inventory of known platform risks - not a one-time document,
-- a living table so risk_score/status/owner reflect current reality and
-- can be queried (e.g. "show me every open risk above score 15").
CREATE TABLE IF NOT EXISTS risk_register (
    risk_id       UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    title         TEXT        NOT NULL,
    description   TEXT        NOT NULL,
    category      TEXT        NOT NULL, -- security|compliance|operational|financial|reputational|technical
    likelihood    INT         NOT NULL CHECK (likelihood BETWEEN 1 AND 5),
    impact        INT         NOT NULL CHECK (impact BETWEEN 1 AND 5),
    risk_score    INT         GENERATED ALWAYS AS (likelihood * impact) STORED,
    owner         TEXT        NOT NULL, -- staff email/handle accountable for mitigation
    status        TEXT        NOT NULL DEFAULT 'open', -- open|mitigating|accepted|closed
    mitigation    TEXT,
    linked_finding TEXT, -- free-text pointer back to the audit/incident that surfaced this, if any
    review_due_at TIMESTAMPTZ,
    created_by    TEXT        NOT NULL,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at    TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_risk_register_status ON risk_register(status, risk_score DESC);

-- Real change-management record. Deliberately references approval_requests
-- (approvals.rs, already real maker-checker) rather than reinventing a
-- second approval mechanism - a change_request IS an approval_request
-- with operation_type 'change_request', plus the change-specific fields
-- (rollback plan, execution window) that a generic approval row doesn't
-- carry. This is what closes the "no rollback plan / no change record"
-- gap without duplicating approvals.rs's real decision workflow.
CREATE TABLE IF NOT EXISTS change_requests (
    change_id       UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    title           TEXT        NOT NULL,
    description     TEXT        NOT NULL,
    category        TEXT        NOT NULL, -- infra|config|schema|deployment|policy|security
    risk_level      TEXT        NOT NULL DEFAULT 'medium', -- low|medium|high|critical
    rollback_plan   TEXT        NOT NULL,
    approval_request_id UUID    REFERENCES approval_requests(request_id),
    requested_by    TEXT        NOT NULL,
    status          TEXT        NOT NULL DEFAULT 'pending', -- pending|approved|rejected|executed|rolled_back
    planned_at      TIMESTAMPTZ,
    executed_at     TIMESTAMPTZ,
    executed_by     TEXT,
    rolled_back_at  TIMESTAMPTZ,
    linked_risk_id  UUID        REFERENCES risk_register(risk_id),
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_change_requests_status ON change_requests(status, planned_at);
