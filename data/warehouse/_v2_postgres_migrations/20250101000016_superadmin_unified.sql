-- migrations/20250101000016_superadmin_unified.sql

-- ═══════════════════════════════════════════════════════════════
-- TEAM MEMBERS — work email + immutable employee ID
-- ═══════════════════════════════════════════════════════════════

CREATE TABLE IF NOT EXISTS team_members (
    user_id         UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    employee_id     TEXT        NOT NULL UNIQUE,  -- SENTI-00001, never changes
    work_email      TEXT        NOT NULL UNIQUE,  -- login identity, can change
    first_name      TEXT        NOT NULL,
    last_name       TEXT        NOT NULL,
    display_name    TEXT        GENERATED ALWAYS AS (first_name || ' ' || last_name) STORED,
    department      TEXT,
    team            TEXT,
    job_title       TEXT,
    staff_code      TEXT,                         -- optional org-specific code
    phone           TEXT,
    avatar_url      TEXT,
    status          TEXT        NOT NULL DEFAULT 'active', -- active|suspended|offboarded
    mfa_enabled     BOOLEAN     NOT NULL DEFAULT FALSE,
    sso_provider    TEXT,                         -- google|microsoft|okta|none
    sso_subject     TEXT,                         -- SSO subject claim
    last_login_at   TIMESTAMPTZ,
    last_login_ip   TEXT,
    invited_by      UUID        REFERENCES team_members(user_id),
    invited_at      TIMESTAMPTZ,
    onboarded_at    TIMESTAMPTZ,
    offboarded_at   TIMESTAMPTZ,
    offboarded_by   UUID        REFERENCES team_members(user_id),
    notes           TEXT,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_team_email    ON team_members(work_email);
CREATE INDEX idx_team_status   ON team_members(status);
CREATE INDEX idx_team_dept     ON team_members(department, team);

-- Auto-generate employee_id sequence
CREATE SEQUENCE IF NOT EXISTS employee_id_seq START 1;
CREATE OR REPLACE FUNCTION generate_employee_id()
RETURNS TRIGGER LANGUAGE plpgsql AS $$
BEGIN
    IF NEW.employee_id IS NULL OR NEW.employee_id = '' THEN
        NEW.employee_id := 'SENTI-' || LPAD(nextval('employee_id_seq')::TEXT, 5, '0');
    END IF;
    RETURN NEW;
END;
$$;
CREATE OR REPLACE TRIGGER before_insert_team_member
    BEFORE INSERT ON team_members
    FOR EACH ROW EXECUTE FUNCTION generate_employee_id();

-- ═══════════════════════════════════════════════════════════════
-- ROLE CATALOG — all roles from the specification
-- ═══════════════════════════════════════════════════════════════

CREATE TABLE IF NOT EXISTS platform_roles (
    role_id         UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    role_key        TEXT        NOT NULL UNIQUE,   -- e.g. 'ml_engineer'
    display_name    TEXT        NOT NULL,
    description     TEXT,
    category        TEXT        NOT NULL,           -- leadership|engineering|ml|security|support|finance|ops|system
    risk_level      TEXT        NOT NULL DEFAULT 'low', -- low|medium|high|critical
    requires_mfa    BOOLEAN     NOT NULL DEFAULT FALSE,
    requires_approval BOOLEAN   NOT NULL DEFAULT FALSE,
    is_system_role  BOOLEAN     NOT NULL DEFAULT FALSE, -- service accounts
    max_session_hrs INT         NOT NULL DEFAULT 24,
    -- Navigation visibility (which sidebar sections this role can see)
    nav_sections    TEXT[]      NOT NULL DEFAULT '{}',
    -- Allowed actions (coarse-grained)
    allowed_actions TEXT[]      NOT NULL DEFAULT '{}',
    is_active       BOOLEAN     NOT NULL DEFAULT TRUE,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Seed all roles from spec
INSERT INTO platform_roles
    (role_key, display_name, description, category, risk_level, requires_mfa, requires_approval, nav_sections, allowed_actions)
VALUES
-- ── LEADERSHIP ────────────────────────────────────────────────
('superadmin',        'Superadmin',               'Highest-level system governance. All access. Break-glass.',                               'leadership',    'critical', TRUE,  TRUE,  ARRAY['*'], ARRAY['*']),
('org_admin',         'Organization Admin',        'Day-to-day top-level operator. Users, teams, roles, global config.',                     'leadership',    'high',     TRUE,  TRUE,  ARRAY['platform','team','analytics'], ARRAY['read:*','write:platform','write:team']),
('ceo',               'CEO',                       'Strategic visibility, executive dashboards, high-level approvals.',                      'leadership',    'high',     TRUE,  FALSE, ARRAY['analytics','platform.approvals'], ARRAY['read:analytics','approve:financial','read:platform']),
('cto',               'CTO',                       'Technical strategy, architecture oversight, technical approvals.',                       'leadership',    'high',     TRUE,  FALSE, ARRAY['infrastructure','ml','security','analytics'], ARRAY['read:*','approve:deploy','write:infrastructure']),
('cfo',               'CFO',                       'Finance visibility, billing governance, revenue reporting.',                             'leadership',    'high',     TRUE,  FALSE, ARRAY['analytics.cost','platform.approvals'], ARRAY['read:analytics','approve:financial','read:billing']),
('coo',               'COO',                       'Cross-functional operational performance and service delivery.',                         'leadership',    'medium',   TRUE,  FALSE, ARRAY['analytics','team','platform'], ARRAY['read:*','write:team']),
('security_director', 'Security Director / CISO',  'Security policy, access governance, incident oversight.',                               'leadership',    'critical', TRUE,  TRUE,  ARRAY['security','team','analytics'], ARRAY['read:*','write:security','approve:access']),
('compliance_officer','Compliance Officer',         'Regulatory controls, policy mapping, evidence collection.',                            'leadership',    'high',     TRUE,  FALSE, ARRAY['security','analytics'], ARRAY['read:*','write:compliance']),
('legal_dpo',         'Legal / DPO',               'Privacy policy, retention rules, consent, disclosure handling.',                        'leadership',    'high',     TRUE,  FALSE, ARRAY['security','analytics'], ARRAY['read:*','write:compliance','write:legal_hold']),
-- ── PRODUCT & BUSINESS ────────────────────────────────────────
('product_manager',   'Product Manager',           'Feature flags, product analytics, roadmap inputs.',                                    'product',       'medium',   FALSE, FALSE, ARRAY['platform','analytics'], ARRAY['read:analytics','write:feature_flags','read:platform']),
('business_analyst',  'Business Analyst',          'Business metrics, conversion flows, approved reports.',                               'product',       'low',      FALSE, FALSE, ARRAY['analytics'], ARRAY['read:analytics']),
('sales_rep',         'Sales Representative',      'Lead and account information, pipeline records.',                                      'business',      'low',      FALSE, FALSE, ARRAY['analytics.tenant'], ARRAY['read:tenants','write:crm']),
('account_exec',      'Account Executive',         'Customer opportunities, contracts, commercial follow-up.',                             'business',      'low',      FALSE, FALSE, ARRAY['analytics.tenant'], ARRAY['read:tenants','write:crm']),
('csm',               'Customer Success Manager',  'Customer onboarding, health monitoring, support escalations.',                         'business',      'low',      FALSE, FALSE, ARRAY['platform.tenants','analytics.tenant'], ARRAY['read:tenants','write:support']),
('marketing_manager', 'Marketing Manager',         'Campaigns, content, product messaging, aggregated analytics.',                         'business',      'low',      FALSE, FALSE, ARRAY['analytics'], ARRAY['read:analytics']),
-- ── ENGINEERING ───────────────────────────────────────────────
('engineer_fe',       'Frontend Engineer',         'UI code, design system, client-side flows.',                                          'engineering',   'low',      FALSE, FALSE, ARRAY['infrastructure.deployments'], ARRAY['read:infrastructure','deploy:staging']),
('engineer_be',       'Backend Engineer',          'APIs, business logic, service code.',                                                 'engineering',   'medium',   FALSE, FALSE, ARRAY['infrastructure','analytics.usage'], ARRAY['read:infrastructure','read:analytics','deploy:staging']),
('engineer_fs',       'Full-Stack Engineer',       'Frontend and backend for owned modules.',                                             'engineering',   'medium',   FALSE, FALSE, ARRAY['infrastructure','analytics.usage'], ARRAY['read:infrastructure','read:analytics','deploy:staging']),
('engineer_mobile',   'Mobile Engineer',           'iOS/Android codebases, app release pipelines.',                                       'engineering',   'low',      FALSE, FALSE, ARRAY['infrastructure.deployments'], ARRAY['read:infrastructure','deploy:staging']),
('engineer_platform', 'Platform Engineer',         'Internal developer platform, service templates, deployment standards.',               'engineering',   'high',     TRUE,  FALSE, ARRAY['infrastructure','analytics.usage'], ARRAY['read:*','write:infrastructure','deploy:staging']),
('devops_engineer',   'DevOps Engineer',           'CI/CD, deployment automation, environment config.',                                   'engineering',   'high',     TRUE,  FALSE, ARRAY['infrastructure','analytics'], ARRAY['read:infrastructure','write:deployments','deploy:*']),
('sre',               'Site Reliability Engineer', 'Uptime, reliability, incident response, observability.',                             'engineering',   'high',     TRUE,  FALSE, ARRAY['infrastructure','analytics'], ARRAY['read:*','write:alerts','restart:services']),
('infra_engineer',    'Infrastructure Engineer',   'Compute, networking, storage, cluster management.',                                   'engineering',   'high',     TRUE,  FALSE, ARRAY['infrastructure'], ARRAY['read:infrastructure','write:infrastructure']),
('release_manager',   'Release Manager',           'Production releases, rollout timing, approvals.',                                    'engineering',   'high',     TRUE,  TRUE,  ARRAY['infrastructure.deployments'], ARRAY['read:*','deploy:production','approve:deploy']),
('qa_engineer',       'QA Engineer',               'Test plans, test automation, staging validation.',                                   'engineering',   'low',      FALSE, FALSE, ARRAY['infrastructure.deployments'], ARRAY['read:infrastructure','deploy:staging']),
('tech_support_eng',  'Technical Support Engineer','Logs, issue reproduction, tenant diagnostics.',                                       'engineering',   'medium',   FALSE, FALSE, ARRAY['infrastructure','platform.tenants'], ARRAY['read:infrastructure','read:tenants']),
('solutions_arch',    'Solutions Architect',       'Enterprise integrations, deployment patterns.',                                       'engineering',   'medium',   FALSE, FALSE, ARRAY['infrastructure','platform'], ARRAY['read:*']),
-- ── DATA & ML ─────────────────────────────────────────────────
('data_engineer',     'Data Engineer',             'Ingestion, ETL/ELT, pipelines, warehouse models.',                                   'ml_data',       'medium',   FALSE, FALSE, ARRAY['ml','analytics'], ARRAY['read:analytics','write:pipelines']),
('analytics_engineer','Analytics Engineer',        'Semantic layers, curated marts, metric definitions.',                                 'ml_data',       'low',      FALSE, FALSE, ARRAY['analytics'], ARRAY['read:analytics','write:reports']),
('data_scientist',    'Data Scientist',            'Experiments, modeling, forecasting, segmentation.',                                  'ml_data',       'medium',   FALSE, FALSE, ARRAY['ml','analytics'], ARRAY['read:analytics','read:ml','write:ml.experiments']),
('ml_engineer',       'ML Engineer',               'Model training, serving, feature pipelines, performance.',                           'ml_data',       'high',     TRUE,  FALSE, ARRAY['ml'], ARRAY['read:ml','write:ml','deploy:ml.staging']),
('mlops_engineer',    'MLOps Engineer',            'Model deployment, monitoring, drift, rollback.',                                     'ml_data',       'high',     TRUE,  FALSE, ARRAY['ml','infrastructure'], ARRAY['read:*','write:ml','deploy:ml']),
('research_scientist','Research Scientist',        'Experiments, algorithms, prompt systems, evaluation.',                               'ml_data',       'high',     TRUE,  FALSE, ARRAY['ml'], ARRAY['read:ml','write:ml.experiments']),
('data_analyst',      'Data Analyst',              'Approved dashboards, curated datasets, aggregated metrics.',                          'ml_data',       'low',      FALSE, FALSE, ARRAY['analytics'], ARRAY['read:analytics']),
('bi_analyst',        'BI Analyst',                'Reporting, dashboards, metrics consistency.',                                         'ml_data',       'low',      FALSE, FALSE, ARRAY['analytics'], ARRAY['read:analytics','write:reports']),
-- ── SECURITY & GOVERNANCE ─────────────────────────────────────
('security_engineer', 'Security Engineer',         'Security tooling, threat detection, hardening.',                                     'security',      'high',     TRUE,  FALSE, ARRAY['security','analytics'], ARRAY['read:security','write:security']),
('iam_admin',         'IAM Administrator',         'User provisioning, role templates, access lifecycle.',                               'security',      'critical', TRUE,  TRUE,  ARRAY['security','team'], ARRAY['read:*','write:team','write:roles','write:access']),
('privileged_access', 'Privileged Access Manager', 'Elevated access, JIT elevation, break-glass workflows.',                             'security',      'critical', TRUE,  TRUE,  ARRAY['security'], ARRAY['read:*','approve:access','grant:jit']),
('auditor',           'Auditor',                   'Read-only access to logs, approvals, evidence. Cannot modify anything.',             'security',      'medium',   TRUE,  FALSE, ARRAY['security','analytics'], ARRAY['read:audit','read:analytics']),
('risk_manager',      'Risk Manager',              'Operational, financial, compliance risk review.',                                    'security',      'medium',   FALSE, FALSE, ARRAY['security','analytics'], ARRAY['read:*']),
('incident_commander','Incident Commander',        'Temporary role during incidents. Coordinate response.',                              'security',      'critical', TRUE,  TRUE,  ARRAY['*'], ARRAY['read:*','write:alerts','restart:services','approve:emergency']),
('break_glass',       'Break-Glass Operator',      'Emergency-only recovery. Every action logged and justified.',                        'security',      'critical', TRUE,  TRUE,  ARRAY['*'], ARRAY['*']),
-- ── SUPPORT ───────────────────────────────────────────────────
('support_l1',        'Support Agent L1',          'Basic tickets, account lookup, password resets, onboarding.',                        'support',       'low',      FALSE, FALSE, ARRAY['platform.tenants'], ARRAY['read:tenants.scoped','write:support']),
('support_l2',        'Support Agent L2',          'Complex cases, limited diagnostics, controlled account actions.',                    'support',       'medium',   FALSE, FALSE, ARRAY['platform.tenants','infrastructure.service_health'], ARRAY['read:tenants','read:infrastructure.logs']),
('support_lead',      'Support Lead',              'Queue routing, escalation handling, agent oversight.',                               'support',       'medium',   FALSE, FALSE, ARRAY['platform.tenants','team'], ARRAY['read:*','write:support','approve:support']),
('tenant_admin',      'Tenant Admin',              'Customer-side admin. Manages users inside their own tenant.',                        'tenant',        'medium',   FALSE, FALSE, ARRAY['platform.tenants.own'], ARRAY['read:own_tenant','write:own_tenant']),
('tenant_viewer',     'Read-Only Tenant Viewer',   'External auditors. Visibility without edit rights.',                                 'tenant',        'low',      FALSE, FALSE, ARRAY['analytics.tenant.own'], ARRAY['read:own_tenant']),
-- ── FINANCE ───────────────────────────────────────────────────
('billing_specialist','Billing Specialist',        'Invoices, payment status, billing corrections.',                                     'finance',       'medium',   FALSE, FALSE, ARRAY['analytics.cost','platform.tenants'], ARRAY['read:billing','write:billing']),
('rev_ops',           'Revenue Operations',        'Subscription state, pricing, commercial reporting.',                                 'finance',       'medium',   FALSE, FALSE, ARRAY['analytics'], ARRAY['read:analytics','write:billing']),
('treasury_operator', 'Treasury / Payments Operator','Payouts, settlements, refunds, reconciliation.',                                  'finance',       'high',     TRUE,  TRUE,  ARRAY['analytics.cost'], ARRAY['read:financial','approve:payments']),
('fraud_analyst',     'Fraud / Chargeback Analyst','Disputed payments, fraud patterns, risk flags.',                                     'finance',       'medium',   TRUE,  FALSE, ARRAY['security','analytics'], ARRAY['read:transactions','read:security']),
-- ── SYSTEM / SERVICE ACCOUNTS ─────────────────────────────────
('service_account',   'Service Account',           'Machine identity for services and jobs.',                                           'system',        'high',     FALSE, FALSE, ARRAY[]::TEXT[], ARRAY['service:*']),
('worker_role',       'Worker Service Role',       'Background workers, queues, schedulers.',                                            'system',        'medium',   FALSE, FALSE, ARRAY[]::TEXT[], ARRAY['service:worker']),
('api_gateway_role',  'API Gateway Role',          'Gateway that authenticates, routes, enforces policy.',                              'system',        'high',     FALSE, FALSE, ARRAY[]::TEXT[], ARRAY['service:gateway']),
('inference_role',    'Model Inference Role',      'Model-serving nodes.',                                                               'system',        'high',     FALSE, FALSE, ARRAY[]::TEXT[], ARRAY['service:inference']),
('etl_role',          'ETL Pipeline Role',         'Ingestion and transformation jobs.',                                                 'system',        'medium',   FALSE, FALSE, ARRAY[]::TEXT[], ARRAY['service:etl']),
('audit_sink_role',   'Audit Sink Role',           'Write-only access to immutable audit storage.',                                     'system',        'medium',   FALSE, FALSE, ARRAY[]::TEXT[], ARRAY['service:audit'])
ON CONFLICT (role_key) DO NOTHING;

-- ── ROLE ASSIGNMENTS ──────────────────────────────────────────
CREATE TABLE IF NOT EXISTS team_role_assignments (
    assignment_id   UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id         UUID        NOT NULL REFERENCES team_members(user_id) ON DELETE CASCADE,
    role_id         UUID        NOT NULL REFERENCES platform_roles(role_id),
    -- Scope constraints
    tenant_scope    TEXT,       -- NULL = all tenants, else specific tenant_id
    env_scope       TEXT,       -- NULL = all, else 'staging'|'production'|'dev'
    resource_scope  TEXT,       -- e.g. 'services/fee-engine'
    -- Lifecycle
    granted_by      UUID        REFERENCES team_members(user_id),
    granted_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    expires_at      TIMESTAMPTZ,
    is_jit          BOOLEAN     NOT NULL DEFAULT FALSE,  -- just-in-time elevated access
    jit_reason      TEXT,
    revoked_by      UUID        REFERENCES team_members(user_id),
    revoked_at      TIMESTAMPTZ,
    is_active       BOOLEAN     NOT NULL DEFAULT TRUE,
    UNIQUE(user_id, role_id, tenant_scope, env_scope)
);
CREATE INDEX idx_role_assign_user ON team_role_assignments(user_id, is_active);
CREATE INDEX idx_role_assign_role ON team_role_assignments(role_id);
CREATE INDEX idx_role_assign_jit  ON team_role_assignments(is_jit, expires_at) WHERE is_jit = TRUE;

-- ── JIT ACCESS REQUESTS ────────────────────────────────────────
CREATE TABLE IF NOT EXISTS jit_access_requests (
    jit_id          UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    requester_id    UUID        NOT NULL REFERENCES team_members(user_id),
    role_id         UUID        NOT NULL REFERENCES platform_roles(role_id),
    tenant_scope    TEXT,
    env_scope       TEXT,
    reason          TEXT        NOT NULL,
    duration_hrs    INT         NOT NULL DEFAULT 4,
    status          TEXT        NOT NULL DEFAULT 'pending', -- pending|approved|denied|expired|revoked
    approved_by     UUID        REFERENCES team_members(user_id),
    approved_at     TIMESTAMPTZ,
    denied_by       UUID        REFERENCES team_members(user_id),
    denied_at       TIMESTAMPTZ,
    deny_reason     TEXT,
    assignment_id   UUID        REFERENCES team_role_assignments(assignment_id),
    expires_at      TIMESTAMPTZ,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_jit_requester ON jit_access_requests(requester_id, status);
CREATE INDEX idx_jit_pending   ON jit_access_requests(status, created_at) WHERE status = 'pending';

-- ── PROVIDER REGISTRY ──────────────────────────────────────────
CREATE TABLE IF NOT EXISTS cloud_providers (
    provider_id     UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    name            TEXT        NOT NULL,             -- AWS Production
    provider_type   TEXT        NOT NULL,             -- aws|gcp|azure|oracle|digitalocean|hetzner|hf_spaces|on_prem
    region          TEXT,
    account_id      TEXT,                             -- AWS account ID, GCP project ID, etc.
    status          TEXT        NOT NULL DEFAULT 'active',
    node_count      INT         NOT NULL DEFAULT 0,
    cost_today_usd  NUMERIC(12,2),
    cost_mtd_usd    NUMERIC(12,2),
    credentials_ref TEXT,                             -- Secrets Manager key path
    config          JSONB       NOT NULL DEFAULT '{}',
    last_synced_at  TIMESTAMPTZ,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

INSERT INTO cloud_providers (name, provider_type, region, status) VALUES
    ('On-Premises Primary', 'on_prem',   'Nairobi, KE',   'active'),
    ('HuggingFace Spaces',  'hf_spaces', 'Global',        'active'),
    ('AWS East Africa',     'aws',       'af-south-1',    'pending'),
    ('Oracle Cloud KE',     'oracle',    'me-jeddah-1',   'pending'),
    ('GCP Africa',          'gcp',       'africa-south1', 'pending')
ON CONFLICT DO NOTHING;

-- ── FEATURE FLAGS ──────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS global_feature_flags (
    flag_id         UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    key             TEXT        NOT NULL UNIQUE,
    name            TEXT        NOT NULL,
    description     TEXT,
    enabled_global  BOOLEAN     NOT NULL DEFAULT FALSE,
    rollout_percent INT         NOT NULL DEFAULT 0,   -- 0-100
    tenant_overrides JSONB      NOT NULL DEFAULT '{}', -- {tenant_id: true|false}
    tier_overrides  JSONB       NOT NULL DEFAULT '{}', -- {personal: false, business: true}
    created_by      UUID        REFERENCES team_members(user_id),
    updated_by      UUID        REFERENCES team_members(user_id),
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- ── CHANGELOG ─────────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS platform_changelog (
    change_id       UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    version         TEXT        NOT NULL,
    title           TEXT        NOT NULL,
    description     TEXT,
    change_type     TEXT        NOT NULL DEFAULT 'feature', -- feature|fix|security|breaking|deprecation
    affected_areas  TEXT[]      NOT NULL DEFAULT '{}',
    deployed_by     UUID        REFERENCES team_members(user_id),
    deployed_at     TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- ── ANNOUNCEMENTS ─────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS announcements (
    announcement_id UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT,       -- NULL = all tenants
    title           TEXT        NOT NULL,
    body            TEXT        NOT NULL,
    type            TEXT        NOT NULL DEFAULT 'info', -- info|warning|critical|maintenance
    target_roles    TEXT[]      NOT NULL DEFAULT '{}',   -- empty = all users
    show_from       TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    show_until      TIMESTAMPTZ,
    created_by      UUID        REFERENCES team_members(user_id),
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_announce_tenant ON announcements(tenant_id, show_from, show_until);
