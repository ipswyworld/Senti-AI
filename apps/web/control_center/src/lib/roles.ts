export interface Role {
  key: string;
  name: string;
  category: 'leadership' | 'product_business' | 'engineering' | 'data_ml' | 'security_governance' | 'customer_support' | 'finance' | 'hr' | 'system';
  description: string;
  riskLevel: 'critical' | 'high' | 'medium' | 'low';
  canOnboard: boolean;
  workstation: string;
  requiresApproval: boolean;
}

export const ROLE_CATEGORIES = [
  { key: 'leadership', label: 'Leadership' },
  { key: 'product_business', label: 'Product & Business' },
  { key: 'engineering', label: 'Engineering & DevOps' },
  { key: 'data_ml', label: 'Data & ML Engineering' },
  { key: 'security_governance', label: 'Security & Governance' },
  { key: 'customer_support', label: 'Customer Support' },
  { key: 'finance', label: 'Finance & Billing' },
  { key: 'hr', label: 'Human Resources' },
  { key: 'system', label: 'System Integration' }
] as const;

export const ROLES: Role[] = [
  // Executive Leadership
  { key: 'superadmin', name: 'Super Administrator', category: 'leadership', description: 'Full global system governance, policy creation, and system break-glass control.', riskLevel: 'critical', canOnboard: true, workstation: 'superadmin', requiresApproval: true },
  { key: 'founder', name: 'Founder', category: 'leadership', description: 'Co-founder with high-level strategy, execution authority, and system override clearance.', riskLevel: 'critical', canOnboard: true, workstation: 'ceo', requiresApproval: true },
  { key: 'ceo', name: 'Chief Executive Officer', category: 'leadership', description: 'Executive dashboard access, business metrics, and high-level approval authority.', riskLevel: 'critical', canOnboard: false, workstation: 'ceo', requiresApproval: true },
  { key: 'coo', name: 'Chief Operating Officer', category: 'leadership', description: 'Day-to-day operations dashboard, system incident review, and scheduled jobs monitoring.', riskLevel: 'high', canOnboard: true, workstation: 'operations', requiresApproval: true },
  { key: 'cto', name: 'Chief Technology Officer', category: 'leadership', description: 'System health, infrastructure architecture, deployments, and model registry management.', riskLevel: 'critical', canOnboard: false, workstation: 'cto', requiresApproval: true },
  { key: 'cio', name: 'Chief Information Officer', category: 'leadership', description: 'Enterprise system planning, cloud infrastructure governance, and IT lifecycle management.', riskLevel: 'high', canOnboard: false, workstation: 'cto', requiresApproval: true },
  { key: 'cfo', name: 'Chief Financial Officer', category: 'leadership', description: 'Revenue tracking, cost dashboards, invoicing, and high-risk payment approval.', riskLevel: 'critical', canOnboard: false, workstation: 'cfo', requiresApproval: true },
  { key: 'cpo', name: 'Chief Product Officer', category: 'leadership', description: 'Product roadmap alignment, user telemetry dashboards, and platform release approval.', riskLevel: 'high', canOnboard: false, workstation: 'org_admin', requiresApproval: true },
  { key: 'cdo', name: 'Chief Data Officer', category: 'leadership', description: 'Data warehouse architecture, business intelligence operations, and data pipeline governance.', riskLevel: 'high', canOnboard: false, workstation: 'data_ml', requiresApproval: true },
  { key: 'caio', name: 'Chief AI Officer', category: 'leadership', description: 'AI swarm policies, dataset evaluation governance, and model training deployment permission.', riskLevel: 'high', canOnboard: false, workstation: 'data_ml', requiresApproval: true },
  { key: 'ciso', name: 'Chief Information Security Officer', category: 'leadership', description: 'Manages security event monitoring, user sessions, key rotation, and audit logs.', riskLevel: 'critical', canOnboard: false, workstation: 'security', requiresApproval: true },
  { key: 'cro', name: 'Chief Risk Officer', category: 'leadership', description: 'Enterprise risk tracking, compliance dashboards, and audit verification.', riskLevel: 'high', canOnboard: false, workstation: 'compliance', requiresApproval: true },
  { key: 'cco', name: 'Chief Compliance Officer', category: 'leadership', description: 'Oversees legal holds, data retention, consent logs, and regulatory export vaults.', riskLevel: 'high', canOnboard: false, workstation: 'compliance', requiresApproval: true },
  { key: 'clo', name: 'Chief Legal Officer', category: 'leadership', description: 'Corporate litigation oversight, contract compliance, and regulatory liaison.', riskLevel: 'high', canOnboard: false, workstation: 'compliance', requiresApproval: true },
  { key: 'cmo', name: 'Chief Marketing Officer', category: 'leadership', description: 'Brand analytics, growth metrics, and customer acquisition campaigns tracker.', riskLevel: 'medium', canOnboard: false, workstation: 'org_admin', requiresApproval: false },
  { key: 'cro_revenue', name: 'Chief Revenue Officer', category: 'leadership', description: 'SaaS licensing audits, revenue retention dashboard, and billing cycles.', riskLevel: 'high', canOnboard: false, workstation: 'cfo', requiresApproval: true },
  { key: 'cco_customer', name: 'Chief Customer Officer', category: 'leadership', description: 'CSAT scores, escalation SLAs, support operations tracker.', riskLevel: 'medium', canOnboard: false, workstation: 'support', requiresApproval: false },

  // Executive Office
  { key: 'exec_assistant', name: 'Executive Assistant', category: 'leadership', description: 'Assists leadership, coordinates calendars, drafts brief notes.', riskLevel: 'medium', canOnboard: false, workstation: 'ceo', requiresApproval: false },
  { key: 'strategy_manager', name: 'Strategy Manager', category: 'leadership', description: 'Strategic growth tracker, corporate development KPIs.', riskLevel: 'medium', canOnboard: false, workstation: 'ceo', requiresApproval: false },
  { key: 'program_director', name: 'Program Director', category: 'leadership', description: 'Coordinates complex programs and multi-team releases.', riskLevel: 'medium', canOnboard: false, workstation: 'operations', requiresApproval: false },
  { key: 'portfolio_manager_exec', name: 'Portfolio Manager (Executive)', category: 'leadership', description: 'Oversees strategic initiatives and project budgeting.', riskLevel: 'high', canOnboard: false, workstation: 'cfo', requiresApproval: true },
  { key: 'biz_ops_manager', name: 'Business Operations Manager', category: 'leadership', description: 'Operations coordination and incident response helper.', riskLevel: 'medium', canOnboard: false, workstation: 'operations', requiresApproval: false },

  // Engineering
  { key: 'engineering_director', name: 'Engineering Director', category: 'engineering', description: 'Strategic resource allocation, service health oversight.', riskLevel: 'high', canOnboard: false, workstation: 'cto', requiresApproval: true },
  { key: 'engineering_manager', name: 'Engineering Manager', category: 'engineering', description: 'Team execution, service dashboards, incident monitoring.', riskLevel: 'medium', canOnboard: false, workstation: 'engineering', requiresApproval: false },
  { key: 'software_architect', name: 'Software Architect', category: 'engineering', description: 'System design, interface consistency, service contracts.', riskLevel: 'high', canOnboard: false, workstation: 'engineering', requiresApproval: false },
  { key: 'backend_engineer', name: 'Backend Engineer', category: 'engineering', description: 'Writes robust backend handlers, coordinates with database migrations.', riskLevel: 'medium', canOnboard: false, workstation: 'engineering', requiresApproval: false },
  { key: 'frontend_engineer', name: 'Frontend Engineer', category: 'engineering', description: 'Polishes web features, optimizes assets, runs UI components checks.', riskLevel: 'medium', canOnboard: false, workstation: 'engineering', requiresApproval: false },
  { key: 'fullstack_engineer', name: 'Full Stack Engineer', category: 'engineering', description: 'Works across client and backend router layers.', riskLevel: 'medium', canOnboard: false, workstation: 'engineering', requiresApproval: false },
  { key: 'mobile_engineer', name: 'Mobile Engineer', category: 'engineering', description: 'Mobile client packaging and MASVS checks.', riskLevel: 'medium', canOnboard: false, workstation: 'engineering', requiresApproval: false },
  { key: 'desktop_engineer', name: 'Desktop Engineer', category: 'engineering', description: 'Builds cross-platform electron interfaces.', riskLevel: 'low', canOnboard: false, workstation: 'engineering', requiresApproval: false },
  { key: 'api_engineer', name: 'API Engineer', category: 'engineering', description: 'Maintains open API specifications and integration gateways.', riskLevel: 'medium', canOnboard: false, workstation: 'engineering', requiresApproval: false },
  { key: 'integration_engineer', name: 'Integration Engineer', category: 'engineering', description: 'Coordinates external Jenga open banking mappings.', riskLevel: 'medium', canOnboard: false, workstation: 'engineering', requiresApproval: false },
  { key: 'platform_engineer', name: 'Platform Engineer', category: 'engineering', description: 'Kubernetes infrastructure configs, container isolation policies.', riskLevel: 'high', canOnboard: false, workstation: 'cto', requiresApproval: true },
  { key: 'systems_engineer', name: 'Systems Engineer', category: 'engineering', description: 'Operating system tuning, kernel configurations.', riskLevel: 'medium', canOnboard: false, workstation: 'engineering', requiresApproval: false },
  { key: 'infrastructure_engineer', name: 'Infrastructure Engineer', category: 'engineering', description: 'Direct configuration of VPCs, security groups, database instances.', riskLevel: 'high', canOnboard: false, workstation: 'cto', requiresApproval: true },
  { key: 'cloud_engineer', name: 'Cloud Engineer', category: 'engineering', description: 'Optimizes GCP environments, checks cost clusters.', riskLevel: 'high', canOnboard: false, workstation: 'cto', requiresApproval: true },
  { key: 'kubernetes_engineer', name: 'Kubernetes Engineer', category: 'engineering', description: 'Ingress routing rules, dynamic horizontal pod autoscalers.', riskLevel: 'high', canOnboard: false, workstation: 'cto', requiresApproval: true },
  { key: 'devops_engineer', name: 'DevOps Engineer', category: 'engineering', description: 'Deployment pipelines, docker builds, seccomp enforcement.', riskLevel: 'high', canOnboard: false, workstation: 'cto', requiresApproval: true },
  { key: 'sre', name: 'Site Reliability Engineer (SRE)', category: 'engineering', description: 'Direct access to system configuration, cluster node registries, Kafka, and databases.', riskLevel: 'high', canOnboard: false, workstation: 'cto', requiresApproval: true },
  { key: 'performance_engineer', name: 'Performance Engineer', category: 'engineering', description: 'Profiling, memory leaks check, latency tracing.', riskLevel: 'medium', canOnboard: false, workstation: 'engineering', requiresApproval: false },
  { key: 'database_engineer', name: 'Database Engineer', category: 'engineering', description: 'Postgres migrations, ClickHouse query optimizations.', riskLevel: 'high', canOnboard: false, workstation: 'cto', requiresApproval: true },
  { key: 'rust_engineer', name: 'Rust Engineer', category: 'engineering', description: 'Rust core optimization, WASM compilations.', riskLevel: 'medium', canOnboard: false, workstation: 'engineering', requiresApproval: false },
  { key: 'python_engineer', name: 'Python Engineer', category: 'engineering', description: 'Worker agents integration scripts.', riskLevel: 'medium', canOnboard: false, workstation: 'engineering', requiresApproval: false },
  { key: 'qa_engineer', name: 'QA Engineer', category: 'engineering', description: 'Manual end-to-end user path sanity validation.', riskLevel: 'low', canOnboard: false, workstation: 'engineering', requiresApproval: false },
  { key: 'test_automation_engineer', name: 'Test Automation Engineer', category: 'engineering', description: 'Selenium integration, playwright test suites.', riskLevel: 'low', canOnboard: false, workstation: 'engineering', requiresApproval: false },
  { key: 'release_manager', name: 'Release Manager', category: 'engineering', description: 'Coordinates versions, tags releases, verifies changelogs.', riskLevel: 'high', canOnboard: false, workstation: 'cto', requiresApproval: true },
  { key: 'build_engineer', name: 'Build Engineer', category: 'engineering', description: 'Vite configs, Cargo workspaces, package lock integrity.', riskLevel: 'medium', canOnboard: false, workstation: 'engineering', requiresApproval: false },
  { key: 'technical_writer', name: 'Technical Writer', category: 'engineering', description: 'API documentation, wiki hub, system definitions.', riskLevel: 'low', canOnboard: false, workstation: 'engineering', requiresApproval: false },

  // AI & Machine Learning
  { key: 'ai_director', name: 'AI Director', category: 'data_ml', description: 'Strategic AI model direction, swarm governance checks.', riskLevel: 'high', canOnboard: false, workstation: 'data_ml', requiresApproval: true },
  { key: 'ai_research_scientist', name: 'AI Research Scientist', category: 'data_ml', description: 'Swarm agent logic research, model evaluation methods.', riskLevel: 'medium', canOnboard: false, workstation: 'data_ml', requiresApproval: false },
  { key: 'ml_engineer', name: 'Machine Learning Engineer', category: 'data_ml', description: 'Schedules training jobs, evaluates validation sets, and registers models.', riskLevel: 'medium', canOnboard: false, workstation: 'data_ml', requiresApproval: false },
  { key: 'deep_learning_engineer', name: 'Deep Learning Engineer', category: 'data_ml', description: 'Neural network training, tensor calculations.', riskLevel: 'medium', canOnboard: false, workstation: 'data_ml', requiresApproval: false },
  { key: 'llm_engineer', name: 'LLM Engineer', category: 'data_ml', description: 'Prompt optimization, model fine-tuning.', riskLevel: 'medium', canOnboard: false, workstation: 'data_ml', requiresApproval: false },
  { key: 'nlp_engineer', name: 'NLP Engineer', category: 'data_ml', description: 'Entity classification parsing, OCR text postprocessing.', riskLevel: 'medium', canOnboard: false, workstation: 'data_ml', requiresApproval: false },
  { key: 'computer_vision_engineer', name: 'Computer Vision Engineer', category: 'data_ml', description: 'OCR pipeline templates, document layout parser.', riskLevel: 'medium', canOnboard: false, workstation: 'data_ml', requiresApproval: false },
  { key: 'speech_engineer', name: 'Speech Engineer', category: 'data_ml', description: 'Audio to text transcriptions, customer voice validation.', riskLevel: 'medium', canOnboard: false, workstation: 'data_ml', requiresApproval: false },
  { key: 'reinforcement_learning_engineer', name: 'Reinforcement Learning Engineer', category: 'data_ml', description: 'Policy updates, reward optimization algorithms.', riskLevel: 'medium', canOnboard: false, workstation: 'data_ml', requiresApproval: false },
  { key: 'prompt_engineer', name: 'Prompt Engineer', category: 'data_ml', description: 'Drafts system prompts, evaluates prompt jailbreaks.', riskLevel: 'low', canOnboard: false, workstation: 'data_ml', requiresApproval: false },
  { key: 'ai_safety_engineer', name: 'AI Safety Engineer', category: 'data_ml', description: 'Evaluates model hallucinations and toxic output logs.', riskLevel: 'high', canOnboard: false, workstation: 'data_ml', requiresApproval: true },
  { key: 'ai_evaluation_engineer', name: 'AI Evaluation Engineer', category: 'data_ml', description: 'Model registry verification, benchmark datasets.', riskLevel: 'medium', canOnboard: false, workstation: 'data_ml', requiresApproval: false },
  { key: 'ai_infrastructure_engineer', name: 'AI Infrastructure Engineer', category: 'data_ml', description: 'Manages clusters of GPUs, distributes training jobs.', riskLevel: 'high', canOnboard: false, workstation: 'data_ml', requiresApproval: true },
  { key: 'mlops_engineer', name: 'AI Operations (MLOps) Engineer', category: 'data_ml', description: 'Validates model training pipelines, checks runtime latency.', riskLevel: 'high', canOnboard: false, workstation: 'data_ml', requiresApproval: true },
  { key: 'ai_trainer', name: 'AI Trainer', category: 'data_ml', description: 'Annotates text datasets, corrects model transcripts.', riskLevel: 'low', canOnboard: false, workstation: 'data_ml', requiresApproval: false },
  { key: 'dataset_curator', name: 'Dataset Curator', category: 'data_ml', description: 'Identifies bias, formats datasets, loads training data.', riskLevel: 'medium', canOnboard: false, workstation: 'data_ml', requiresApproval: false },
  { key: 'data_labeling_manager', name: 'Data Labeling Manager', category: 'data_ml', description: 'Schedules labeling queues, monitors labeling precision.', riskLevel: 'low', canOnboard: false, workstation: 'data_ml', requiresApproval: false },
  { key: 'synthetic_data_engineer', name: 'Synthetic Data Engineer', category: 'data_ml', description: 'Builds synthetic datasets using stable diffusion and Claude.', riskLevel: 'medium', canOnboard: false, workstation: 'data_ml', requiresApproval: false },
  { key: 'model_validation_engineer', name: 'Model Validation Engineer', category: 'data_ml', description: 'A/B testing configuration, model registration audits.', riskLevel: 'high', canOnboard: false, workstation: 'data_ml', requiresApproval: true },

  // Data Platform
  { key: 'data_platform_director', name: 'Data Platform Director', category: 'data_ml', description: 'Big data strategy, data lake governance checks.', riskLevel: 'high', canOnboard: false, workstation: 'data_ml', requiresApproval: true },
  { key: 'data_architect', name: 'Data Architect', category: 'data_ml', description: 'Data structures design, schema registry mappings.', riskLevel: 'high', canOnboard: false, workstation: 'data_ml', requiresApproval: false },
  { key: 'data_engineer', name: 'Data Engineer', category: 'data_ml', description: 'Manages data pipelines, dataset versioning, and Kafka streaming architecture.', riskLevel: 'medium', canOnboard: false, workstation: 'data_ml', requiresApproval: false },
  { key: 'data_scientist', name: 'Data Scientist', category: 'data_ml', description: 'Creates data pipelines, analyzes tenant statistics, and runs evaluation jobs.', riskLevel: 'medium', canOnboard: false, workstation: 'data_ml', requiresApproval: false },
  { key: 'data_analyst', name: 'Data Analyst', category: 'data_ml', description: 'Generates BI dashboards, cost analytics, revenue figures.', riskLevel: 'low', canOnboard: false, workstation: 'data_ml', requiresApproval: false },
  { key: 'bi_analyst', name: 'Business Intelligence Analyst', category: 'data_ml', description: 'Designs tenant telemetry reports.', riskLevel: 'low', canOnboard: false, workstation: 'data_ml', requiresApproval: false },
  { key: 'bi_developer', name: 'BI Developer', category: 'data_ml', description: 'Maintains metrics definitions, queries SQL engines.', riskLevel: 'low', canOnboard: false, workstation: 'data_ml', requiresApproval: false },
  { key: 'analytics_engineer', name: 'Analytics Engineer', category: 'data_ml', description: 'Prepares data aggregates, designs dbt models.', riskLevel: 'medium', canOnboard: false, workstation: 'data_ml', requiresApproval: false },
  { key: 'data_governance_manager', name: 'Data Governance Manager', category: 'data_ml', description: 'GDPR access control, personal details masking policy.', riskLevel: 'high', canOnboard: false, workstation: 'data_ml', requiresApproval: true },
  { key: 'data_steward', name: 'Data Steward', category: 'data_ml', description: 'Maintains catalog definitions, checks schemas.', riskLevel: 'medium', canOnboard: false, workstation: 'data_ml', requiresApproval: false },
  { key: 'data_quality_analyst', name: 'Data Quality Analyst', category: 'data_ml', description: 'Validates constraints, checks data lineage logs.', riskLevel: 'low', canOnboard: false, workstation: 'data_ml', requiresApproval: false },
  { key: 'data_privacy_officer', name: 'Data Privacy Officer', category: 'data_ml', description: 'Ensures compliance with KCDPA and GDPR policies.', riskLevel: 'high', canOnboard: false, workstation: 'data_ml', requiresApproval: true },
  { key: 'etl_engineer', name: 'ETL Engineer', category: 'data_ml', description: 'Builds batch ingest pipelines, runs airflow tasks.', riskLevel: 'medium', canOnboard: false, workstation: 'data_ml', requiresApproval: false },
  { key: 'streaming_engineer', name: 'Streaming Engineer', category: 'data_ml', description: 'Kafka topic setup, event stream state aggregation.', riskLevel: 'medium', canOnboard: false, workstation: 'data_ml', requiresApproval: false },
  { key: 'feature_store_engineer', name: 'Feature Store Engineer', category: 'data_ml', description: 'Maintains feature definitions for realtime ML lookups.', riskLevel: 'medium', canOnboard: false, workstation: 'data_ml', requiresApproval: false },

  // Product
  { key: 'product_director', name: 'Product Director', category: 'product_business', description: 'Ensures feature execution, validates customer metrics.', riskLevel: 'high', canOnboard: false, workstation: 'org_admin', requiresApproval: true },
  { key: 'senior_pm', name: 'Senior Product Manager', category: 'product_business', description: 'Coordinates feature flags, customer cohorts setup.', riskLevel: 'medium', canOnboard: false, workstation: 'org_admin', requiresApproval: false },
  { key: 'product_manager', name: 'Product Manager', category: 'product_business', description: 'Monages tenant analytics, feature flags, and marketplace integrations.', riskLevel: 'medium', canOnboard: false, workstation: 'org_admin', requiresApproval: false },
  { key: 'associate_pm', name: 'Associate Product Manager', category: 'product_business', description: 'Monitors analytics dashboards, writes changelogs.', riskLevel: 'low', canOnboard: false, workstation: 'org_admin', requiresApproval: false },
  { key: 'product_analyst', name: 'Product Analyst', category: 'product_business', description: 'Tracks user churn and feature usage statistics.', riskLevel: 'low', canOnboard: false, workstation: 'org_admin', requiresApproval: false },
  { key: 'product_ops_manager', name: 'Product Operations Manager', category: 'product_business', description: 'Synchronizes product releases and support guides.', riskLevel: 'medium', canOnboard: false, workstation: 'org_admin', requiresApproval: false },
  { key: 'ux_researcher', name: 'UX Researcher', category: 'product_business', description: 'Reviews customer feedback logs and user flow metrics.', riskLevel: 'low', canOnboard: false, workstation: 'org_admin', requiresApproval: false },
  { key: 'ux_designer', name: 'UX Designer', category: 'product_business', description: 'Creates prototypes, refines dashboard UX models.', riskLevel: 'low', canOnboard: false, workstation: 'org_admin', requiresApproval: false },
  { key: 'ui_designer', name: 'UI Designer', category: 'product_business', description: 'Applies design system layouts, checks colors contrast.', riskLevel: 'low', canOnboard: false, workstation: 'org_admin', requiresApproval: false },
  { key: 'interaction_designer', name: 'Interaction Designer', category: 'product_business', description: 'Configures micro-animations and slide transitions.', riskLevel: 'low', canOnboard: false, workstation: 'org_admin', requiresApproval: false },
  { key: 'design_system_engineer', name: 'Design System Engineer', category: 'product_business', description: 'Designs common frontend component libraries.', riskLevel: 'low', canOnboard: false, workstation: 'org_admin', requiresApproval: false },

  // Finance
  { key: 'finance_director', name: 'Finance Director', category: 'finance', description: 'Capital adequacy calculations validation, cfo reporting.', riskLevel: 'high', canOnboard: false, workstation: 'finance', requiresApproval: true },
  { key: 'finance_manager', name: 'Finance Manager', category: 'finance', description: 'GL reconciliation monitoring, budget limits checks.', riskLevel: 'high', canOnboard: false, workstation: 'finance', requiresApproval: true },
  { key: 'financial_controller', name: 'Financial Controller', category: 'finance', description: 'Approves GL reconciliations, processes taxes payouts.', riskLevel: 'high', canOnboard: false, workstation: 'finance', requiresApproval: true },
  { key: 'accountant', name: 'Accountant', category: 'finance', description: 'Creates journals, reconciles invoices with bank statements.', riskLevel: 'medium', canOnboard: false, workstation: 'finance', requiresApproval: false },
  { key: 'management_accountant', name: 'Management Accountant', category: 'finance', description: 'Prepares department cost budgets and reports.', riskLevel: 'medium', canOnboard: false, workstation: 'finance', requiresApproval: false },
  { key: 'treasury_manager', name: 'Treasury Manager', category: 'finance', description: 'Manages liquid funds, Equity Jenga balance matching.', riskLevel: 'critical', canOnboard: false, workstation: 'finance', requiresApproval: true },
  { key: 'financial_analyst', name: 'Financial Analyst', category: 'finance', description: 'Performs fee metrics analysis, models MRR forecast.', riskLevel: 'low', canOnboard: false, workstation: 'finance', requiresApproval: false },
  { key: 'budget_analyst', name: 'Budget Analyst', category: 'finance', description: 'Configures monthly spending bounds per tenant.', riskLevel: 'medium', canOnboard: false, workstation: 'finance', requiresApproval: false },
  { key: 'payroll_officer', name: 'Payroll Officer', category: 'finance', description: 'Processes staff salaries, computes PAYE/NSSF/NHIF.', riskLevel: 'high', canOnboard: false, workstation: 'finance', requiresApproval: true },
  { key: 'billing_admin', name: 'Billing Administrator', category: 'finance', description: 'Manages payments, invoices, subscription tiers, and financial integrations.', riskLevel: 'medium', canOnboard: false, workstation: 'finance', requiresApproval: false },
  { key: 'revenue_analyst', name: 'Revenue Analyst', category: 'finance', description: 'Monitors SaaS subscription expansion rates.', riskLevel: 'low', canOnboard: false, workstation: 'finance', requiresApproval: false },
  { key: 'tax_specialist', name: 'Tax Specialist', category: 'finance', description: 'Calculates corporate tax, submits KRA returns.', riskLevel: 'medium', canOnboard: false, workstation: 'finance', requiresApproval: false },
  { key: 'procurement_officer', name: 'Procurement Officer', category: 'finance', description: 'Evaluates supplier lists, matches AP invoices.', riskLevel: 'medium', canOnboard: false, workstation: 'finance', requiresApproval: false },
  { key: 'procurement_manager', name: 'Procurement Manager', category: 'finance', description: 'Approves supplier contracts, audits AP aging.', riskLevel: 'high', canOnboard: false, workstation: 'finance', requiresApproval: true },

  // Markets
  { key: 'markets_director', name: 'Markets Director', category: 'finance', description: 'Investment strategies, market risk compliance.', riskLevel: 'high', canOnboard: false, workstation: 'finance', requiresApproval: true },
  { key: 'portfolio_manager', name: 'Portfolio Manager', category: 'finance', description: 'Asset allocation configs, treasury bond indices.', riskLevel: 'high', canOnboard: false, workstation: 'finance', requiresApproval: true },
  { key: 'quant_analyst', name: 'Quantitative Analyst', category: 'finance', description: 'Prepares pricing models, reviews market statistics.', riskLevel: 'medium', canOnboard: false, workstation: 'finance', requiresApproval: false },
  { key: 'quant_researcher', name: 'Quantitative Researcher', category: 'finance', description: 'Researches trading algorithms, models forex anomalies.', riskLevel: 'medium', canOnboard: false, workstation: 'finance', requiresApproval: false },
  { key: 'trading_strategist', name: 'Trading Strategist', category: 'finance', description: 'Automated trading bounds, broker API gates.', riskLevel: 'high', canOnboard: false, workstation: 'finance', requiresApproval: true },
  { key: 'risk_analyst', name: 'Risk Analyst', category: 'finance', description: 'Calculates VaR, stress tests treasury assets.', riskLevel: 'medium', canOnboard: false, workstation: 'finance', requiresApproval: false },
  { key: 'market_research_analyst', name: 'Market Research Analyst', category: 'finance', description: 'Monitors commodity lists and exchange data feeds.', riskLevel: 'low', canOnboard: false, workstation: 'finance', requiresApproval: false },
  { key: 'investment_analyst', name: 'Investment Analyst', category: 'finance', description: 'Performs company valuations, evaluates equity deals.', riskLevel: 'medium', canOnboard: false, workstation: 'finance', requiresApproval: false },
  { key: 'portfolio_analyst', name: 'Portfolio Analyst', category: 'finance', description: 'Performance attribution reports, treasury dashboards.', riskLevel: 'medium', canOnboard: false, workstation: 'finance', requiresApproval: false },
  { key: 'financial_economist', name: 'Financial Economist', category: 'finance', description: 'Monitors macro indices, CBK policy shifts.', riskLevel: 'low', canOnboard: false, workstation: 'finance', requiresApproval: false },

  // Legal
  { key: 'general_counsel', name: 'General Counsel', category: 'security_governance', description: 'Advises board, coordinates external litigation teams.', riskLevel: 'high', canOnboard: false, workstation: 'compliance', requiresApproval: true },
  { key: 'legal_counsel', name: 'Legal Counsel', category: 'security_governance', description: 'Drafts licensing templates, manages NDAs.', riskLevel: 'medium', canOnboard: false, workstation: 'compliance', requiresApproval: false },
  { key: 'corporate_lawyer', name: 'Corporate Lawyer', category: 'security_governance', description: 'Coordinates board filings, company registry checks.', riskLevel: 'medium', canOnboard: false, workstation: 'compliance', requiresApproval: false },
  { key: 'contracts_manager', name: 'Contracts Manager', category: 'security_governance', description: 'Validates supplier SLAs, records contract histories.', riskLevel: 'medium', canOnboard: false, workstation: 'compliance', requiresApproval: false },
  { key: 'legal_ops_manager', name: 'Legal Operations Manager', category: 'security_governance', description: 'Optimizes legal workflows, coordinates records.', riskLevel: 'medium', canOnboard: false, workstation: 'compliance', requiresApproval: false },
  { key: 'legal_researcher', name: 'Legal Researcher', category: 'security_governance', description: 'Searches case history databases, preps case briefs.', riskLevel: 'low', canOnboard: false, workstation: 'compliance', requiresApproval: false },
  { key: 'regulatory_specialist', name: 'Regulatory Specialist', category: 'security_governance', description: 'Ensures compliance with CBK and KRA guidelines.', riskLevel: 'medium', canOnboard: false, workstation: 'compliance', requiresApproval: false },

  // Compliance & Risk
  { key: 'compliance_director', name: 'Compliance Director', category: 'security_governance', description: 'Global compliance strategies, regulatory relationship.', riskLevel: 'high', canOnboard: false, workstation: 'compliance', requiresApproval: true },
  { key: 'compliance_manager', name: 'Compliance Manager', category: 'security_governance', description: 'Coordinates compliance check audits, data exports.', riskLevel: 'medium', canOnboard: false, workstation: 'compliance', requiresApproval: false },
  { key: 'compliance_officer', name: 'Compliance Officer', category: 'security_governance', description: 'Oversees legal holds, data retention, consent logs, and regulatory export vaults.', riskLevel: 'medium', canOnboard: false, workstation: 'compliance', requiresApproval: false },
  { key: 'aml_analyst', name: 'AML Analyst', category: 'security_governance', description: 'Monitors suspicious transactions list, files STRs.', riskLevel: 'medium', canOnboard: false, workstation: 'compliance', requiresApproval: false },
  { key: 'kyc_analyst', name: 'KYC Analyst', category: 'security_governance', description: 'Validates customer passport scans, checks sanctions lists.', riskLevel: 'low', canOnboard: false, workstation: 'compliance', requiresApproval: false },
  { key: 'kyb_analyst', name: 'KYB Analyst', category: 'security_governance', description: 'Verifies company registration details and CR12 docs.', riskLevel: 'low', canOnboard: false, workstation: 'compliance', requiresApproval: false },
  { key: 'fraud_analyst', name: 'Fraud Analyst', category: 'security_governance', description: 'Monitors chargebacks, builds fraud models.', riskLevel: 'medium', canOnboard: false, workstation: 'compliance', requiresApproval: false },
  { key: 'fraud_investigator', name: 'Fraud Investigator', category: 'security_governance', description: 'Investigates accounts takeovers, reviews session logs.', riskLevel: 'high', canOnboard: false, workstation: 'compliance', requiresApproval: true },
  { key: 'risk_manager', name: 'Risk Manager', category: 'security_governance', description: 'Assesses operational risks, designs recovery protocols.', riskLevel: 'high', canOnboard: false, workstation: 'compliance', requiresApproval: true },
  { key: 'enterprise_risk_analyst', name: 'Enterprise Risk Analyst', category: 'security_governance', description: 'Stress-tests strategic forecasts and solvency.', riskLevel: 'medium', canOnboard: false, workstation: 'compliance', requiresApproval: false },
  { key: 'internal_auditor', name: 'Internal Auditor', category: 'security_governance', description: 'Performs independent checks of operational balances.', riskLevel: 'high', canOnboard: false, workstation: 'compliance', requiresApproval: true },
  { key: 'external_audit_coordinator', name: 'External Audit Coordinator', category: 'security_governance', description: 'Coordinates access for external regulators.', riskLevel: 'medium', canOnboard: false, workstation: 'compliance', requiresApproval: false },
  { key: 'governance_officer', name: 'Governance Officer', category: 'security_governance', description: 'Maintains policy registry, tracks board approvals.', riskLevel: 'medium', canOnboard: false, workstation: 'compliance', requiresApproval: false },

  // Security
  { key: 'security_director', name: 'Security Director', category: 'security_governance', description: 'Directs physical and cyber security teams.', riskLevel: 'high', canOnboard: false, workstation: 'security', requiresApproval: true },
  { key: 'security_architect', name: 'Security Architect', category: 'security_governance', description: 'Designs network boundaries, IAM configurations.', riskLevel: 'high', canOnboard: false, workstation: 'security', requiresApproval: true },
  { key: 'security_engineer', name: 'Security Engineer', category: 'security_governance', description: 'Configures vulnerability scans, enforces PKI policies.', riskLevel: 'high', canOnboard: false, workstation: 'security', requiresApproval: true },
  { key: 'security_analyst', name: 'Security Analyst', category: 'security_governance', description: 'Monitors alerts, checks suspicious logins.', riskLevel: 'medium', canOnboard: false, workstation: 'security', requiresApproval: false },
  { key: 'soc_analyst', name: 'SOC Analyst', category: 'security_governance', description: 'Triage security events logs, triggers playbooks.', riskLevel: 'medium', canOnboard: false, workstation: 'security', requiresApproval: false },
  { key: 'incident_response_lead', name: 'Incident Response Lead', category: 'security_governance', description: 'Manages critical security breaches, seals data leakage.', riskLevel: 'high', canOnboard: false, workstation: 'security', requiresApproval: true },
  { key: 'threat_intel_analyst', name: 'Threat Intel Analyst', category: 'security_governance', description: 'Tracks exploit indicators, updates IP watchlists.', riskLevel: 'medium', canOnboard: false, workstation: 'security', requiresApproval: false },
  { key: 'pentester', name: 'Penetration Tester', category: 'security_governance', description: 'Runs red team campaigns, audits OWASP exposures.', riskLevel: 'high', canOnboard: false, workstation: 'security', requiresApproval: true },
  { key: 'vulnerability_analyst', name: 'Vulnerability Analyst', category: 'security_governance', description: 'Reviews code dependency scans, registers CVEs.', riskLevel: 'medium', canOnboard: false, workstation: 'security', requiresApproval: false },
  { key: 'identity_administrator', name: 'Identity Administrator', category: 'security_governance', description: 'Manages user lifecycle and directory sync.', riskLevel: 'medium', canOnboard: false, workstation: 'security', requiresApproval: false },
  { key: 'iam_engineer', name: 'IAM Engineer', category: 'security_governance', description: 'Configures role hierarchies, audits policy grants.', riskLevel: 'high', canOnboard: false, workstation: 'security', requiresApproval: true },
  { key: 'pki_administrator', name: 'PKI Administrator', category: 'security_governance', description: 'Issues root certificates, manages KMS keys.', riskLevel: 'high', canOnboard: false, workstation: 'security', requiresApproval: true },

  // Infrastructure & Operations
  { key: 'operations_director', name: 'Operations Director', category: 'engineering', description: 'Operational service agreements governance.', riskLevel: 'high', canOnboard: false, workstation: 'operations', requiresApproval: true },
  { key: 'operations_manager', name: 'Operations Manager', category: 'engineering', description: 'Coordinates incident manager queue and updates.', riskLevel: 'medium', canOnboard: false, workstation: 'operations', requiresApproval: false },
  { key: 'infrastructure_manager', name: 'Infrastructure Manager', category: 'engineering', description: 'Optimizes resources, plans cluster scaling.', riskLevel: 'high', canOnboard: false, workstation: 'cto', requiresApproval: true },
  { key: 'sysadmin', name: 'Systems Administrator', category: 'engineering', description: 'Checks server configurations, configures system packages.', riskLevel: 'medium', canOnboard: false, workstation: 'engineering', requiresApproval: false },
  { key: 'network_engineer', name: 'Network Engineer', category: 'engineering', description: 'Configures VPN paths, routing tables, and DNS lists.', riskLevel: 'medium', canOnboard: false, workstation: 'engineering', requiresApproval: false },
  { key: 'storage_engineer', name: 'Storage Engineer', category: 'engineering', description: 'Optimizes block storage sizes and object cache bounds.', riskLevel: 'medium', canOnboard: false, workstation: 'engineering', requiresApproval: false },
  { key: 'backup_admin', name: 'Backup Administrator', category: 'engineering', description: 'Configures system backup cron, stress tests recovery.', riskLevel: 'high', canOnboard: false, workstation: 'cto', requiresApproval: true },
  { key: 'monitoring_engineer', name: 'Monitoring Engineer', category: 'engineering', description: 'Maintains Prometheus dashboards, manages alerts rules.', riskLevel: 'medium', canOnboard: false, workstation: 'engineering', requiresApproval: false },
  { key: 'capacity_planner', name: 'Capacity Planner', category: 'engineering', description: 'Analyzes usage metrics, projects infrastructure costs.', riskLevel: 'low', canOnboard: false, workstation: 'engineering', requiresApproval: false },
  { key: 'incident_manager', name: 'Incident Manager', category: 'engineering', description: 'Coordinates incident bridges, updates changelogs.', riskLevel: 'medium', canOnboard: false, workstation: 'operations', requiresApproval: false },
  { key: 'service_delivery_manager', name: 'Service Delivery Manager', category: 'engineering', description: 'Monitors uptime SLAs, publishes system notices.', riskLevel: 'low', canOnboard: false, workstation: 'operations', requiresApproval: false },

  // Research
  { key: 'research_director', name: 'Research Director', category: 'product_business', description: 'Oversees research teams, evaluates new agent swarms.', riskLevel: 'medium', canOnboard: false, workstation: 'org_admin', requiresApproval: false },
  { key: 'research_scientist', name: 'Research Scientist', category: 'product_business', description: 'Researches autonomous learning methods.', riskLevel: 'low', canOnboard: false, workstation: 'org_admin', requiresApproval: false },
  { key: 'financial_researcher', name: 'Financial Researcher', category: 'finance', description: 'Models macro indicators, writes market reports.', riskLevel: 'low', canOnboard: false, workstation: 'finance', requiresApproval: false },
  { key: 'economic_researcher', name: 'Economic Researcher', category: 'finance', description: 'Studies financial policies impact on SACCO models.', riskLevel: 'low', canOnboard: false, workstation: 'finance', requiresApproval: false },
  { key: 'market_researcher', name: 'Market Researcher', category: 'finance', description: 'Monitors regional financial markets indices.', riskLevel: 'low', canOnboard: false, workstation: 'finance', requiresApproval: false },
  { key: 'knowledge_engineer', name: 'Knowledge Engineer', category: 'product_business', description: 'Builds semantic links in wiki knowledge base.', riskLevel: 'low', canOnboard: false, workstation: 'org_admin', requiresApproval: false },
  { key: 'knowledge_curator', name: 'Knowledge Curator', category: 'product_business', description: 'Reviews articles draft, categorizes wiki posts.', riskLevel: 'low', canOnboard: false, workstation: 'org_admin', requiresApproval: false },

  // Customer Success
  { key: 'customer_success_director', name: 'Customer Success Director', category: 'customer_support', description: 'CS metrics tracking, SLA compliance coordination.', riskLevel: 'medium', canOnboard: false, workstation: 'support', requiresApproval: false },
  { key: 'customer_success_manager', name: 'Customer Success Manager', category: 'customer_support', description: 'Manages enterprise customer relationships.', riskLevel: 'low', canOnboard: false, workstation: 'support', requiresApproval: false },
  { key: 'customer_success_specialist', name: 'Customer Success Specialist', category: 'customer_support', description: 'Helps customers configure workflows templates.', riskLevel: 'low', canOnboard: false, workstation: 'support', requiresApproval: false },
  { key: 'customer_support_manager', name: 'Customer Support Manager', category: 'customer_support', description: 'Coordinates support agent queues and rosters.', riskLevel: 'medium', canOnboard: false, workstation: 'support', requiresApproval: false },
  { key: 'customer_support_engineer', name: 'Customer Support Engineer', category: 'customer_support', description: 'Resolves technical issues, reads API logs.', riskLevel: 'low', canOnboard: false, workstation: 'support', requiresApproval: false },
  { key: 'technical_support_engineer', name: 'Technical Support Engineer', category: 'customer_support', description: 'Troubleshoots database queries and API anomalies.', riskLevel: 'low', canOnboard: false, workstation: 'support', requiresApproval: false },
  { key: 'support_analyst', name: 'Support Analyst', category: 'customer_support', description: 'Calculates response latency and SLA deviations.', riskLevel: 'low', canOnboard: false, workstation: 'support', requiresApproval: false },
  { key: 'onboarding_specialist', name: 'Onboarding Specialist', category: 'customer_support', description: 'Trains customers on system setup, loads assets.', riskLevel: 'low', canOnboard: false, workstation: 'support', requiresApproval: false },
  { key: 'implementation_consultant', name: 'Implementation Consultant', category: 'customer_support', description: 'Builds tailored ERP integration flows.', riskLevel: 'low', canOnboard: false, workstation: 'support', requiresApproval: false },
  { key: 'solutions_consultant', name: 'Solutions Consultant', category: 'customer_support', description: 'Designs custom architecture solutions.', riskLevel: 'low', canOnboard: false, workstation: 'support', requiresApproval: false },

  // Sales
  { key: 'sales_director', name: 'Sales Director', category: 'product_business', description: 'Directs sales strategies, reviews revenue targets.', riskLevel: 'medium', canOnboard: false, workstation: 'org_admin', requiresApproval: false },
  { key: 'enterprise_ae', name: 'Enterprise Account Executive', category: 'product_business', description: 'Coordinates deals, updates enterprise quotes.', riskLevel: 'low', canOnboard: false, workstation: 'org_admin', requiresApproval: false },
  { key: 'account_manager', name: 'Account Manager', category: 'product_business', description: 'Coordinates expansions, renewals metrics.', riskLevel: 'low', canOnboard: false, workstation: 'org_admin', requiresApproval: false },
  { key: 'biz_dev_manager', name: 'Business Development Manager', category: 'product_business', description: 'Identifies new integrations partners.', riskLevel: 'low', canOnboard: false, workstation: 'org_admin', requiresApproval: false },
  { key: 'partnerships_manager', name: 'Partnerships Manager', category: 'product_business', description: 'Coordinates channel partners integrations.', riskLevel: 'low', canOnboard: false, workstation: 'org_admin', requiresApproval: false },
  { key: 'solutions_engineer', name: 'Solutions Engineer', category: 'product_business', description: 'Presents technical demos, designs system trials.', riskLevel: 'low', canOnboard: false, workstation: 'org_admin', requiresApproval: false },
  { key: 'sales_ops_analyst', name: 'Sales Operations Analyst', category: 'product_business', description: 'Tracks pipelines conversions and growth velocity.', riskLevel: 'low', canOnboard: false, workstation: 'org_admin', requiresApproval: false },

  // Marketing
  { key: 'marketing_director', name: 'Marketing Director', category: 'product_business', description: 'Marketing budgets coordination, growth campaigns.', riskLevel: 'medium', canOnboard: false, workstation: 'org_admin', requiresApproval: false },
  { key: 'product_marketing_manager', name: 'Product Marketing Manager', category: 'product_business', description: 'Prepares features launches, writes case studies.', riskLevel: 'low', canOnboard: false, workstation: 'org_admin', requiresApproval: false },
  { key: 'growth_marketing_manager', name: 'Growth Marketing Manager', category: 'product_business', description: 'Optimizes acquisition funnel, runs target ads.', riskLevel: 'low', canOnboard: false, workstation: 'org_admin', requiresApproval: false },
  { key: 'digital_marketing_specialist', name: 'Digital Marketing Specialist', category: 'product_business', description: 'Manages social communications and target ads.', riskLevel: 'low', canOnboard: false, workstation: 'org_admin', requiresApproval: false },
  { key: 'brand_manager', name: 'Brand Manager', category: 'product_business', description: 'Maintains branding guideline, verifies layouts.', riskLevel: 'low', canOnboard: false, workstation: 'org_admin', requiresApproval: false },
  { key: 'community_manager', name: 'Community Manager', category: 'product_business', description: 'Interacts with community forums, logs issues.', riskLevel: 'low', canOnboard: false, workstation: 'org_admin', requiresApproval: false },
  { key: 'content_strategist', name: 'Content Strategist', category: 'product_business', description: 'Manages blog publications, updates guides.', riskLevel: 'low', canOnboard: false, workstation: 'org_admin', requiresApproval: false },
  { key: 'seo_specialist', name: 'SEO Specialist', category: 'product_business', description: 'Optimizes content for indexing and query speed.', riskLevel: 'low', canOnboard: false, workstation: 'org_admin', requiresApproval: false },

  // Human Resources
  { key: 'hr_director', name: 'HR Director', category: 'hr', description: 'Organizes people policies, reviews salary bands.', riskLevel: 'high', canOnboard: true, workstation: 'hr', requiresApproval: true },
  { key: 'hr_manager', name: 'HR Manager', category: 'hr', description: 'Onboards standard users, manages the company directory, and processes standard access requests.', riskLevel: 'medium', canOnboard: true, workstation: 'hr', requiresApproval: false },
  { key: 'hr_bp', name: 'HR Business Partner', category: 'hr', description: 'Coordinates performance assessments per department.', riskLevel: 'medium', canOnboard: true, workstation: 'hr', requiresApproval: false },
  { key: 'recruiter', name: 'Recruiter', category: 'hr', description: 'Finds candidate profiles, schedules interviews.', riskLevel: 'low', canOnboard: false, workstation: 'hr', requiresApproval: false },
  { key: 'talent_acquisition', name: 'Talent Acquisition Specialist', category: 'hr', description: 'Builds pipeline pipelines, tracks hiring goals.', riskLevel: 'low', canOnboard: false, workstation: 'hr', requiresApproval: false },
  { key: 'ld_manager', name: 'Learning & Development Manager', category: 'hr', description: 'Configures team trainings courses and evaluations.', riskLevel: 'low', canOnboard: false, workstation: 'hr', requiresApproval: false },
  { key: 'comp_benefits_specialist', name: 'Compensation Specialist', category: 'hr', description: 'Maintains compensation bands, audits payroll limits.', riskLevel: 'medium', canOnboard: false, workstation: 'hr', requiresApproval: false },
  { key: 'people_ops_specialist', name: 'People Operations Specialist', category: 'hr', description: 'Configures onboarding forms, coordinates records.', riskLevel: 'low', canOnboard: false, workstation: 'hr', requiresApproval: false },

  // Administration
  { key: 'office_admin', name: 'Office Administrator', category: 'hr', description: 'Manages facilities logs, records supplies inventories.', riskLevel: 'low', canOnboard: false, workstation: 'hr', requiresApproval: false },
  { key: 'facilities_manager', name: 'Facilities Manager', category: 'hr', description: 'Oversight of offices layouts and physical security.', riskLevel: 'low', canOnboard: false, workstation: 'hr', requiresApproval: false },
  { key: 'asset_manager', name: 'Asset Manager', category: 'hr', description: 'Tracks hardware distributions, registers serials.', riskLevel: 'low', canOnboard: false, workstation: 'hr', requiresApproval: false },
  { key: 'records_manager', name: 'Records Manager', category: 'hr', description: 'Archives paper files, ensures legal storage.', riskLevel: 'low', canOnboard: false, workstation: 'hr', requiresApproval: false },
  { key: 'exec_receptionist', name: 'Executive Receptionist', category: 'hr', description: 'Routes calls, registers office visitors.', riskLevel: 'low', canOnboard: false, workstation: 'hr', requiresApproval: false },

  // Platform Administration
  { key: 'platform_admin', name: 'Platform Administrator', category: 'security_governance', description: 'Manages platform cluster configs, checks nodes.', riskLevel: 'high', canOnboard: false, workstation: 'superadmin', requiresApproval: true },
  { key: 'tenant_admin', name: 'Tenant Administrator', category: 'security_governance', description: 'Configures tenants parameters, reviews subscriptions.', riskLevel: 'high', canOnboard: false, workstation: 'superadmin', requiresApproval: true },
  { key: 'workspace_admin', name: 'Workspace Administrator', category: 'security_governance', description: 'Edits workspace layouts policies.', riskLevel: 'medium', canOnboard: false, workstation: 'superadmin', requiresApproval: false },
  { key: 'org_admin_platform', name: 'Organization Administrator (Platform)', category: 'security_governance', description: 'Edits organization boundaries and groups mappings.', riskLevel: 'medium', canOnboard: false, workstation: 'superadmin', requiresApproval: false },
  { key: 'license_admin', name: 'License Administrator', category: 'security_governance', description: 'Issues license keys, verifies subscription validation.', riskLevel: 'medium', canOnboard: false, workstation: 'superadmin', requiresApproval: false },
  { key: 'config_admin', name: 'Configuration Administrator', category: 'security_governance', description: 'Modifies system parameters, edits database limits.', riskLevel: 'high', canOnboard: false, workstation: 'superadmin', requiresApproval: true },
  { key: 'feature_flag_admin', name: 'Feature Flag Administrator', category: 'security_governance', description: 'Overrides feature flags configs.', riskLevel: 'medium', canOnboard: false, workstation: 'superadmin', requiresApproval: false },
  { key: 'deployment_admin', name: 'Deployment Administrator', category: 'security_governance', description: 'Triggers system deployments pipelines.', riskLevel: 'high', canOnboard: false, workstation: 'superadmin', requiresApproval: true },
  { key: 'env_admin', name: 'Environment Administrator', category: 'security_governance', description: 'Configures env parameters and VPC maps.', riskLevel: 'high', canOnboard: false, workstation: 'superadmin', requiresApproval: true },
  { key: 'audit_admin', name: 'Audit Administrator', category: 'security_governance', description: 'Reviews system-wide audit chain registers.', riskLevel: 'medium', canOnboard: false, workstation: 'superadmin', requiresApproval: false }
];

export const getRolesByCategory = (category: string) => {
  return ROLES.filter(r => r.category === category);
};

export const getRoleByKey = (key: string): Role | undefined => {
  return ROLES.find(r => r.key === key);
};

export const ONBOARDING_ROLES = ROLES.filter(r => r.canOnboard).map(r => r.key);
