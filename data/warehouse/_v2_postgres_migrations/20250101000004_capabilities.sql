-- Capability definitions (seeded at startup)
CREATE TABLE IF NOT EXISTS capabilities (
    cap_id            TEXT        PRIMARY KEY,
    name              TEXT        NOT NULL,
    version           TEXT        NOT NULL DEFAULT '1.0.0',
    capability_type   TEXT        NOT NULL,
    input_schema      JSONB       NOT NULL DEFAULT '{}',
    output_schema     JSONB       NOT NULL DEFAULT '{}',
    side_effects      TEXT        NOT NULL DEFAULT 'read_only',
    requires_approval BOOLEAN     NOT NULL DEFAULT FALSE,
    audit_level       TEXT        NOT NULL DEFAULT 'basic',
    latency_budget_ms INT         NOT NULL DEFAULT 30000,
    max_tool_calls    INT         NOT NULL DEFAULT 5,
    is_active         BOOLEAN     NOT NULL DEFAULT TRUE,
    effective_from    TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    effective_to      TIMESTAMPTZ
);

-- Per-tenant capability overrides
CREATE TABLE IF NOT EXISTS tenant_capabilities (
    tenant_id  TEXT NOT NULL REFERENCES tenants(tenant_id),
    cap_id     TEXT NOT NULL REFERENCES capabilities(cap_id),
    is_enabled BOOLEAN NOT NULL DEFAULT TRUE,
    override_requires_approval BOOLEAN,
    PRIMARY KEY (tenant_id, cap_id)
);

-- Per-tenant policy packs
CREATE TABLE IF NOT EXISTS tenant_policies (
    policy_id              UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id              TEXT        NOT NULL REFERENCES tenants(tenant_id),
    version                INT         NOT NULL DEFAULT 1,
    max_loan_amount        FLOAT8,
    allowed_memory_domains TEXT[]      NOT NULL DEFAULT '{}',
    blocked_tools          TEXT[]      NOT NULL DEFAULT '{}',
    requires_approval      TEXT[]      NOT NULL DEFAULT '{}',
    required_auth_level    TEXT        NOT NULL DEFAULT 'basic',
    step_up_threshold_kes  FLOAT8,
    memory_retention_days  INT         NOT NULL DEFAULT 365,
    audit_level            TEXT        NOT NULL DEFAULT 'basic',
    export_enabled         BOOLEAN     NOT NULL DEFAULT FALSE,
    jurisdiction           TEXT[]      NOT NULL DEFAULT '{KE}',
    regulatory_regime      TEXT[]      NOT NULL DEFAULT '{}',
    kill_switches          TEXT[]      NOT NULL DEFAULT '{}',
    is_current             BOOLEAN     NOT NULL DEFAULT TRUE,
    effective_from         TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    created_at             TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_tenant_policy_current
    ON tenant_policies(tenant_id, is_current);

-- Feature flags (per tenant)
CREATE TABLE IF NOT EXISTS feature_flags (
    tenant_id  TEXT        NOT NULL,
    flag_name  TEXT        NOT NULL,
    is_enabled BOOLEAN     NOT NULL DEFAULT TRUE,
    value_json JSONB,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (tenant_id, flag_name)
);

-- Seed default capabilities
INSERT INTO capabilities
    (cap_id, name, version, capability_type, side_effects, audit_level, latency_budget_ms)
VALUES
    ('fee:paye',          'PAYE Calculator',      '1.0.0', 'tool',     'read_only',  'basic',      100),
    ('fee:emi',           'EMI Calculator',       '1.0.0', 'tool',     'read_only',  'basic',      100),
    ('fee:tot',           'TOT Calculator',       '1.0.0', 'tool',     'read_only',  'basic',      100),
    ('fee:budget',        'Budget Builder',       '1.0.0', 'tool',     'read_only',  'basic',      100),
    ('fee:par',           'PAR Calculator',       '1.0.0', 'tool',     'read_only',  'basic',      100),
    ('fee:vat',           'VAT Calculator',       '1.0.0', 'tool',     'read_only',  'basic',      100),
    ('fee:nssf',          'NSSF Calculator',      '1.0.0', 'tool',     'read_only',  'basic',      100),
    ('fee:sha',           'SHA Calculator',       '1.0.0', 'tool',     'read_only',  'basic',      100),
    ('fee:runway',        'Cash Runway',          '1.0.0', 'tool',     'read_only',  'basic',      500),
    ('ml:narration',      'LLM Narration',        '1.0.0', 'agent',    'read_only',  'basic',    30000),
    ('ml:rlm',            'RLM Analysis',         '1.0.0', 'agent',    'read_only',  'full',     30000),
    ('ml:intent',         'Intent Classifier',    '1.0.0', 'agent',    'read_only',  'none',      8000),
    ('mem:profile',       'Profile Memory',       '1.0.0', 'tool',     'write',      'basic',      500),
    ('mem:semantic',      'Semantic Memory',      '1.0.0', 'tool',     'write',      'basic',     5000),
    ('domain:tax',        'Tax Domain',           '1.0.0', 'agent',    'read_only',  'basic',     2000),
    ('domain:credit',     'Credit Domain',        '1.0.0', 'agent',    'read_only',  'full',      2000),
    ('domain:risk',       'Risk Domain',          '1.0.0', 'agent',    'read_only',  'full',      2000),
    ('domain:law',        'Law Domain',           '1.0.0', 'agent',    'read_only',  'full',      2000),
    ('domain:markets',    'Markets Domain',       '1.0.0', 'agent',    'read_only',  'basic',     2000),
    ('domain:planning',   'Planning Domain',      '1.0.0', 'agent',    'read_only',  'basic',     2000),
    ('domain:islamic',    'Islamic Finance',      '1.0.0', 'agent',    'read_only',  'basic',     2000),
    ('swarm:advisory',    'Advisory Swarm',       '1.0.0', 'swarm',    'read_only',  'full',     60000),
    ('task:approval',     'Task Approval',        '1.0.0', 'workflow',  'write',      'compliance', 0),
    ('doc:upload',        'Document Upload',      '1.0.0', 'tool',     'write',      'basic',     5000)
ON CONFLICT (cap_id) DO NOTHING;
