# Senti Control Center Canonical Architecture Specification

This document serves as the canonical architectural reference and model catalog for the **Senti Control Center** platform.

---

## 1. Executive Summary

- **Philosophy:** Senti operates a single internal operational interface personalized dynamically per identity. There are no separate admin apps. All distinct back-office dashboards (e.g. CTO, CFO, CEO) are represented as **Workspace Templates** loaded into the Senti Control Center shell.
- **SuperAdmin:** SuperAdmin is a privileged overlay template granting complete access capabilities, not a separate application.
- **Decoupled Architecture:** The system fully separates **Roles** (Identity & Titles) from **Templates** (Layout & Assets), resolving permissions dynamically via the **Workspace Engine** startup sequence.

---

## 2. Core Architectural Abstractions

```text
Identity (User)
  └── Department (Organizational boundary owning templates & assets)
        └── Template (Workspace configuration schema)
              └── Module Layer (Feature bundles exposed by templates)
                    └── Capability (Specific action allowed)
                          └── UI Element / Access Gate (Personalized surface)
```

1. **Department:** Organizational division owning templates, agents, widgets, navigation, KPIs, workflows, and policies.
2. **Template:** A workspace configuration schema defining how a workstation is assembled.
3. **Module:** Feature bundles (e.g., Infrastructure, AI Lab) exposed by templates.
4. **Capability:** Granular transactional permissions mapping to gates.
5. **Role:** Identity tags assigned to users which resolve to default templates.

---

## 3. Workspace Lifecycle (Startup Sequence)

When an employee logs into the Senti Control Center, the interface is hydrated via the following execution sequence:

```text
[Login]
  │
  ▼
[Identity Resolution]        (Reads active session parameters)
  │
  ▼
[Department Resolution]      (Resolves employee department assignment)
  │
  ▼
[Role Resolution]            (Resolves platform roles assigned to user)
  │
  ▼
[Template Resolution]        (Loads default templates corresponding to roles)
  │
  ▼
[Inheritance Merge]          (Recursively traverses parent templates up to depth 5)
  │
  ▼
[Capability Resolution]      (Merges de-duplicated transaction-level capabilities)
  │
  ▼
[Navigation Build]           (Builds categories & filters sidebar paths)
  │
  ▼
[Widget Composition]         (Determines dashboard grid modules & priority boost)
  │
  ▼
[Command Index]              (Indexes commands palette fuzzy search parameters)
  │
  ▼
[Workspace Ready]            (Hydrates UI Shell layout and mounts views)
```

---

## 4. Cooperating Workspace Engines

1. **Workspace Composer:** Core orchestrator resolving roles, templates, and active incidents boosts.
2. **Template Engine:** Fetches template details and resolves linear/overlay parent-child inheritance trees.
3. **Permission Engine:** Manages authorization credentials and filters.
4. **Capability Engine:** Evaluates transaction actions and gates UI handles.
5. **Navigation Engine:** Resolves sidebar paths and de-duplicates items.
6. **Widget Engine:** Hydrates widgets layout parameters.
7. **Layout Engine:** Maps widgets into grid columns inside `Dashboard.tsx`.
8. **Command Engine:** Registers actions and keywords inside the Command Palette.
9. **Search Engine:** Integrates universal entity index lookups (Tenants, Employees, Decisions).
10. **Notification Engine:** Populates real-time system alerts and unread bell feeds.

---

## 5. Department Registry

| Department | Templates Owned | Resident Agents | Widgets Owned | KPIs Managed |
|:---|:---|:---|:---|:---|
| **Executive** | Executive, CEO, COO | `exec_ai_assistant` | `company_health`, `strategy_tasks` | MRR Growth, Solvency ratio |
| **Engineering** | Engineering | `engineer_agent` | `roadmap_widget`, `pipeline_widget` | Sprint velocity, PR approvals |
| **Infrastructure** | Infrastructure | `sre_agent` | `infra_widget`, `services_widget` | System Uptime, latency p95 |
| **AI Lab** | AI Lab | `ai_safety_agent` | `training_jobs_widget` | Model accuracy, training cost |
| **Data Platform** | Data Platform | `data_agent` | `queues_widget`, `data_lineage` | Clickpipe throughput, ETL lags |
| **Research** | Research | `research_agent` | `kb_widget` | Research articles view count |
| **Finance** | Finance | `finance_agent` | `expenses_widget`, `budget_widget` | Burn rate, budget variances |
| **Markets** | Markets | `quant_agent` | `markets_widget` | VaR risk, FX coverage |
| **Security** | Security | `security_agent` | `threats_widget`, `failed_logins` | Threat alarms, MFA rates |
| **Compliance** | Compliance | `compliance_agent` | `compliance_widget`, `audit_widget` | Consent rates, legal hold counts |
| **Legal** | Legal | `legal_agent` | `decision_log_widget` | SLA compliance, litigation risks |
| **Operations** | Operations | `ops_agent` | `incidents_widget`, `jobs_widget` | Incident MTTR, scheduled job stats |
| **Product** | Product | `product_agent` | `feature_progress_widget` | Cohort retention, flag toggles |
| **Design** | Design | `design_agent` | `feedback_widget` | Design system adoption rates |
| **Customer Success** | Customer Success | `cs_agent` | `sla_widget` | CSAT, SLA compliance rates |
| **Support** | Support | `support_agent` | `tickets_widget`, `kb_widget` | Ticket resolution MTTR |
| **Sales** | Sales | `sales_agent` | `sales_pipeline_widget` | Quota conversion rates |
| **Marketing** | Marketing | `marketing_agent` | `campaigns_widget` | CTR, CAC, marketing spend |
| **HR** | HR | `hr_agent` | `team_widget` | Employee onboarding count |
| **Developer Relations** | DevRel | `devrel_agent` | `api_usage_widget` | Developer portal active users |
| **Platform Admin** | Platform Admin | `admin_agent` | `access_requests_widget` | Access approval MTTR |

---

## 6. Template Inventory

### A. Default Template
- **Purpose:** Base workspace configuration providing common operational tasks.
- **Parent Template:** None.
- **Capabilities:** `read_logs`.
- **Navigation:** `operations.changelog`.
- **Widgets:** `my_day`, `tasks_widget`, `calendar_widget`.
- **Commands:** `/goto-my-day`, `/create-task`.
- **Resident Agents:** `ops_agent`.
- **KPIs:** Task completion rate.
- **Default Layout:** 1-column checklist layout.

### B. Executive Template
- **Purpose:** Strategic oversight workstation for Senti leadership.
- **Parent Template:** `default`.
- **Capabilities:** `view_financial_reports`.
- **Navigation:** `company_memory`.
- **Widgets:** `company_health`, `exec_ai_assistant`.
- **Commands:** `/search-decision-log`.
- **Resident Agents:** `exec_ai_assistant`.
- **KPIs:** Platform Uptime.
- **Default Layout:** 2-column scorecard layout.

### C. CEO Template
- **Purpose:** High-level corporate decisioning and financial approvals workstation.
- **Parent Template:** `executive`.
- **Capabilities:** `approve_budget`, `view_financial_reports`.
- **Navigation:** `analytics`, `approvals`.
- **Widgets:** `revenue_widget`, `growth_widget`, `customer_widget`, `risk_widget`, `strategy_tasks`.
- **Commands:** `/approve-budget`.
- **Resident Agents:** `exec_ai_assistant`.
- **KPIs:** Monthly Recurring Revenue (MRR), active tenants.
- **Default Layout:** 3-column financial scorecard layout.

### D. COO Template
- **Purpose:** Day-to-day operations and scheduled job monitor workspace.
- **Parent Template:** `executive`.
- **Capabilities:** `approve_budget`.
- **Navigation:** `operations`.
- **Widgets:** `incidents_widget`, `jobs_widget`.
- **Commands:** `/search-changelog`.
- **Resident Agents:** `ops_agent`.
- **KPIs:** Average incident resolution MTTR.
- **Default Layout:** 2-column list layout.

### E. Engineering Template
- **Purpose:** General software development execution tracking workstation.
- **Parent Template:** `default`.
- **Capabilities:** `view_system_health`.
- **Navigation:** `infrastructure`.
- **Widgets:** `infra_widget`, `roadmap_widget`.
- **Commands:** `/search-issues`.
- **Resident Agents:** `engineer_agent`.
- **KPIs:** Active pull requests count.
- **Default Layout:** 2-column task layout.

### F. Infrastructure Template
- **Purpose:** SRE, devops, and node registry scaling workstation.
- **Parent Template:** `engineering`.
- **Capabilities:** `deploy_services`, `restart_service`.
- **Navigation:** `infrastructure.service_health`, `infrastructure.nodes`, `infrastructure.kafka`, `infrastructure.database`.
- **Widgets:** `deployments_widget`, `services_widget`, `incidents_widget`.
- **Commands:** `/deploy`, `/restart-service`.
- **Resident Agents:** `sre_agent`.
- **KPIs:** System uptime percentage, p95 latency.
- **Default Layout:** 3-column system metrics grid layout.

### G. Finance Template
- **Purpose:** solvensy, invoicing, cost audit, and billing integrations workstation.
- **Parent Template:** `default`.
- **Capabilities:** `approve_budget`, `reconcile_gl`, `trigger_payouts`, `view_financial_reports`.
- **Navigation:** `analytics.cost`, `finance.payments`, `finance.erp`.
- **Widgets:** `revenue_widget`, `expenses_widget`, `budget_widget`, `cloud_cost_widget`, `payroll_widget`, `tax_widget`, `financial_reports_widget`.
- **Commands:** `/reconcile`, `/trigger-payout`.
- **Resident Agents:** `finance_agent`.
- **KPIs:** Solvency capital adequacy ratio (CAR).
- **Default Layout:** 3-column spreadsheet audit layout.

### H. Security Template
- **Purpose:** Security events monitoring, threat detection, and key rotation workstation.
- **Parent Template:** `default`.
- **Capabilities:** `view_secrets`, `delete_tenant`.
- **Navigation:** `security.rbac`, `security.events`, `security.sessions`, `security.key-rotation`, `security.audit-chain`.
- **Widgets:** `threats_widget`, `failed_logins`, `permission_changes_widget`, `audit_widget`, `risk_alerts_widget`.
- **Commands:** `/rotate-keys`, `/revoke-session`.
- **Resident Agents:** `security_agent`.
- **KPIs:** Active threats alerts, token rotation count.
- **Default Layout:** 3-column security monitor grid layout.

### I. Compliance Template
- **Purpose:** Legal holds, data retention limits, and regulator export workstation.
- **Parent Template:** `default`.
- **Capabilities:** `view_secrets`.
- **Navigation:** `compliance.dashboard`, `compliance.consent`, `compliance.legal-holds`, `compliance.retention`, `compliance.evidence`, `compliance.exports`.
- **Widgets:** `compliance_widget`, `audit_widget`.
- **Commands:** `/legal-hold-create`.
- **Resident Agents:** `compliance_agent`.
- **KPIs:** Data retention validation percentage.
- **Default Layout:** 2-column compliance logs audit layout.

### J. Legal Template
- **Purpose:** Decision logs signing and contracts audit workstation.
- **Parent Template:** `default`.
- **Capabilities:** `view_financial_reports`.
- **Navigation:** `company_memory`.
- **Widgets:** `decision_log_widget`.
- **Commands:** `/sign-decision`.
- **Resident Agents:** `legal_agent`.
- **KPIs:** Unsigned decision count.
- **Default Layout:** 2-column legal documents list layout.

### K. Operations Template
- **Purpose:** Operational scheduled jobs and incident bridges workstation.
- **Parent Template:** `default`.
- **Capabilities:** `restart_service`.
- **Navigation:** `operations.jobs`, `operations.incidents`, `operations.workflows`.
- **Widgets:** `incidents_widget`, `jobs_widget`.
- **Commands:** `/resolve-incident`.
- **Resident Agents:** `ops_agent`.
- **KPIs:** Scheduled jobs completion rate.
- **Default Layout:** 2-column live incident panel layout.

### L. Product Template
- **Purpose:** Feature flags toggling and tenant cohorts monitoring workstation.
- **Parent Template:** `default`.
- **Capabilities:** `approve_releases`.
- **Navigation:** `platform.flags`, `platform.marketplace`.
- **Widgets:** `feature_progress_widget`.
- **Commands:** `/toggle-flag`.
- **Resident Agents:** `product_agent`.
- **KPIs:** Active cohort counts.
- **Default Layout:** 2-column flags configuration layout.

### M. Design Template
- **Purpose:** Design feedback loops and layout audits workstation.
- **Parent Template:** `default`.
- **Capabilities:** None.
- **Navigation:** `platform.marketplace`.
- **Widgets:** `feedback_widget`.
- **Commands:** `/submit-feedback`.
- **Resident Agents:** `design_agent`.
- **KPIs:** UX satisfaction rating.
- **Default Layout:** 1-column feedback list.

### N. Customer Success Template
- **Purpose:** SLA monitors and enterprise tenant settings workstation.
- **Parent Template:** `default`.
- **Capabilities:** `approve_budget`.
- **Navigation:** `platform.tenants`, `platform.users`.
- **Widgets:** `sla_widget`.
- **Commands:** `/extend-sla`.
- **Resident Agents:** `cs_agent`.
- **KPIs:** SLA compliance percentage.
- **Default Layout:** 2-column SLA track panel.

### O. Support Template
- **Purpose:** Support tickets triage and customer history lookup workstation.
- **Parent Template:** `default`.
- **Capabilities:** None.
- **Navigation:** `platform.tenants`, `operations.notifications`.
- **Widgets:** `tickets_widget`, `kb_widget`.
- **Commands:** `/reply-ticket`.
- **Resident Agents:** `support_agent`.
- **KPIs:** First-response time MTTR.
- **Default Layout:** 2-column tickets dashboard.

### P. Sales Template
- **Purpose:** Enterprise pipeline tracking workstation.
- **Parent Template:** `default`.
- **Capabilities:** `view_financial_reports`.
- **Navigation:** `analytics.revenue`.
- **Widgets:** `sales_pipeline_widget`.
- **Commands:** `/create-lead`.
- **Resident Agents:** `sales_agent`.
- **KPIs:** Pipeline conversion rate.
- **Default Layout:** Kanban-style pipeline layout.

### Q. Marketing Template
- **Purpose:** Ad campaigns metric tracking workstation.
- **Parent Template:** `default`.
- **Capabilities:** None.
- **Navigation:** `analytics.usage`.
- **Widgets:** `campaigns_widget`.
- **Commands:** `/create-campaign`.
- **Resident Agents:** `marketing_agent`.
- **KPIs:** Click-through rate (CTR).
- **Default Layout:** 2-column charts layout.

### R. HR Template
- **Purpose:** User onboarding invitations and setup link generator workstation.
- **Parent Template:** `default`.
- **Capabilities:** `approve_releases`.
- **Navigation:** `team`, `operations.access`.
- **Widgets:** `team_widget`.
- **Commands:** `/onboard-member`.
- **Resident Agents:** `hr_agent`.
- **KPIs:** Time-to-onboard metric.
- **Default Layout:** 2-column personnel records directory layout.

### S. Developer Relations Template
- **Purpose:** Developer portal usage statistics and API key counts workstation.
- **Parent Template:** `default`.
- **Capabilities:** `view_system_health`.
- **Navigation:** `platform.marketplace`.
- **Widgets:** `api_usage_widget`.
- **Commands:** `/search-api-keys`.
- **Resident Agents:** `devrel_agent`.
- **KPIs:** Weekly active developers.
- **Default Layout:** 2-column API charts layout.

### T. Platform Administration Template
- **Purpose:** User access request approvals and RBAC profile overrides workstation.
- **Parent Template:** `default`.
- **Capabilities:** `approve_releases`, `delete_tenant`.
- **Navigation:** `security.rbac`, `operations.access`.
- **Widgets:** `access_requests_widget`.
- **Commands:** `/grant-role`.
- **Resident Agents:** `admin_agent`.
- **KPIs:** Pending approval queue size.
- **Default Layout:** 2-column access request audit checklist layout.

### U. AI Lab Template
- **Purpose:** AI model training scheduling and dataset evaluations workstation.
- **Parent Template:** `default`.
- **Capabilities:** `manage_swarms`, `create_model`, `run_training`.
- **Navigation:** `ml.models`, `ml.ab-testing`, `ml.training`, `ml.evaluation`.
- **Widgets:** `training_jobs_widget`.
- **Commands:** `/schedule-training`.
- **Resident Agents:** `ai_safety_agent`.
- **KPIs:** Active training accuracy score.
- **Default Layout:** 2-column model parameter configuration layout.

### V. Data Platform Template
- **Purpose:** Clickpipe ingestion pipelines and data lineage tracing workstation.
- **Parent Template:** `default`.
- **Capabilities:** `deploy_services`.
- **Navigation:** `infrastructure.kafka`, `infrastructure.database`.
- **Widgets:** `queues_widget`, `data_lineage`.
- **Commands:** `/search-pipeline-lags`.
- **Resident Agents:** `data_agent`.
- **KPIs:** Clickpipe data throughput bytes/sec.
- **Default Layout:** 2-column pipeline data flows map layout.

### W. Markets Template
- **Purpose:** FX volatility risk and Quant backtesting monitoring workstation.
- **Parent Template:** `default`.
- **Capabilities:** `view_financial_reports`.
- **Navigation:** `finance.markets`.
- **Widgets:** `markets_widget`.
- **Commands:** `/recalculate-var`.
- **Resident Agents:** `quant_agent`.
- **KPIs:** Quant backtest Sharpe ratio.
- **Default Layout:** 3-column realtime financial tickers layout.

### X. SuperAdmin Template (Privileged Overlay)
- **Purpose:** Complete global system governance and break-glass bypass workspace.
- **Parent Template:** `infrastructure`.
- **Capabilities:** `*` (All capabilities).
- **Navigation:** All sections.
- **Widgets:** All widgets.
- **Commands:** All commands.
- **Resident Agents:** All orchestrators.
- **KPIs:** General system health index.
- **Default Layout:** Master Mission Control grid layout.

---

## 7. Capability Taxonomy Registry

The Senti capability taxonomy operates under 11 core domains:

### A. Infrastructure
- `view_system_health`: Read server resource metrics.
- `deploy_services`: Deploy new microservice docker images.
- `restart_service`: Trigger container restarts.

### B. Finance
- `view_revenue`: Expose MRR and ARR cash balances.
- `approve_budget`: Grant authorization on expense limits.
- `trigger_payouts`: Route payment settlements via open banking transfer.
- `reconcile_gl`: Match transactions against bank ledger records.

### C. Security
- `view_secrets`: Unmask KMS encryption keys and keys.
- `revoke_sessions`: Forcibly terminate active employee JWT logs.
- `rotate_certificates`: Revoke and issue corporate SSL certificates.

### D. Identity
- `create_user`: Generate onboarding invitations.
- `revoke_user`: Disable login access flags.
- `modify_rbac`: Alter role mappings.

### E. AI
- `manage_swarms`: Deploy and configure resident AI swarm orchestrators.
- `create_model`: Register custom fine-tuned weights to registry.
- `run_training`: Allocate GPU cluster compute for training runs.

### F. Research
- `publish_article`: Publish runbooks and guidelines to Knowledge Hub.
- `edit_knowledge`: Edit existing Wiki articles.

### G. Markets
- `recalculate_var`: Run value-at-risk simulations.
- `modify_hedging`: Update treasury hedging bounds.

### H. Documents
- `extract_ocr`: Run layout parser and OCR translation engines.
- `verify_contracts`: Audit contract SLA clauses.

### I. Notifications
- `send_alert`: Dispatch push notification triggers to workspace.
- `create_announcement`: Broadcast global platform messages.

### J. Workflows
- `trigger_job`: Start background batch operations.
- `create_workflow`: Map sequence components for orchestrations.

### K. Administration
- `delete_tenant`: De-provision client organization accounts.
- `approve_releases`: Deploy configuration changes to production clusters.

---

## 8. Agent Ownership Model

Agents are owned by departments, registered in the registry, and exposed to templates for user sessions:

```text
Department (e.g. Finance owns treasury_agent)
    │
    ▼
Agent Registry (Central catalog loading TOML configs)
    │
    ▼
Department Swarm (Persistent running swarm instances)
    │
    ▼
Workspace Template (Exposes agent handles to UI sidebar)
    │
    ▼
User Session (Spawns Personal Workspace Agent hydration)
```

1. **Department:** Declares the agent specification in its department subdirectory config files.
2. **Registry:** Loads and caches the TOML specifications on process startup.
3. **Swarm:** Manages execution runtimes and active task queues.
4. **Workspace Template:** Maps the agent identifier as an available widget component key.
5. **User Session:** Hydrates the **Personal Workspace Agent** context to assist the employee.

---

## 9. Platform Modules

Senti Control Center organizes page routing into **Platform Modules** rather than loose individual pages:

1. **Infrastructure:** Cluster node monitors, service health logs, Kafka topics, database consoles.
2. **AI Lab:** Model catalogs, A/B validation, GPU training runs scheduling.
3. **Data Platform:** Clickpipe metrics, dbt pipelines, data lineage diagrams.
4. **Markets:** FX forex feeds, QUANT Sharpe models, VaR simulations.
5. **Documents:** OCR processing pipelines, contract SLA audit pages.
6. **Workflows:** Incident manager queues, scheduled cron jobs lists.
7. **Notifications:** System announcements creator, unread notifications bell feeds.
8. **Agents:** Central swarm dispatch, resident agent metrics.
9. **Swarms:** Multi-agent collaboration workspaces.
10. **Knowledge:** Knowledge Hub wiki directories, troubleshooting runbooks.
11. **Research:** Economic research reports, SACCO modeling.
12. **ERP:** Jenga bank statements, ERP sync logs.
13. **Finance:** Ledger matches, invoicing, AP aging charts.
14. **Security:** SOC events, sessions termination logs, PKI certificate rotations.
15. **Compliance:** Consent databases, retention periods, legal hold logs.
16. **Administration:** Tenant de-provisioning, RBAC configurations.

---

## 10. Personal Workspace Agent

The **Personal Workspace Agent** hydrates the personal homepage daily briefings view [MyDay.tsx](file:///c:/Users/LENOVO/Desktop/senti_v2/apps/web/control_center/src/pages/MyDay.tsx) using the following model:

```text
Personal Workspace Agent
   ├── Daily Checklist
   │     ├── Tasks (Open, Overdue from `work_tasks`)
   │     └── Calendar (Meetings schedule)
   ├── Notification Inbox
   │     ├── Approvals (Pending signatures from `work_inbox_items`)
   │     └── Messages (Internal notices)
   └── Recommendations Engine
         ├── Recommendations (AI suggestions based on activity)
         └── Learning (Corrections mapped from memory profiles)
```

1. **Tasks:** Reads from `work_tasks` database table.
2. **Calendar:** Fetches scheduled calendar items.
3. **Approvals:** Extracts action-required requests from `work_inbox_items` to present quick action buttons.
4. **Learning:** Gathers learned context rules from `personal_agent_memory` to personalize briefs.
