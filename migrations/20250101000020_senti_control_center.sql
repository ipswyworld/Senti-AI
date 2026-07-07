-- migrations/20250101000020_senti_control_center.sql

-- ═══════════════════════════════════════════════════════════════
-- CAPABILITIES REGISTRY — transaction-level abilities
-- ═══════════════════════════════════════════════════════════════

CREATE TABLE IF NOT EXISTS capabilities_registry (
    capability_key   TEXT          PRIMARY KEY,
    display_name     TEXT          NOT NULL,
    description      TEXT          NOT NULL,
    created_at       TIMESTAMPTZ   NOT NULL DEFAULT NOW()
);

-- Seed capabilities
INSERT INTO capabilities_registry (capability_key, display_name, description) VALUES
('deploy_services', 'Deploy Services', 'Deploy new microservice clusters and configure system nodes.'),
('restart_service', 'Restart Service', 'Restart system containers and microservice instances.'),
('delete_tenant', 'Delete Tenant', 'Offboard client organizations and clear resources.'),
('approve_budget', 'Approve Budget', 'Authorize internal department funds and expense claims.'),
('view_secrets', 'View Secrets', 'Expose KMS private key items and certificate details.'),
('manage_swarms', 'Manage Swarms', 'Deploy and configure resident AI swarm orchestrators.'),
('create_model', 'Create Model', 'Train and register ML models in the model catalog.'),
('run_training', 'Run Training', 'Run deep learning training jobs.'),
('approve_releases', 'Approve Releases', 'Authorize staging configurations deployment.'),
('view_financial_reports', 'View Financial Reports', 'Monitor MRR, ARR, and CAR solvency levels.')
ON CONFLICT (capability_key) DO NOTHING;

-- ═══════════════════════════════════════════════════════════════
-- WORKSPACE TEMPLATES — declarative workspace schemas with inheritance
-- ═══════════════════════════════════════════════════════════════

CREATE TABLE IF NOT EXISTS workspace_templates (
    template_id         UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    template_key        TEXT        UNIQUE NOT NULL,   -- e.g. 'engineering', 'finance', 'superadmin'
    parent_template_key TEXT,                        -- self-reference for inheritance
    department_key      TEXT,                          -- e.g. 'engineering', 'finance'
    components          TEXT[]      NOT NULL DEFAULT '{}',
    nav_sections        TEXT[]      NOT NULL DEFAULT '{}',
    capabilities        TEXT[]      NOT NULL DEFAULT '{}',
    priority            INT         NOT NULL DEFAULT 0,
    is_active           BOOLEAN     NOT NULL DEFAULT TRUE,
    created_at          TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Seed templates with inheritance overlays
INSERT INTO workspace_templates (template_key, parent_template_key, department_key, components, nav_sections, capabilities, priority) VALUES
('default', NULL, 'operations', ARRAY['my_day','tasks_widget','calendar_widget','notifications_widget'], ARRAY['operations'], ARRAY[]::TEXT[], 0),
('executive', 'default', 'executive', ARRAY['company_health','exec_ai_assistant'], ARRAY['company_memory'], ARRAY[]::TEXT[], 10),
('ceo', 'executive', 'executive', ARRAY['revenue_widget','growth_widget','customer_widget','risk_widget','strategy_tasks'], ARRAY['analytics','approvals'], ARRAY['view_financial_reports','approve_budget'], 20),
('engineering', 'default', 'engineering', ARRAY['infra_widget','roadmap_widget'], ARRAY['infrastructure'], ARRAY['view_system_health'], 10),
('infrastructure', 'engineering', 'engineering', ARRAY['deployments_widget','services_widget','incidents_widget'], ARRAY['infrastructure','security'], ARRAY['deploy_services','restart_service'], 20),
('finance', 'default', 'finance', ARRAY['revenue_widget','expenses_widget','budget_widget','cloud_cost_widget','payroll_widget','tax_widget','financial_reports_widget'], ARRAY['analytics.cost','finance','approvals'], ARRAY['view_financial_reports','approve_budget'], 20),
('security', 'default', 'security_governance', ARRAY['threats_widget','failed_logins_widget','permission_changes_widget','audit_widget','compliance_widget','risk_alerts_widget'], ARRAY['security','compliance'], ARRAY['view_secrets','delete_tenant'], 20),
('superadmin', 'infrastructure', 'security_governance', ARRAY['company_health','revenue_widget','growth_widget','customer_widget','risk_widget','strategy_tasks','exec_ai_assistant','infra_widget','deployments_widget','services_widget','security_widget','engineering_kpi_widget','incidents_widget','roadmap_widget','expenses_widget','budget_widget','cloud_cost_widget','payroll_widget','tax_widget','financial_reports_widget','threats_widget','failed_logins_widget','permission_changes_widget','audit_widget','compliance_widget','risk_alerts_widget','system_health_widget','queues_widget','backups_widget','maintenance_widget','access_requests_widget','team_widget','rbac_widget','decision_log_widget'], ARRAY['analytics','analytics.cost','finance','approvals','company_memory','infrastructure','ml','security','platform','platform.tenants','team','compliance','operations','settings'], ARRAY['deploy_services','restart_service','delete_tenant','approve_budget','view_secrets','manage_swarms','create_model','run_training','approve_releases','view_financial_reports'], 100)
ON CONFLICT (template_key) DO NOTHING;

-- ═══════════════════════════════════════════════════════════════
-- PERSONAL WORK AGENT — one per team member
-- ═══════════════════════════════════════════════════════════════

CREATE TABLE IF NOT EXISTS personal_work_agents (
    agent_instance_id UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id            UUID        NOT NULL UNIQUE REFERENCES team_members(user_id) ON DELETE CASCADE,
    role_module        TEXT        NOT NULL,     -- which role-module config to load (finance|support|legal|...)
    display_name       TEXT        NOT NULL DEFAULT 'Senti Assistant',
    writing_style       TEXT,                     -- learned preference, freeform
    preferred_report_format TEXT,
    recurring_meetings  JSONB       NOT NULL DEFAULT '[]',
    favorite_dashboards TEXT[]      NOT NULL DEFAULT '{}',
    routine_tasks       JSONB       NOT NULL DEFAULT '[]',
    last_briefing_at    TIMESTAMPTZ,
    created_at          TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at          TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS personal_agent_memory (
    memory_id       UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id         UUID        NOT NULL REFERENCES team_members(user_id) ON DELETE CASCADE,
    memory_type     TEXT        NOT NULL,   -- preference|pattern|routine|correction
    key             TEXT        NOT NULL,
    value           JSONB       NOT NULL,
    confidence      NUMERIC(5,2) NOT NULL DEFAULT 70,
    learned_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(user_id, memory_type, key)
);
CREATE INDEX idx_pam_user ON personal_agent_memory(user_id);

-- ═══════════════════════════════════════════════════════════════
-- MY DAY — the personal home surface
-- ═══════════════════════════════════════════════════════════════

CREATE TABLE IF NOT EXISTS daily_briefings (
    briefing_id     UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id         UUID        NOT NULL REFERENCES team_members(user_id),
    briefing_date   DATE        NOT NULL,
    summary_text    TEXT        NOT NULL,
    meetings_count  INT         NOT NULL DEFAULT 0,
    tasks_count     INT         NOT NULL DEFAULT 0,
    overdue_count   INT         NOT NULL DEFAULT 0,
    approvals_count INT         NOT NULL DEFAULT 0,
    unread_announcements INT    NOT NULL DEFAULT 0,
    priorities      JSONB       NOT NULL DEFAULT '[]',
    generated_at    TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(user_id, briefing_date)
);

-- ═══════════════════════════════════════════════════════════════
-- TASKS
-- ═══════════════════════════════════════════════════════════════

CREATE TABLE IF NOT EXISTS work_tasks (
    task_id         UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    assignee_id     UUID        NOT NULL REFERENCES team_members(user_id),
    created_by      UUID        REFERENCES team_members(user_id),
    title           TEXT        NOT NULL,
    description     TEXT,
    status          TEXT        NOT NULL DEFAULT 'open',  -- open|in_progress|blocked|done|cancelled
    priority        TEXT        NOT NULL DEFAULT 'medium', -- low|medium|high|urgent
    due_at          TIMESTAMPTZ,
    project_ref     TEXT,
    department      TEXT,
    source          TEXT        NOT NULL DEFAULT 'manual', -- manual|ai_suggested|automation|meeting_action_item
    completed_at    TIMESTAMPTZ,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_work_tasks_assignee ON work_tasks(assignee_id, status);
CREATE INDEX idx_work_tasks_due      ON work_tasks(due_at) WHERE status NOT IN ('done','cancelled');

-- ═══════════════════════════════════════════════════════════════
-- WORK INBOX — unified action-required feed
-- ═══════════════════════════════════════════════════════════════

CREATE TABLE IF NOT EXISTS work_inbox_items (
    item_id         UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id         UUID        NOT NULL REFERENCES team_members(user_id),
    item_type       TEXT        NOT NULL,  -- approval|task|review|mention|escalation|document|meeting|ai_suggestion
    source_ref      TEXT,                  -- id in source table (approval_requests.request_id, etc)
    title           TEXT        NOT NULL,
    summary         TEXT,
    priority        TEXT        NOT NULL DEFAULT 'medium',
    status          TEXT        NOT NULL DEFAULT 'pending', -- pending|actioned|dismissed
    action_url      TEXT,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    actioned_at     TIMESTAMPTZ
);
CREATE INDEX idx_inbox_user ON work_inbox_items(user_id, status, created_at DESC);

-- ═══════════════════════════════════════════════════════════════
-- ACTIVITY TIMELINE — universal object history
-- ═══════════════════════════════════════════════════════════════

CREATE TABLE IF NOT EXISTS activity_timeline (
    event_id        UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    object_type     TEXT        NOT NULL,  -- customer|employee|tenant|project|deployment|incident
    object_id       TEXT        NOT NULL,
    event_type      TEXT        NOT NULL,  -- created|updated|status_changed|approved|escalated|commented
    actor_id        UUID        REFERENCES team_members(user_id),
    actor_name      TEXT,
    description     TEXT        NOT NULL,
    metadata        JSONB       NOT NULL DEFAULT '{}',
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_timeline_object ON activity_timeline(object_type, object_id, created_at DESC);

-- ═══════════════════════════════════════════════════════════════
-- DECISION LOG
-- ═══════════════════════════════════════════════════════════════

CREATE TABLE IF NOT EXISTS decision_log (
    decision_id     UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    title           TEXT        NOT NULL,
    description     TEXT        NOT NULL,
    decided_by      UUID        REFERENCES team_members(user_id),
    approved_by     TEXT[]      NOT NULL DEFAULT '{}',
    category        TEXT        NOT NULL,  -- architecture|policy|hiring|product|incident_postmortem|strategic
    rationale       TEXT,
    alternatives_considered TEXT,
    related_tickets TEXT[]      NOT NULL DEFAULT '{}',
    related_deployments TEXT[]  NOT NULL DEFAULT '{}',
    tags            TEXT[]      NOT NULL DEFAULT '{}',
    decided_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    superseded_by   UUID        REFERENCES decision_log(decision_id)
);
CREATE INDEX idx_decision_category ON decision_log(category, decided_at DESC);
CREATE INDEX idx_decision_tags     ON decision_log USING gin(tags);

-- ═══════════════════════════════════════════════════════════════
-- KNOWLEDGE HUB
-- ═══════════════════════════════════════════════════════════════

CREATE TABLE IF NOT EXISTS knowledge_hub_articles (
    article_id      UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    title           TEXT        NOT NULL,
    body            TEXT        NOT NULL,
    category        TEXT        NOT NULL,  -- policy|architecture|runbook|guide|faq|onboarding
    department      TEXT,
    tags            TEXT[]      NOT NULL DEFAULT '{}',
    author_id       UUID        REFERENCES team_members(user_id),
    version         INT         NOT NULL DEFAULT 1,
    is_published    BOOLEAN     NOT NULL DEFAULT TRUE,
    view_count      INT         NOT NULL DEFAULT 0,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_kb_category ON knowledge_hub_articles(category, is_published);
CREATE INDEX idx_kb_search   ON knowledge_hub_articles USING gin(to_tsvector('english', title || ' ' || body));

-- ═══════════════════════════════════════════════════════════════
-- COMPANY MEMORY
-- ═══════════════════════════════════════════════════════════════

CREATE TABLE IF NOT EXISTS company_memory_nodes (
    node_id         UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    node_type       TEXT        NOT NULL,  -- decision|incident|policy|person|system|event
    ref_id          TEXT,                  -- links back to decision_log / incidents / etc
    title           TEXT        NOT NULL,
    summary         TEXT,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS company_memory_edges (
    edge_id         UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    from_node       UUID        NOT NULL REFERENCES company_memory_nodes(node_id) ON DELETE CASCADE,
    to_node         UUID        NOT NULL REFERENCES company_memory_nodes(node_id) ON DELETE CASCADE,
    relation        TEXT        NOT NULL,  -- caused_by|led_to|superseded|references|involves
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_cmn_type ON company_memory_nodes(node_type);
CREATE INDEX idx_cme_from ON company_memory_edges(from_node);
CREATE INDEX idx_cme_to   ON company_memory_edges(to_node);

-- ═══════════════════════════════════════════════════════════════
-- COMMAND PALETTE — registered actions
-- ═══════════════════════════════════════════════════════════════

CREATE TABLE IF NOT EXISTS command_palette_actions (
    action_id            UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    key                  TEXT        NOT NULL UNIQUE,  -- "create_project", "restart_service"
    label                TEXT        NOT NULL,
    category             TEXT        NOT NULL,          -- navigation|action|search|ai
    route                TEXT,                            -- frontend route if navigation
    api_endpoint         TEXT,                            -- backend call if action
    required_capabilities TEXT[]     NOT NULL DEFAULT '{}', -- checked against resolved capabilities
    keywords             TEXT[]      NOT NULL DEFAULT '{}',
    icon                 TEXT,
    is_active            BOOLEAN     NOT NULL DEFAULT TRUE
);

INSERT INTO command_palette_actions (key, label, category, route, keywords, icon, required_capabilities) VALUES
('goto_my_day',         'Go to My Day',              'navigation', '/', ARRAY['home','today','briefing'], '◉', ARRAY[]::TEXT[]),
('goto_tenants',        'View Tenants',               'navigation', '/platform/tenants', ARRAY['tenants','customers'], '◇', ARRAY['delete_tenant']::TEXT[]),
('goto_incidents',      'View Incidents',             'navigation', '/operations/incidents', ARRAY['incident','outage'], '⚡', ARRAY['restart_service']::TEXT[]),
('goto_swarm_control',  'Swarm Control Center',       'navigation', '/agents/control-center', ARRAY['agents','swarm'], '◈', ARRAY['manage_swarms']::TEXT[]),
('goto_cost',           'Cost Dashboard',              'navigation', '/analytics/cost', ARRAY['cost','spend','cloud'], '$', ARRAY['view_financial_reports']::TEXT[]),
('goto_revenue',        'Revenue Analytics',          'navigation', '/analytics/revenue', ARRAY['revenue','mrr','arr'], '$', ARRAY['view_financial_reports']::TEXT[]),
('goto_security_events','Security Events',            'navigation', '/security/events', ARRAY['security','threat'], '⊛', ARRAY['view_secrets']::TEXT[]),
('goto_knowledge_hub',  'Search Knowledge Hub',       'navigation', '/knowledge', ARRAY['docs','wiki','policy'], '◫', ARRAY[]::TEXT[]),
('goto_decision_log',   'Decision Log',                'navigation', '/decisions', ARRAY['decision','why'], '◈', ARRAY[]::TEXT[]),
('create_task',         'Create a Task',              'action',     NULL, ARRAY['task','todo','create'], '✓', ARRAY[]::TEXT[]),
('create_announcement', 'Create Announcement',        'action',     NULL, ARRAY['announce','broadcast'], '◈', ARRAY[]::TEXT[]),
('restart_service',     'Restart a Service',          'action',     NULL, ARRAY['restart','deploy','service'], '↻', ARRAY['restart_service']::TEXT[]),
('search_universal',    'Search Everything',          'search',     NULL, ARRAY['search','find'], '🔍', ARRAY[]::TEXT[])
ON CONFLICT (key) DO NOTHING;

-- ═══════════════════════════════════════════════════════════════
-- AGENT REGISTRY CACHE
-- ═══════════════════════════════════════════════════════════════

CREATE TABLE IF NOT EXISTS agent_registry_cache (
    key          TEXT        PRIMARY KEY,
    display_name TEXT        NOT NULL,
    created_at   TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- ═══════════════════════════════════════════════════════════════
-- PLATFORM ROLES DEFINITION & SEEDS
-- ═══════════════════════════════════════════════════════════════

CREATE TABLE IF NOT EXISTS platform_roles (
    role_id           UUID          PRIMARY KEY DEFAULT gen_random_uuid(),
    role_key          TEXT          UNIQUE NOT NULL,
    display_name      TEXT          NOT NULL,
    category          TEXT          NOT NULL,
    description       TEXT          NOT NULL,
    risk_level        TEXT          NOT NULL,
    requires_approval BOOLEAN       NOT NULL DEFAULT FALSE,
    default_template  TEXT          NOT NULL DEFAULT 'default', -- references workspace_templates.template_key
    is_active         BOOLEAN       NOT NULL DEFAULT TRUE,
    created_at        TIMESTAMPTZ   NOT NULL DEFAULT NOW()
);

INSERT INTO platform_roles (role_key, display_name, category, description, risk_level, requires_approval, default_template) VALUES
-- Executive Leadership
('superadmin', 'Super Administrator', 'leadership', 'Full global system governance, policy creation, and system break-glass control.', 'critical', TRUE, 'superadmin'),
('founder', 'Founder', 'leadership', 'Co-founder with high-level strategy, execution authority, and system override clearance.', 'critical', TRUE, 'superadmin'),
('ceo', 'Chief Executive Officer', 'leadership', 'Executive dashboard access, business metrics, and high-level approval authority.', 'critical', FALSE, 'ceo'),
('coo', 'Chief Operating Officer', 'leadership', 'Day-to-day operations dashboard, system incident review, and scheduled jobs monitoring.', 'high', TRUE, 'default'),
('cto', 'Chief Technology Officer', 'leadership', 'System health, infrastructure architecture, deployments, and model registry management.', 'critical', FALSE, 'infrastructure'),
('cio', 'Chief Information Officer', 'leadership', 'Enterprise system planning, cloud infrastructure governance, and IT lifecycle management.', 'high', FALSE, 'infrastructure'),
('cfo', 'Chief Financial Officer', 'leadership', 'Revenue tracking, cost dashboards, invoicing, and high-risk payment approval.', 'critical', FALSE, 'finance'),
('cpo', 'Chief Product Officer', 'leadership', 'Product roadmap alignment, user telemetry dashboards, and platform release approval.', 'high', FALSE, 'default'),
('cdo', 'Chief Data Officer', 'leadership', 'Data warehouse architecture, business intelligence operations, and data pipeline governance.', 'high', FALSE, 'default'),
('caio', 'Chief AI Officer', 'leadership', 'AI swarm policies, dataset evaluation governance, and model training deployment permission.', 'high', FALSE, 'default'),
('ciso', 'Chief Information Security Officer', 'leadership', 'Manages security event monitoring, user sessions, key rotation, and audit logs.', 'critical', FALSE, 'security'),
('cro', 'Chief Risk Officer', 'leadership', 'Enterprise risk tracking, compliance dashboards, and audit verification.', 'high', FALSE, 'security'),
('compliance_officer', 'Compliance Officer', 'security_governance', 'Oversees legal holds, data retention, consent logs, and regulatory export vaults.', 'medium', FALSE, 'security'),
('sre', 'Site Reliability Engineer (SRE)', 'engineering', 'Direct access to system configuration, cluster node registries, Kafka, and databases.', 'high', TRUE, 'infrastructure'),
('devops_engineer', 'DevOps Engineer', 'engineering', 'Deployment pipelines, docker builds, seccomp enforcement.', 'high', TRUE, 'infrastructure'),
('ml_engineer', 'Machine Learning Engineer', 'data_ml', 'Schedules training jobs, evaluates validation sets, and registers models.', 'medium', FALSE, 'engineering'),
('security_engineer', 'Security Engineer', 'security_governance', 'Configures vulnerability scans, enforces PKI policies.', 'high', TRUE, 'security'),
('iam_admin', 'Identity Administrator', 'security_governance', 'Manages user lifecycle and directory sync.', 'medium', FALSE, 'security'),
('auditor', 'Internal Auditor', 'security_governance', 'Performs independent checks of operational balances.', 'high', TRUE, 'security'),
('hr_manager', 'HR Manager', 'hr', 'Onboards standard users, manages the company directory, and processes standard access requests.', 'medium', TRUE, 'default')
ON CONFLICT (role_key) DO UPDATE SET
  display_name = EXCLUDED.display_name,
  category = EXCLUDED.category,
  description = EXCLUDED.description,
  risk_level = EXCLUDED.risk_level,
  requires_approval = EXCLUDED.requires_approval,
  default_template = EXCLUDED.default_template;
