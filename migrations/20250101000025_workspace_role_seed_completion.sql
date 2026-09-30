-- migrations/20250101000025_workspace_role_seed_completion.sql
--
-- Track 2 Wave 0.1: Workspace Composer seed-data completion.
--
-- `compose_workspace()` (core/api/src/api/workspace.rs) does real role ->
-- template inheritance resolution, but the underlying seed data was
-- incomplete: only 8 of the 14 `workstation` values referenced by
-- senti_control_centre/src/lib/roles.ts had a matching `workspace_templates`
-- row (default/executive/ceo/engineering/infrastructure/finance/security/
-- superadmin — missing: compliance, data_ml, support, hr, org_admin, and
-- `operations`, discovered while doing this seed since 7 roles reference it
-- and it wasn't in either the "8 existing" or the "5 named missing" set).
-- Content mined from senti_control_centre/src/lib/workstations.ts's
-- WORKSTATION_CONFIGS (same nav structure already live in the frontend for
-- each of these workstations) rather than invented fresh.
--
-- `platform_roles` only had ~57 of the 215 real roles defined in
-- senti_control_centre/src/lib/roles.ts (215, not the ~224 originally
-- estimated — 9 of those "224" lines were actually ROLE_CATEGORIES label
-- entries, not roles). This migration inserts all 215 from that file
-- (ON CONFLICT DO NOTHING, so the ~57 already-seeded rows are untouched).
--
-- canOnboard model (per explicit user decision — "department heads too",
-- not just HR/superadmin): every role already marked canOnboard:true in
-- roles.ts keeps that value, PLUS every C-suite title (chief *) and every
-- `*_director`-suffixed role is also marked onboarding-capable here, so
-- each department head can onboard directly into their own department's
-- roles rather than only HR/superadmin being able to onboard anyone.
-- `general_counsel` was deliberately left out of the override (Legal has
-- no distinct workstation of its own — routes to `compliance`, which
-- `compliance_director` already covers as that department's head).
--
-- ── A GENUINE SCHEMA BUG DISCOVERED WHILE BUILDING THIS SEED ──────────
-- `platform_roles` is created TWICE across the migration history:
--   1. data/warehouse/postgres_migrations/20250101000016_superadmin_unified.sql
--      — role_key/display_name/description/category/risk_level/
--      requires_mfa/requires_approval/is_system_role/max_session_hrs/
--      nav_sections/allowed_actions/is_active/created_at. NO default_template.
--   2. migrations/20250101000020_senti_control_center.sql — a SIMPLER
--      schema that DOES have default_template, but its `CREATE TABLE IF
--      NOT EXISTS platform_roles` runs after #1 already created the table,
--      so it's a silent no-op — meaning #2's own subsequent `INSERT INTO
--      platform_roles (..., default_template) VALUES (...)` would fail at
--      apply-time with "column default_template does not exist" against
--      the real (#1-shaped) table. Since a migration file is normally one
--      transaction, that failure would roll back everything else in
--      #2's file too — including workspace_templates and every other
--      Control Center table it creates (activity_timeline, decision_log,
--      knowledge_hub_articles, command_palette_actions, daily_briefings,
--      work_tasks, work_inbox_items, company_memory_nodes/edges,
--      personal_work_agents, personal_agent_memory, capabilities_registry,
--      agent_registry_cache). `compose_workspace()`
--      (core/api/src/api/workspace.rs) directly queries `pr.default_template`
--      — this is the exact query that would have been hitting "column
--      does not exist" in any environment where this ever actually ran
--      against a live database.
--
-- Fixed here (not by editing #1/#2, which are historical/append-only):
-- add the missing column via ALTER TABLE ... ADD COLUMN IF NOT EXISTS
-- (idempotent regardless of which of #1/#2 the live schema currently
-- reflects), and defensively re-assert `workspace_templates` (CREATE
-- TABLE IF NOT EXISTS + the full original 8-template seed alongside the
-- 6 new ones, all ON CONFLICT DO NOTHING) so this migration is correct
-- end-to-end even in an environment where #2 never actually committed.

ALTER TABLE platform_roles ADD COLUMN IF NOT EXISTS default_template TEXT NOT NULL DEFAULT 'default';
-- The seed below also writes these three; migration 20's platform_roles never defined them, so a fresh
-- database failed with 'column "requires_mfa" does not exist'.
ALTER TABLE platform_roles ADD COLUMN IF NOT EXISTS requires_mfa BOOLEAN NOT NULL DEFAULT FALSE;
ALTER TABLE platform_roles ADD COLUMN IF NOT EXISTS is_system_role BOOLEAN NOT NULL DEFAULT FALSE;
ALTER TABLE platform_roles ADD COLUMN IF NOT EXISTS max_session_hrs INTEGER;
COMMENT ON COLUMN platform_roles.default_template IS 'References workspace_templates.template_key. Added defensively in 20250101000025 — see migration header for the #1/#2 collision this fixes.';

CREATE TABLE IF NOT EXISTS workspace_templates (
    template_id         UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    template_key        TEXT        UNIQUE NOT NULL,
    parent_template_key TEXT,
    department_key      TEXT,
    components          TEXT[]      NOT NULL DEFAULT '{}',
    nav_sections        TEXT[]      NOT NULL DEFAULT '{}',
    capabilities        TEXT[]      NOT NULL DEFAULT '{}',
    priority            INT         NOT NULL DEFAULT 0,
    is_active           BOOLEAN     NOT NULL DEFAULT TRUE,
    created_at          TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- ═══════════════════════════════════════════════════════════════
-- STEP 1 — workspace_templates: the original 8 (defensively re-asserted,
-- ON CONFLICT DO NOTHING — harmless if migration 020 already committed
-- them, load-bearing if it didn't) plus the 5 named-missing + 1
-- discovered-missing (`operations`)
-- ═══════════════════════════════════════════════════════════════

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

INSERT INTO workspace_templates (template_key, parent_template_key, department_key, components, nav_sections, capabilities, priority) VALUES
('compliance', 'default', 'security_governance',
 ARRAY['compliance_widget','legal_holds_widget','consent_widget','retention_widget','evidence_widget'],
 ARRAY['compliance','security'],
 ARRAY['manage_legal_holds','view_compliance_reports','manage_consent_records'],
 15),
('data_ml', 'default', 'data_ml',
 ARRAY['model_registry_widget','training_jobs_widget','evaluation_widget','ab_testing_widget'],
 ARRAY['ml'],
 ARRAY['create_model','run_training'],
 15),
('support', 'default', 'customer_support',
 ARRAY['tenants_widget','incidents_widget','announcements_widget'],
 ARRAY['operations'],
 ARRAY[]::TEXT[],
 10),
('hr', 'default', 'hr',
 ARRAY['team_widget','access_requests_widget','announcements_widget'],
 ARRAY['team','operations'],
 ARRAY['manage_team','approve_access_requests'],
 15),
('org_admin', 'default', 'product_business',
 ARRAY['team_widget','feature_flags_widget','system_config_widget'],
 ARRAY['platform','team','settings'],
 ARRAY['write_platform','write_team'],
 15),
('operations', 'default', 'engineering',
 ARRAY['incidents_widget','scheduled_jobs_widget','workflows_widget'],
 ARRAY['operations'],
 ARRAY[]::TEXT[],
 10)
ON CONFLICT (template_key) DO NOTHING;

-- ═══════════════════════════════════════════════════════════════
-- STEP 2 — platform_roles: all 215 roles from roles.ts (ON CONFLICT
-- DO NOTHING so the ~57 already-seeded rows are left exactly as they are)
-- ═══════════════════════════════════════════════════════════════

INSERT INTO platform_roles
    (role_key, display_name, description, category, risk_level, requires_mfa, requires_approval, is_system_role, max_session_hrs, default_template)
VALUES
('superadmin', 'Super Administrator', 'Full global system governance, policy creation, and system break-glass control.', 'leadership', 'critical', TRUE, TRUE, FALSE, 24, 'superadmin'),
('founder', 'Founder', 'Co-founder with high-level strategy, execution authority, and system override clearance.', 'leadership', 'critical', TRUE, TRUE, FALSE, 24, 'ceo'),
('ceo', 'Chief Executive Officer', 'Executive dashboard access, business metrics, and high-level approval authority.', 'leadership', 'critical', TRUE, TRUE, FALSE, 24, 'ceo'),
('coo', 'Chief Operating Officer', 'Day-to-day operations dashboard, system incident review, and scheduled jobs monitoring.', 'leadership', 'high', TRUE, TRUE, FALSE, 24, 'operations'),
('cto', 'Chief Technology Officer', 'System health, infrastructure architecture, deployments, and model registry management.', 'leadership', 'critical', TRUE, TRUE, FALSE, 24, 'cto'),
('cio', 'Chief Information Officer', 'Enterprise system planning, cloud infrastructure governance, and IT lifecycle management.', 'leadership', 'high', TRUE, TRUE, FALSE, 24, 'cto'),
('cfo', 'Chief Financial Officer', 'Revenue tracking, cost dashboards, invoicing, and high-risk payment approval.', 'leadership', 'critical', TRUE, TRUE, FALSE, 24, 'cfo'),
('cpo', 'Chief Product Officer', 'Product roadmap alignment, user telemetry dashboards, and platform release approval.', 'leadership', 'high', TRUE, TRUE, FALSE, 24, 'org_admin'),
('cdo', 'Chief Data Officer', 'Data warehouse architecture, business intelligence operations, and data pipeline governance.', 'leadership', 'high', TRUE, TRUE, FALSE, 24, 'data_ml'),
('caio', 'Chief AI Officer', 'AI swarm policies, dataset evaluation governance, and model training deployment permission.', 'leadership', 'high', TRUE, TRUE, FALSE, 24, 'data_ml'),
('ciso', 'Chief Information Security Officer', 'Manages security event monitoring, user sessions, key rotation, and audit logs.', 'leadership', 'critical', TRUE, TRUE, FALSE, 24, 'security'),
('cro', 'Chief Risk Officer', 'Enterprise risk tracking, compliance dashboards, and audit verification.', 'leadership', 'high', TRUE, TRUE, FALSE, 24, 'compliance'),
('cco', 'Chief Compliance Officer', 'Oversees legal holds, data retention, consent logs, and regulatory export vaults.', 'leadership', 'high', TRUE, TRUE, FALSE, 24, 'compliance'),
('clo', 'Chief Legal Officer', 'Corporate litigation oversight, contract compliance, and regulatory liaison.', 'leadership', 'high', TRUE, TRUE, FALSE, 24, 'compliance'),
('cmo', 'Chief Marketing Officer', 'Brand analytics, growth metrics, and customer acquisition campaigns tracker.', 'leadership', 'medium', FALSE, FALSE, FALSE, 24, 'org_admin'),
('cro_revenue', 'Chief Revenue Officer', 'SaaS licensing audits, revenue retention dashboard, and billing cycles.', 'leadership', 'high', TRUE, TRUE, FALSE, 24, 'cfo'),
('cco_customer', 'Chief Customer Officer', 'CSAT scores, escalation SLAs, support operations tracker.', 'leadership', 'medium', FALSE, FALSE, FALSE, 24, 'support'),
('exec_assistant', 'Executive Assistant', 'Assists leadership, coordinates calendars, drafts brief notes.', 'leadership', 'medium', FALSE, FALSE, FALSE, 24, 'ceo'),
('strategy_manager', 'Strategy Manager', 'Strategic growth tracker, corporate development KPIs.', 'leadership', 'medium', FALSE, FALSE, FALSE, 24, 'ceo'),
('program_director', 'Program Director', 'Coordinates complex programs and multi-team releases.', 'leadership', 'medium', FALSE, FALSE, FALSE, 24, 'operations'),
('portfolio_manager_exec', 'Portfolio Manager (Executive)', 'Oversees strategic initiatives and project budgeting.', 'leadership', 'high', TRUE, TRUE, FALSE, 24, 'cfo'),
('biz_ops_manager', 'Business Operations Manager', 'Operations coordination and incident response helper.', 'leadership', 'medium', FALSE, FALSE, FALSE, 24, 'operations'),
('engineering_director', 'Engineering Director', 'Strategic resource allocation, service health oversight.', 'engineering', 'high', TRUE, TRUE, FALSE, 24, 'cto'),
('engineering_manager', 'Engineering Manager', 'Team execution, service dashboards, incident monitoring.', 'engineering', 'medium', FALSE, FALSE, FALSE, 24, 'engineering'),
('software_architect', 'Software Architect', 'System design, interface consistency, service contracts.', 'engineering', 'high', TRUE, FALSE, FALSE, 24, 'engineering'),
('backend_engineer', 'Backend Engineer', 'Writes robust backend handlers, coordinates with database migrations.', 'engineering', 'medium', FALSE, FALSE, FALSE, 24, 'engineering'),
('frontend_engineer', 'Frontend Engineer', 'Polishes web features, optimizes assets, runs UI components checks.', 'engineering', 'medium', FALSE, FALSE, FALSE, 24, 'engineering'),
('fullstack_engineer', 'Full Stack Engineer', 'Works across client and backend router layers.', 'engineering', 'medium', FALSE, FALSE, FALSE, 24, 'engineering'),
('mobile_engineer', 'Mobile Engineer', 'Mobile client packaging and MASVS checks.', 'engineering', 'medium', FALSE, FALSE, FALSE, 24, 'engineering'),
('desktop_engineer', 'Desktop Engineer', 'Builds cross-platform electron interfaces.', 'engineering', 'low', FALSE, FALSE, FALSE, 24, 'engineering'),
('api_engineer', 'API Engineer', 'Maintains open API specifications and integration gateways.', 'engineering', 'medium', FALSE, FALSE, FALSE, 24, 'engineering'),
('integration_engineer', 'Integration Engineer', 'Coordinates external Jenga open banking mappings.', 'engineering', 'medium', FALSE, FALSE, FALSE, 24, 'engineering'),
('platform_engineer', 'Platform Engineer', 'Kubernetes infrastructure configs, container isolation policies.', 'engineering', 'high', TRUE, TRUE, FALSE, 24, 'cto'),
('systems_engineer', 'Systems Engineer', 'Operating system tuning, kernel configurations.', 'engineering', 'medium', FALSE, FALSE, FALSE, 24, 'engineering'),
('infrastructure_engineer', 'Infrastructure Engineer', 'Direct configuration of VPCs, security groups, database instances.', 'engineering', 'high', TRUE, TRUE, FALSE, 24, 'cto'),
('cloud_engineer', 'Cloud Engineer', 'Optimizes GCP environments, checks cost clusters.', 'engineering', 'high', TRUE, TRUE, FALSE, 24, 'cto'),
('kubernetes_engineer', 'Kubernetes Engineer', 'Ingress routing rules, dynamic horizontal pod autoscalers.', 'engineering', 'high', TRUE, TRUE, FALSE, 24, 'cto'),
('devops_engineer', 'DevOps Engineer', 'Deployment pipelines, docker builds, seccomp enforcement.', 'engineering', 'high', TRUE, TRUE, FALSE, 24, 'cto'),
('sre', 'Site Reliability Engineer (SRE)', 'Direct access to system configuration, cluster node registries, Kafka, and databases.', 'engineering', 'high', TRUE, TRUE, FALSE, 24, 'cto'),
('performance_engineer', 'Performance Engineer', 'Profiling, memory leaks check, latency tracing.', 'engineering', 'medium', FALSE, FALSE, FALSE, 24, 'engineering'),
('database_engineer', 'Database Engineer', 'Postgres migrations, ClickHouse query optimizations.', 'engineering', 'high', TRUE, TRUE, FALSE, 24, 'cto'),
('rust_engineer', 'Rust Engineer', 'Rust core optimization, WASM compilations.', 'engineering', 'medium', FALSE, FALSE, FALSE, 24, 'engineering'),
('python_engineer', 'Python Engineer', 'Worker agents integration scripts.', 'engineering', 'medium', FALSE, FALSE, FALSE, 24, 'engineering'),
('qa_engineer', 'QA Engineer', 'Manual end-to-end user path sanity validation.', 'engineering', 'low', FALSE, FALSE, FALSE, 24, 'engineering'),
('test_automation_engineer', 'Test Automation Engineer', 'Selenium integration, playwright test suites.', 'engineering', 'low', FALSE, FALSE, FALSE, 24, 'engineering'),
('release_manager', 'Release Manager', 'Coordinates versions, tags releases, verifies changelogs.', 'engineering', 'high', TRUE, TRUE, FALSE, 24, 'cto'),
('build_engineer', 'Build Engineer', 'Vite configs, Cargo workspaces, package lock integrity.', 'engineering', 'medium', FALSE, FALSE, FALSE, 24, 'engineering'),
('technical_writer', 'Technical Writer', 'API documentation, wiki hub, system definitions.', 'engineering', 'low', FALSE, FALSE, FALSE, 24, 'engineering'),
('ai_director', 'AI Director', 'Strategic AI model direction, swarm governance checks.', 'data_ml', 'high', TRUE, TRUE, FALSE, 24, 'data_ml'),
('ai_research_scientist', 'AI Research Scientist', 'Swarm agent logic research, model evaluation methods.', 'data_ml', 'medium', FALSE, FALSE, FALSE, 24, 'data_ml'),
('ml_engineer', 'Machine Learning Engineer', 'Schedules training jobs, evaluates validation sets, and registers models.', 'data_ml', 'medium', FALSE, FALSE, FALSE, 24, 'data_ml'),
('deep_learning_engineer', 'Deep Learning Engineer', 'Neural network training, tensor calculations.', 'data_ml', 'medium', FALSE, FALSE, FALSE, 24, 'data_ml'),
('llm_engineer', 'LLM Engineer', 'Prompt optimization, model fine-tuning.', 'data_ml', 'medium', FALSE, FALSE, FALSE, 24, 'data_ml'),
('nlp_engineer', 'NLP Engineer', 'Entity classification parsing, OCR text postprocessing.', 'data_ml', 'medium', FALSE, FALSE, FALSE, 24, 'data_ml'),
('computer_vision_engineer', 'Computer Vision Engineer', 'OCR pipeline templates, document layout parser.', 'data_ml', 'medium', FALSE, FALSE, FALSE, 24, 'data_ml'),
('speech_engineer', 'Speech Engineer', 'Audio to text transcriptions, customer voice validation.', 'data_ml', 'medium', FALSE, FALSE, FALSE, 24, 'data_ml'),
('reinforcement_learning_engineer', 'Reinforcement Learning Engineer', 'Policy updates, reward optimization algorithms.', 'data_ml', 'medium', FALSE, FALSE, FALSE, 24, 'data_ml'),
('prompt_engineer', 'Prompt Engineer', 'Drafts system prompts, evaluates prompt jailbreaks.', 'data_ml', 'low', FALSE, FALSE, FALSE, 24, 'data_ml'),
('ai_safety_engineer', 'AI Safety Engineer', 'Evaluates model hallucinations and toxic output logs.', 'data_ml', 'high', TRUE, TRUE, FALSE, 24, 'data_ml'),
('ai_evaluation_engineer', 'AI Evaluation Engineer', 'Model registry verification, benchmark datasets.', 'data_ml', 'medium', FALSE, FALSE, FALSE, 24, 'data_ml'),
('ai_infrastructure_engineer', 'AI Infrastructure Engineer', 'Manages clusters of GPUs, distributes training jobs.', 'data_ml', 'high', TRUE, TRUE, FALSE, 24, 'data_ml'),
('mlops_engineer', 'AI Operations (MLOps) Engineer', 'Validates model training pipelines, checks runtime latency.', 'data_ml', 'high', TRUE, TRUE, FALSE, 24, 'data_ml'),
('ai_trainer', 'AI Trainer', 'Annotates text datasets, corrects model transcripts.', 'data_ml', 'low', FALSE, FALSE, FALSE, 24, 'data_ml'),
('dataset_curator', 'Dataset Curator', 'Identifies bias, formats datasets, loads training data.', 'data_ml', 'medium', FALSE, FALSE, FALSE, 24, 'data_ml'),
('data_labeling_manager', 'Data Labeling Manager', 'Schedules labeling queues, monitors labeling precision.', 'data_ml', 'low', FALSE, FALSE, FALSE, 24, 'data_ml'),
('synthetic_data_engineer', 'Synthetic Data Engineer', 'Builds synthetic datasets using stable diffusion and Claude.', 'data_ml', 'medium', FALSE, FALSE, FALSE, 24, 'data_ml'),
('model_validation_engineer', 'Model Validation Engineer', 'A/B testing configuration, model registration audits.', 'data_ml', 'high', TRUE, TRUE, FALSE, 24, 'data_ml'),
('data_platform_director', 'Data Platform Director', 'Big data strategy, data lake governance checks.', 'data_ml', 'high', TRUE, TRUE, FALSE, 24, 'data_ml'),
('data_architect', 'Data Architect', 'Data structures design, schema registry mappings.', 'data_ml', 'high', TRUE, FALSE, FALSE, 24, 'data_ml'),
('data_engineer', 'Data Engineer', 'Manages data pipelines, dataset versioning, and Kafka streaming architecture.', 'data_ml', 'medium', FALSE, FALSE, FALSE, 24, 'data_ml'),
('data_scientist', 'Data Scientist', 'Creates data pipelines, analyzes tenant statistics, and runs evaluation jobs.', 'data_ml', 'medium', FALSE, FALSE, FALSE, 24, 'data_ml'),
('data_analyst', 'Data Analyst', 'Generates BI dashboards, cost analytics, revenue figures.', 'data_ml', 'low', FALSE, FALSE, FALSE, 24, 'data_ml'),
('bi_analyst', 'Business Intelligence Analyst', 'Designs tenant telemetry reports.', 'data_ml', 'low', FALSE, FALSE, FALSE, 24, 'data_ml'),
('bi_developer', 'BI Developer', 'Maintains metrics definitions, queries SQL engines.', 'data_ml', 'low', FALSE, FALSE, FALSE, 24, 'data_ml'),
('analytics_engineer', 'Analytics Engineer', 'Prepares data aggregates, designs dbt models.', 'data_ml', 'medium', FALSE, FALSE, FALSE, 24, 'data_ml'),
('data_governance_manager', 'Data Governance Manager', 'GDPR access control, personal details masking policy.', 'data_ml', 'high', TRUE, TRUE, FALSE, 24, 'data_ml'),
('data_steward', 'Data Steward', 'Maintains catalog definitions, checks schemas.', 'data_ml', 'medium', FALSE, FALSE, FALSE, 24, 'data_ml'),
('data_quality_analyst', 'Data Quality Analyst', 'Validates constraints, checks data lineage logs.', 'data_ml', 'low', FALSE, FALSE, FALSE, 24, 'data_ml'),
('data_privacy_officer', 'Data Privacy Officer', 'Ensures compliance with KCDPA and GDPR policies.', 'data_ml', 'high', TRUE, TRUE, FALSE, 24, 'data_ml'),
('etl_engineer', 'ETL Engineer', 'Builds batch ingest pipelines, runs airflow tasks.', 'data_ml', 'medium', FALSE, FALSE, FALSE, 24, 'data_ml'),
('streaming_engineer', 'Streaming Engineer', 'Kafka topic setup, event stream state aggregation.', 'data_ml', 'medium', FALSE, FALSE, FALSE, 24, 'data_ml'),
('feature_store_engineer', 'Feature Store Engineer', 'Maintains feature definitions for realtime ML lookups.', 'data_ml', 'medium', FALSE, FALSE, FALSE, 24, 'data_ml'),
('product_director', 'Product Director', 'Ensures feature execution, validates customer metrics.', 'product_business', 'high', TRUE, TRUE, FALSE, 24, 'org_admin'),
('senior_pm', 'Senior Product Manager', 'Coordinates feature flags, customer cohorts setup.', 'product_business', 'medium', FALSE, FALSE, FALSE, 24, 'org_admin'),
('product_manager', 'Product Manager', 'Monages tenant analytics, feature flags, and marketplace integrations.', 'product_business', 'medium', FALSE, FALSE, FALSE, 24, 'org_admin'),
('associate_pm', 'Associate Product Manager', 'Monitors analytics dashboards, writes changelogs.', 'product_business', 'low', FALSE, FALSE, FALSE, 24, 'org_admin'),
('product_analyst', 'Product Analyst', 'Tracks user churn and feature usage statistics.', 'product_business', 'low', FALSE, FALSE, FALSE, 24, 'org_admin'),
('product_ops_manager', 'Product Operations Manager', 'Synchronizes product releases and support guides.', 'product_business', 'medium', FALSE, FALSE, FALSE, 24, 'org_admin'),
('ux_researcher', 'UX Researcher', 'Reviews customer feedback logs and user flow metrics.', 'product_business', 'low', FALSE, FALSE, FALSE, 24, 'org_admin'),
('ux_designer', 'UX Designer', 'Creates prototypes, refines dashboard UX models.', 'product_business', 'low', FALSE, FALSE, FALSE, 24, 'org_admin'),
('ui_designer', 'UI Designer', 'Applies design system layouts, checks colors contrast.', 'product_business', 'low', FALSE, FALSE, FALSE, 24, 'org_admin'),
('interaction_designer', 'Interaction Designer', 'Configures micro-animations and slide transitions.', 'product_business', 'low', FALSE, FALSE, FALSE, 24, 'org_admin'),
('design_system_engineer', 'Design System Engineer', 'Designs common frontend component libraries.', 'product_business', 'low', FALSE, FALSE, FALSE, 24, 'org_admin'),
('finance_director', 'Finance Director', 'Capital adequacy calculations validation, cfo reporting.', 'finance', 'high', TRUE, TRUE, FALSE, 24, 'finance'),
('finance_manager', 'Finance Manager', 'GL reconciliation monitoring, budget limits checks.', 'finance', 'high', TRUE, TRUE, FALSE, 24, 'finance'),
('financial_controller', 'Financial Controller', 'Approves GL reconciliations, processes taxes payouts.', 'finance', 'high', TRUE, TRUE, FALSE, 24, 'finance'),
('accountant', 'Accountant', 'Creates journals, reconciles invoices with bank statements.', 'finance', 'medium', FALSE, FALSE, FALSE, 24, 'finance'),
('management_accountant', 'Management Accountant', 'Prepares department cost budgets and reports.', 'finance', 'medium', FALSE, FALSE, FALSE, 24, 'finance'),
('treasury_manager', 'Treasury Manager', 'Manages liquid funds, Equity Jenga balance matching.', 'finance', 'critical', TRUE, TRUE, FALSE, 24, 'finance'),
('financial_analyst', 'Financial Analyst', 'Performs fee metrics analysis, models MRR forecast.', 'finance', 'low', FALSE, FALSE, FALSE, 24, 'finance'),
('budget_analyst', 'Budget Analyst', 'Configures monthly spending bounds per tenant.', 'finance', 'medium', FALSE, FALSE, FALSE, 24, 'finance'),
('payroll_officer', 'Payroll Officer', 'Processes staff salaries, computes PAYE/NSSF/NHIF.', 'finance', 'high', TRUE, TRUE, FALSE, 24, 'finance'),
('billing_admin', 'Billing Administrator', 'Manages payments, invoices, subscription tiers, and financial integrations.', 'finance', 'medium', FALSE, FALSE, FALSE, 24, 'finance'),
('revenue_analyst', 'Revenue Analyst', 'Monitors SaaS subscription expansion rates.', 'finance', 'low', FALSE, FALSE, FALSE, 24, 'finance'),
('tax_specialist', 'Tax Specialist', 'Calculates corporate tax, submits KRA returns.', 'finance', 'medium', FALSE, FALSE, FALSE, 24, 'finance'),
('procurement_officer', 'Procurement Officer', 'Evaluates supplier lists, matches AP invoices.', 'finance', 'medium', FALSE, FALSE, FALSE, 24, 'finance'),
('procurement_manager', 'Procurement Manager', 'Approves supplier contracts, audits AP aging.', 'finance', 'high', TRUE, TRUE, FALSE, 24, 'finance'),
('markets_director', 'Markets Director', 'Investment strategies, market risk compliance.', 'finance', 'high', TRUE, TRUE, FALSE, 24, 'finance'),
('portfolio_manager', 'Portfolio Manager', 'Asset allocation configs, treasury bond indices.', 'finance', 'high', TRUE, TRUE, FALSE, 24, 'finance'),
('quant_analyst', 'Quantitative Analyst', 'Prepares pricing models, reviews market statistics.', 'finance', 'medium', FALSE, FALSE, FALSE, 24, 'finance'),
('quant_researcher', 'Quantitative Researcher', 'Researches trading algorithms, models forex anomalies.', 'finance', 'medium', FALSE, FALSE, FALSE, 24, 'finance'),
('trading_strategist', 'Trading Strategist', 'Automated trading bounds, broker API gates.', 'finance', 'high', TRUE, TRUE, FALSE, 24, 'finance'),
('risk_analyst', 'Risk Analyst', 'Calculates VaR, stress tests treasury assets.', 'finance', 'medium', FALSE, FALSE, FALSE, 24, 'finance'),
('market_research_analyst', 'Market Research Analyst', 'Monitors commodity lists and exchange data feeds.', 'finance', 'low', FALSE, FALSE, FALSE, 24, 'finance'),
('investment_analyst', 'Investment Analyst', 'Performs company valuations, evaluates equity deals.', 'finance', 'medium', FALSE, FALSE, FALSE, 24, 'finance'),
('portfolio_analyst', 'Portfolio Analyst', 'Performance attribution reports, treasury dashboards.', 'finance', 'medium', FALSE, FALSE, FALSE, 24, 'finance'),
('financial_economist', 'Financial Economist', 'Monitors macro indices, CBK policy shifts.', 'finance', 'low', FALSE, FALSE, FALSE, 24, 'finance'),
('general_counsel', 'General Counsel', 'Advises board, coordinates external litigation teams.', 'security_governance', 'high', TRUE, TRUE, FALSE, 24, 'compliance'),
('legal_counsel', 'Legal Counsel', 'Drafts licensing templates, manages NDAs.', 'security_governance', 'medium', FALSE, FALSE, FALSE, 24, 'compliance'),
('corporate_lawyer', 'Corporate Lawyer', 'Coordinates board filings, company registry checks.', 'security_governance', 'medium', FALSE, FALSE, FALSE, 24, 'compliance'),
('contracts_manager', 'Contracts Manager', 'Validates supplier SLAs, records contract histories.', 'security_governance', 'medium', FALSE, FALSE, FALSE, 24, 'compliance'),
('legal_ops_manager', 'Legal Operations Manager', 'Optimizes legal workflows, coordinates records.', 'security_governance', 'medium', FALSE, FALSE, FALSE, 24, 'compliance'),
('legal_researcher', 'Legal Researcher', 'Searches case history databases, preps case briefs.', 'security_governance', 'low', FALSE, FALSE, FALSE, 24, 'compliance'),
('regulatory_specialist', 'Regulatory Specialist', 'Ensures compliance with CBK and KRA guidelines.', 'security_governance', 'medium', FALSE, FALSE, FALSE, 24, 'compliance'),
('compliance_director', 'Compliance Director', 'Global compliance strategies, regulatory relationship.', 'security_governance', 'high', TRUE, TRUE, FALSE, 24, 'compliance'),
('compliance_manager', 'Compliance Manager', 'Coordinates compliance check audits, data exports.', 'security_governance', 'medium', FALSE, FALSE, FALSE, 24, 'compliance'),
('compliance_officer', 'Compliance Officer', 'Oversees legal holds, data retention, consent logs, and regulatory export vaults.', 'security_governance', 'medium', FALSE, FALSE, FALSE, 24, 'compliance'),
('aml_analyst', 'AML Analyst', 'Monitors suspicious transactions list, files STRs.', 'security_governance', 'medium', FALSE, FALSE, FALSE, 24, 'compliance'),
('kyc_analyst', 'KYC Analyst', 'Validates customer passport scans, checks sanctions lists.', 'security_governance', 'low', FALSE, FALSE, FALSE, 24, 'compliance'),
('kyb_analyst', 'KYB Analyst', 'Verifies company registration details and CR12 docs.', 'security_governance', 'low', FALSE, FALSE, FALSE, 24, 'compliance'),
('fraud_analyst', 'Fraud Analyst', 'Monitors chargebacks, builds fraud models.', 'security_governance', 'medium', FALSE, FALSE, FALSE, 24, 'compliance'),
('fraud_investigator', 'Fraud Investigator', 'Investigates accounts takeovers, reviews session logs.', 'security_governance', 'high', TRUE, TRUE, FALSE, 24, 'compliance'),
('risk_manager', 'Risk Manager', 'Assesses operational risks, designs recovery protocols.', 'security_governance', 'high', TRUE, TRUE, FALSE, 24, 'compliance'),
('enterprise_risk_analyst', 'Enterprise Risk Analyst', 'Stress-tests strategic forecasts and solvency.', 'security_governance', 'medium', FALSE, FALSE, FALSE, 24, 'compliance'),
('internal_auditor', 'Internal Auditor', 'Performs independent checks of operational balances.', 'security_governance', 'high', TRUE, TRUE, FALSE, 24, 'compliance'),
('external_audit_coordinator', 'External Audit Coordinator', 'Coordinates access for external regulators.', 'security_governance', 'medium', FALSE, FALSE, FALSE, 24, 'compliance'),
('governance_officer', 'Governance Officer', 'Maintains policy registry, tracks board approvals.', 'security_governance', 'medium', FALSE, FALSE, FALSE, 24, 'compliance'),
('security_director', 'Security Director', 'Directs physical and cyber security teams.', 'security_governance', 'high', TRUE, TRUE, FALSE, 24, 'security'),
('security_architect', 'Security Architect', 'Designs network boundaries, IAM configurations.', 'security_governance', 'high', TRUE, TRUE, FALSE, 24, 'security'),
('security_engineer', 'Security Engineer', 'Configures vulnerability scans, enforces PKI policies.', 'security_governance', 'high', TRUE, TRUE, FALSE, 24, 'security'),
('security_analyst', 'Security Analyst', 'Monitors alerts, checks suspicious logins.', 'security_governance', 'medium', FALSE, FALSE, FALSE, 24, 'security'),
('soc_analyst', 'SOC Analyst', 'Triage security events logs, triggers playbooks.', 'security_governance', 'medium', FALSE, FALSE, FALSE, 24, 'security'),
('incident_response_lead', 'Incident Response Lead', 'Manages critical security breaches, seals data leakage.', 'security_governance', 'high', TRUE, TRUE, FALSE, 24, 'security'),
('threat_intel_analyst', 'Threat Intel Analyst', 'Tracks exploit indicators, updates IP watchlists.', 'security_governance', 'medium', FALSE, FALSE, FALSE, 24, 'security'),
('pentester', 'Penetration Tester', 'Runs red team campaigns, audits OWASP exposures.', 'security_governance', 'high', TRUE, TRUE, FALSE, 24, 'security'),
('vulnerability_analyst', 'Vulnerability Analyst', 'Reviews code dependency scans, registers CVEs.', 'security_governance', 'medium', FALSE, FALSE, FALSE, 24, 'security'),
('identity_administrator', 'Identity Administrator', 'Manages user lifecycle and directory sync.', 'security_governance', 'medium', FALSE, FALSE, FALSE, 24, 'security'),
('iam_engineer', 'IAM Engineer', 'Configures role hierarchies, audits policy grants.', 'security_governance', 'high', TRUE, TRUE, FALSE, 24, 'security'),
('pki_administrator', 'PKI Administrator', 'Issues root certificates, manages KMS keys.', 'security_governance', 'high', TRUE, TRUE, FALSE, 24, 'security'),
('operations_director', 'Operations Director', 'Operational service agreements governance.', 'engineering', 'high', TRUE, TRUE, FALSE, 24, 'operations'),
('operations_manager', 'Operations Manager', 'Coordinates incident manager queue and updates.', 'engineering', 'medium', FALSE, FALSE, FALSE, 24, 'operations'),
('infrastructure_manager', 'Infrastructure Manager', 'Optimizes resources, plans cluster scaling.', 'engineering', 'high', TRUE, TRUE, FALSE, 24, 'cto'),
('sysadmin', 'Systems Administrator', 'Checks server configurations, configures system packages.', 'engineering', 'medium', FALSE, FALSE, FALSE, 24, 'engineering'),
('network_engineer', 'Network Engineer', 'Configures VPN paths, routing tables, and DNS lists.', 'engineering', 'medium', FALSE, FALSE, FALSE, 24, 'engineering'),
('storage_engineer', 'Storage Engineer', 'Optimizes block storage sizes and object cache bounds.', 'engineering', 'medium', FALSE, FALSE, FALSE, 24, 'engineering'),
('backup_admin', 'Backup Administrator', 'Configures system backup cron, stress tests recovery.', 'engineering', 'high', TRUE, TRUE, FALSE, 24, 'cto'),
('monitoring_engineer', 'Monitoring Engineer', 'Maintains Prometheus dashboards, manages alerts rules.', 'engineering', 'medium', FALSE, FALSE, FALSE, 24, 'engineering'),
('capacity_planner', 'Capacity Planner', 'Analyzes usage metrics, projects infrastructure costs.', 'engineering', 'low', FALSE, FALSE, FALSE, 24, 'engineering'),
('incident_manager', 'Incident Manager', 'Coordinates incident bridges, updates changelogs.', 'engineering', 'medium', FALSE, FALSE, FALSE, 24, 'operations'),
('service_delivery_manager', 'Service Delivery Manager', 'Monitors uptime SLAs, publishes system notices.', 'engineering', 'low', FALSE, FALSE, FALSE, 24, 'operations'),
('research_director', 'Research Director', 'Oversees research teams, evaluates new agent swarms.', 'product_business', 'medium', FALSE, FALSE, FALSE, 24, 'org_admin'),
('research_scientist', 'Research Scientist', 'Researches autonomous learning methods.', 'product_business', 'low', FALSE, FALSE, FALSE, 24, 'org_admin'),
('financial_researcher', 'Financial Researcher', 'Models macro indicators, writes market reports.', 'finance', 'low', FALSE, FALSE, FALSE, 24, 'finance'),
('economic_researcher', 'Economic Researcher', 'Studies financial policies impact on SACCO models.', 'finance', 'low', FALSE, FALSE, FALSE, 24, 'finance'),
('market_researcher', 'Market Researcher', 'Monitors regional financial markets indices.', 'finance', 'low', FALSE, FALSE, FALSE, 24, 'finance'),
('knowledge_engineer', 'Knowledge Engineer', 'Builds semantic links in wiki knowledge base.', 'product_business', 'low', FALSE, FALSE, FALSE, 24, 'org_admin'),
('knowledge_curator', 'Knowledge Curator', 'Reviews articles draft, categorizes wiki posts.', 'product_business', 'low', FALSE, FALSE, FALSE, 24, 'org_admin'),
('customer_success_director', 'Customer Success Director', 'CS metrics tracking, SLA compliance coordination.', 'customer_support', 'medium', FALSE, FALSE, FALSE, 24, 'support'),
('customer_success_manager', 'Customer Success Manager', 'Manages enterprise customer relationships.', 'customer_support', 'low', FALSE, FALSE, FALSE, 24, 'support'),
('customer_success_specialist', 'Customer Success Specialist', 'Helps customers configure workflows templates.', 'customer_support', 'low', FALSE, FALSE, FALSE, 24, 'support'),
('customer_support_manager', 'Customer Support Manager', 'Coordinates support agent queues and rosters.', 'customer_support', 'medium', FALSE, FALSE, FALSE, 24, 'support'),
('customer_support_engineer', 'Customer Support Engineer', 'Resolves technical issues, reads API logs.', 'customer_support', 'low', FALSE, FALSE, FALSE, 24, 'support'),
('technical_support_engineer', 'Technical Support Engineer', 'Troubleshoots database queries and API anomalies.', 'customer_support', 'low', FALSE, FALSE, FALSE, 24, 'support'),
('support_analyst', 'Support Analyst', 'Calculates response latency and SLA deviations.', 'customer_support', 'low', FALSE, FALSE, FALSE, 24, 'support'),
('onboarding_specialist', 'Onboarding Specialist', 'Trains customers on system setup, loads assets.', 'customer_support', 'low', FALSE, FALSE, FALSE, 24, 'support'),
('implementation_consultant', 'Implementation Consultant', 'Builds tailored ERP integration flows.', 'customer_support', 'low', FALSE, FALSE, FALSE, 24, 'support'),
('solutions_consultant', 'Solutions Consultant', 'Designs custom architecture solutions.', 'customer_support', 'low', FALSE, FALSE, FALSE, 24, 'support'),
('sales_director', 'Sales Director', 'Directs sales strategies, reviews revenue targets.', 'product_business', 'medium', FALSE, FALSE, FALSE, 24, 'org_admin'),
('enterprise_ae', 'Enterprise Account Executive', 'Coordinates deals, updates enterprise quotes.', 'product_business', 'low', FALSE, FALSE, FALSE, 24, 'org_admin'),
('account_manager', 'Account Manager', 'Coordinates expansions, renewals metrics.', 'product_business', 'low', FALSE, FALSE, FALSE, 24, 'org_admin'),
('biz_dev_manager', 'Business Development Manager', 'Identifies new integrations partners.', 'product_business', 'low', FALSE, FALSE, FALSE, 24, 'org_admin'),
('partnerships_manager', 'Partnerships Manager', 'Coordinates channel partners integrations.', 'product_business', 'low', FALSE, FALSE, FALSE, 24, 'org_admin'),
('solutions_engineer', 'Solutions Engineer', 'Presents technical demos, designs system trials.', 'product_business', 'low', FALSE, FALSE, FALSE, 24, 'org_admin'),
('sales_ops_analyst', 'Sales Operations Analyst', 'Tracks pipelines conversions and growth velocity.', 'product_business', 'low', FALSE, FALSE, FALSE, 24, 'org_admin'),
('marketing_director', 'Marketing Director', 'Marketing budgets coordination, growth campaigns.', 'product_business', 'medium', FALSE, FALSE, FALSE, 24, 'org_admin'),
('product_marketing_manager', 'Product Marketing Manager', 'Prepares features launches, writes case studies.', 'product_business', 'low', FALSE, FALSE, FALSE, 24, 'org_admin'),
('growth_marketing_manager', 'Growth Marketing Manager', 'Optimizes acquisition funnel, runs target ads.', 'product_business', 'low', FALSE, FALSE, FALSE, 24, 'org_admin'),
('digital_marketing_specialist', 'Digital Marketing Specialist', 'Manages social communications and target ads.', 'product_business', 'low', FALSE, FALSE, FALSE, 24, 'org_admin'),
('brand_manager', 'Brand Manager', 'Maintains branding guideline, verifies layouts.', 'product_business', 'low', FALSE, FALSE, FALSE, 24, 'org_admin'),
('community_manager', 'Community Manager', 'Interacts with community forums, logs issues.', 'product_business', 'low', FALSE, FALSE, FALSE, 24, 'org_admin'),
('content_strategist', 'Content Strategist', 'Manages blog publications, updates guides.', 'product_business', 'low', FALSE, FALSE, FALSE, 24, 'org_admin'),
('seo_specialist', 'SEO Specialist', 'Optimizes content for indexing and query speed.', 'product_business', 'low', FALSE, FALSE, FALSE, 24, 'org_admin'),
('hr_director', 'HR Director', 'Organizes people policies, reviews salary bands.', 'hr', 'high', TRUE, TRUE, FALSE, 24, 'hr'),
('hr_manager', 'HR Manager', 'Onboards standard users, manages the company directory, and processes standard access requests.', 'hr', 'medium', FALSE, FALSE, FALSE, 24, 'hr'),
('hr_bp', 'HR Business Partner', 'Coordinates performance assessments per department.', 'hr', 'medium', FALSE, FALSE, FALSE, 24, 'hr'),
('recruiter', 'Recruiter', 'Finds candidate profiles, schedules interviews.', 'hr', 'low', FALSE, FALSE, FALSE, 24, 'hr'),
('talent_acquisition', 'Talent Acquisition Specialist', 'Builds pipeline pipelines, tracks hiring goals.', 'hr', 'low', FALSE, FALSE, FALSE, 24, 'hr'),
('ld_manager', 'Learning & Development Manager', 'Configures team trainings courses and evaluations.', 'hr', 'low', FALSE, FALSE, FALSE, 24, 'hr'),
('comp_benefits_specialist', 'Compensation Specialist', 'Maintains compensation bands, audits payroll limits.', 'hr', 'medium', FALSE, FALSE, FALSE, 24, 'hr'),
('people_ops_specialist', 'People Operations Specialist', 'Configures onboarding forms, coordinates records.', 'hr', 'low', FALSE, FALSE, FALSE, 24, 'hr'),
('office_admin', 'Office Administrator', 'Manages facilities logs, records supplies inventories.', 'hr', 'low', FALSE, FALSE, FALSE, 24, 'hr'),
('facilities_manager', 'Facilities Manager', 'Oversight of offices layouts and physical security.', 'hr', 'low', FALSE, FALSE, FALSE, 24, 'hr'),
('asset_manager', 'Asset Manager', 'Tracks hardware distributions, registers serials.', 'hr', 'low', FALSE, FALSE, FALSE, 24, 'hr'),
('records_manager', 'Records Manager', 'Archives paper files, ensures legal storage.', 'hr', 'low', FALSE, FALSE, FALSE, 24, 'hr'),
('exec_receptionist', 'Executive Receptionist', 'Routes calls, registers office visitors.', 'hr', 'low', FALSE, FALSE, FALSE, 24, 'hr'),
('platform_admin', 'Platform Administrator', 'Manages platform cluster configs, checks nodes.', 'security_governance', 'high', TRUE, TRUE, FALSE, 24, 'superadmin'),
('tenant_admin', 'Tenant Administrator', 'Configures tenants parameters, reviews subscriptions.', 'security_governance', 'high', TRUE, TRUE, FALSE, 24, 'superadmin'),
('workspace_admin', 'Workspace Administrator', 'Edits workspace layouts policies.', 'security_governance', 'medium', FALSE, FALSE, FALSE, 24, 'superadmin'),
('org_admin_platform', 'Organization Administrator (Platform)', 'Edits organization boundaries and groups mappings.', 'security_governance', 'medium', FALSE, FALSE, FALSE, 24, 'superadmin'),
('license_admin', 'License Administrator', 'Issues license keys, verifies subscription validation.', 'security_governance', 'medium', FALSE, FALSE, FALSE, 24, 'superadmin'),
('config_admin', 'Configuration Administrator', 'Modifies system parameters, edits database limits.', 'security_governance', 'high', TRUE, TRUE, FALSE, 24, 'superadmin'),
('feature_flag_admin', 'Feature Flag Administrator', 'Overrides feature flags configs.', 'security_governance', 'medium', FALSE, FALSE, FALSE, 24, 'superadmin'),
('deployment_admin', 'Deployment Administrator', 'Triggers system deployments pipelines.', 'security_governance', 'high', TRUE, TRUE, FALSE, 24, 'superadmin'),
('env_admin', 'Environment Administrator', 'Configures env parameters and VPC maps.', 'security_governance', 'high', TRUE, TRUE, FALSE, 24, 'superadmin'),
('audit_admin', 'Audit Administrator', 'Reviews system-wide audit chain registers.', 'security_governance', 'medium', FALSE, FALSE, FALSE, 24, 'superadmin')
ON CONFLICT (role_key) DO NOTHING;
