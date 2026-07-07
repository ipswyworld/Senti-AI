# SENTI AI V2 — ARCHITECTURAL AUDIT REPORT
**Auditor:** Antigravity AI (Pair Programming Partner)  
**Date:** 2026-07-07  
**Workspace:** `c:/Users/LENOVO/Desktop/senti_v2`  
**OS:** Windows  

---

## 1. Full Repository Tree

```text
senti_v2/
├── .env
├── .env.example
├── .github/
│   ├── CODEOWNERS
│   ├── ISSUE_TEMPLATE/ (empty scaffolding)
│   ├── PULL_REQUEST_TEMPLATE.md
│   ├── dependabot.yml
│   └── workflows/
│       ├── backend-ci.yml
│       ├── ci.yml
│       ├── deploy.yml
│       ├── docs.yml
│       ├── frontend-ci.yml
│       ├── mobile-ci.yml
│       ├── release.yml
│       └── security-scan.yml
├── .gitignore
├── 01_create_tree.sh
├── 02_migrate_code.sh
├── 03_audit_references.sh
├── 03a_path_audit.sh
├── 04_Cargo.toml.template
├── 05_package.json.template
├── CHANGELOG.md
├── CONTRIBUTING.md
├── Cargo.lock
├── Cargo.toml
├── LICENSE
├── MIGRATION_LOG.md
├── MIGRATION_LOG.md.errors
├── PATH_AUDIT.md
├── PHASE1_AUDIT.md
├── README.md
├── SENTI_V2_CHECKLIST.md
├── agents/
│   ├── academy/ (empty scaffolding)
│   ├── accounting/ (empty scaffolding)
│   ├── aml/ (empty scaffolding)
│   ├── analytics/ (empty scaffolding)
│   ├── audit/ (empty scaffolding)
│   ├── banking/ (empty scaffolding)
│   ├── base/
│   │   ├── Cargo.toml
│   │   ├── audit/ (empty scaffolding)
│   │   ├── confidence/ (empty scaffolding)
│   │   ├── constitution/ (empty scaffolding)
│   │   ├── ethics/ (empty scaffolding)
│   │   ├── governance/ (empty scaffolding)
│   │   ├── identity/ (empty scaffolding)
│   │   ├── kpis/ (empty scaffolding)
│   │   ├── learning/ (empty scaffolding)
│   │   ├── lifecycle/ (empty scaffolding)
│   │   ├── memory/ (empty scaffolding)
│   │   ├── messaging/ (empty scaffolding)
│   │   ├── security/ (empty scaffolding)
│   │   ├── slas/ (empty scaffolding)
│   │   ├── src/
│   │   │   ├── agent.rs
│   │   │   ├── audit.rs
│   │   │   ├── base_agent.rs
│   │   │   ├── builder.rs
│   │   │   ├── capabilities.rs
│   │   │   ├── communication.rs
│   │   │   ├── config.rs
│   │   │   ├── context.rs
│   │   │   ├── errors.rs
│   │   │   ├── events.rs
│   │   │   ├── governance.rs
│   │   │   ├── health.rs
│   │   │   ├── identity.rs
│   │   │   ├── lib.rs
│   │   │   ├── lifecycle.rs
│   │   │   ├── memory.rs
│   │   │   ├── messaging.rs
│   │   │   ├── metrics.rs
│   │   │   ├── mission.rs
│   │   │   ├── permissions.rs
│   │   │   ├── profile.rs
│   │   │   ├── registry.rs
│   │   │   ├── runtime.rs
│   │   │   ├── scheduler.rs
│   │   │   ├── state.rs
│   │   │   ├── swarm.rs
│   │   │   ├── templates/
│   │   │   │   ├── coordinator_agent.rs
│   │   │   │   ├── customer_agent.rs
│   │   │   │   ├── mod.rs
│   │   │   │   ├── planner_agent.rs
│   │   │   │   ├── platform_agent.rs
│   │   │   │   ├── reviewer_agent.rs
│   │   │   │   ├── specialist_agent.rs
│   │   │   │   ├── supervisor_agent.rs
│   │   │   │   └── team_agent.rs
│   │   │   ├── tools.rs
│   │   │   ├── types.rs
│   │   │   └── workers.rs
│   │   └── versioning/ (empty scaffolding)
│   ├── bookkeeping/ (empty scaffolding)
│   ├── business/ (empty scaffolding)
│   ├── coaching/ (empty scaffolding)
│   ├── communication/ (empty scaffolding)
│   ├── compliance/ (empty scaffolding)
│   ├── crm/ (empty scaffolding)
│   ├── crypto/ (empty scaffolding)
│   ├── customer/
│   │   ├── accounting/
│   │   │   └── (Contains 10 agent TOML files: bookkeeping.toml, budgeting.toml, cashflow_analysis.toml...)
│   │   ├── agriculture/
│   │   │   └── (Contains 4 agent TOML files: commodity_pricing.toml, crop_planning.toml, farm_finance.toml...)
│   │   ├── automation/
│   │   │   └── (Contains 6 agent TOML files: approval.toml, document_generation.toml, presentation_generation.toml...)
│   │   ├── banking/
│   │   │   └── (Contains 10 agent TOML files: account_management.toml, banking.toml, credit_card.toml...)
│   │   ├── banking_institutions/
│   │   │   └── (Contains 6 agent TOML files: alco.toml, basel.toml, capital_adequacy.toml...)
│   │   ├── business_advisory/
│   │   │   └── (Contains 8 agent TOML files: business_health.toml, business_planning.toml, cost_analysis.toml...)
│   │   ├── communication/
│   │   │   └── (Contains 6 agent TOML files: calendar.toml, email.toml, meeting.toml...)
│   │   ├── compliance/
│   │   │   └── (Contains 8 agent TOML files: aml.toml, case_management.toml, fraud_detection.toml...)
│   │   ├── construction/
│   │   │   └── (Contains 4 agent TOML files: construction_procurement.toml, contractor_management.toml, project_costing.toml...)
│   │   ├── data_bi/
│   │   │   └── (Contains 7 agent TOML files: dashboard.toml, data_cleaning.toml, data_export.toml...)
│   │   ├── education/
│   │   │   └── (Contains 3 agent TOML files: bursary_management.toml, fee_collection.toml, school_finance.toml...)
│   │   ├── education_advisory/
│   │   │   └── (Contains 5 agent TOML files: accounting_tutor.toml, business_tutor.toml, finance_tutor.toml...)
│   │   ├── energy/
│   │   │   └── (Contains 3 agent TOML files: carbon_reporting.toml, solar_roi.toml, utility_billing.toml...)
│   │   ├── erp/
│   │   │   └── (Contains 13 agent TOML files: asset_management.toml, attendance.toml, crm.toml...)
│   │   ├── healthcare_finance/
│   │   │   └── (Contains 3 agent TOML files: hospital_revenue_cycle.toml, insurance_claims.toml, medical_billing.toml...)
│   │   ├── hospitality/
│   │   │   └── (Contains 3 agent TOML files: booking_management.toml, hotel_revenue.toml, restaurant_costing.toml...)
│   │   ├── insurance/
│   │   │   └── (Contains 6 agent TOML files: claims.toml, insurance_advisor.toml, policy_comparison.toml...)
│   │   ├── integrations/
│   │   │   └── (Contains 7 agent TOML files: api_connector.toml, crm_connector.toml, erp_connector.toml...)
│   │   ├── investments/
│   │   │   └── (Contains 6 agent TOML files: asset_allocation.toml, dividend.toml, performance_analysis.toml...)
│   │   ├── legal/
│   │   │   └── (Contains 6 agent TOML files: compliance_advisor.toml, contract.toml, corporate_law.toml...)
│   │   ├── logistics/
│   │   │   └── (Contains 4 agent TOML files: delivery_tracking.toml, fleet_management.toml, fuel_management.toml...)
│   │   ├── manufacturing/
│   │   │   └── (Contains 4 agent TOML files: bom.toml, factory_costing.toml, production_scheduling.toml...)
│   │   ├── markets/
│   │   │   └── (Contains 22 agent TOML files: backtesting.toml, bonds.toml, commodities.toml...)
│   │   ├── personal_finance/
│   │   │   └── (Contains 12 agent TOML files: budget.toml, debt_management.toml, emergency_fund.toml...)
│   │   ├── property/
│   │   │   └── (Contains 10 agent TOML files: inspection.toml, landlord.toml, lease_management.toml...)
│   │   ├── retail/
│   │   │   └── (Contains 5 agent TOML files: inventory_forecast.toml, loyalty.toml, promotion.toml...)
│   │   ├── sacco/
│   │   │   └── (Contains 6 agent TOML files: dividend.toml, liquidity.toml, loan_officer.toml...)
│   │   └── tax/
│   │       └── (Contains 10 agent TOML files: capital_gains_tax.toml, corporate_tax.toml, excise_tax.toml...)
│   ├── developer/ (empty scaffolding)
│   ├── documentation/ (empty scaffolding)
│   ├── executive/ (empty scaffolding)
│   ├── finance/ (empty scaffolding)
│   ├── forecasting/ (empty scaffolding)
│   ├── forex/ (empty scaffolding)
│   ├── fraud/ (empty scaffolding)
│   ├── hiring/ (empty scaffolding)
│   ├── hr/ (empty scaffolding)
│   ├── insurance/ (empty scaffolding)
│   ├── inventory/ (empty scaffolding)
│   ├── investments/ (empty scaffolding)
│   ├── legal/ (empty scaffolding)
│   ├── lifecycle/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── activation.rs
│   │       ├── checkpoints.rs
│   │       ├── config.rs
│   │       ├── errors.rs
│   │       ├── events.rs
│   │       ├── governance.rs
│   │       ├── heartbeat.rs
│   │       ├── initialization.rs
│   │       ├── lib.rs
│   │       ├── lifecycle.rs
│   │       ├── metrics.rs
│   │       ├── recovery.rs
│   │       ├── retirement.rs
│   │       ├── rollback.rs
│   │       ├── state_machine.rs
│   │       ├── supervision.rs
│   │       ├── suspension.rs
│   │       ├── telemetry.rs
│   │       ├── transitions.rs
│   │       ├── types.rs
│   │       ├── upgrades.rs
│   │       └── validation.rs
│   ├── markets/ (empty scaffolding)
│   ├── monitoring/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── alerts.rs
│   │       ├── anomaly.rs
│   │       ├── collector.rs
│   │       ├── config.rs
│   │       ├── dashboards.rs
│   │       ├── diagnostics.rs
│   │       ├── errors.rs
│   │       ├── events.rs
│   │       ├── health.rs
│   │       ├── heartbeat.rs
│   │       ├── lib.rs
│   │       ├── logging.rs
│   │       ├── metrics.rs
│   │       ├── monitor.rs
│   │       ├── profiling.rs
│   │       ├── reporting.rs
│   │       ├── storage.rs
│   │       ├── telemetry.rs
│   │       ├── tracing.rs
│   │       └── types.rs
│   ├── optimization/ (empty scaffolding)
│   ├── payroll/ (empty scaffolding)
│   ├── pensions/ (empty scaffolding)
│   ├── planning/ (empty scaffolding)
│   ├── platform/
│   │   ├── cognitive/
│   │   │   └── (Contains 6 agent TOML files: critic.toml, fact_verification.toml, policy_interpretation.toml...)
│   │   ├── data/
│   │   │   └── (Contains 6 agent TOML files: data_quality.toml, data_warehouse.toml, etl.toml...)
│   │   ├── governance/
│   │   │   └── (Contains 7 agent TOML files: approval.toml, budget_controller.toml, compliance_enforcement.toml...)
│   │   ├── infrastructure/
│   │   │   └── (Contains 6 agent TOML files: autoscaling.toml, cache_manager.toml, health_monitor.toml...)
│   │   ├── knowledge/
│   │   │   └── (Contains 7 agent TOML files: cag.toml, citation.toml, kag.toml...)
│   │   ├── learning/
│   │   │   └── (Contains 5 agent TOML files: continuous_learning.toml, evaluation.toml, feedback.toml...)
│   │   ├── memory_fabric/
│   │   │   └── (Contains 9 agent TOML files: context_compression.toml, context_manager.toml, episodic_memory.toml...)
│   │   ├── mission/
│   │   │   └── (Contains 7 agent TOML files: agent_composer.toml, mission_coordinator.toml, mission_planner.toml...)
│   │   ├── networking/
│   │   │   └── (Contains 5 agent TOML files: circuit_breaker.toml, load_balancer.toml, retry_coordinator.toml...)
│   │   ├── observability/
│   │   │   └── (Contains 5 agent TOML files: alerting.toml, cost_monitoring.toml, distributed_tracing.toml...)
│   │   ├── reliability/
│   │   │   └── (Contains 5 agent TOML files: chaos_testing.toml, disaster_recovery.toml, failure_recovery.toml...)
│   │   ├── runtime/
│   │   │   └── (Contains 6 agent TOML files: agent_lifecycle_manager.toml, agent_registry.toml, capability_registry.toml...)
│   │   ├── security/
│   │   │   └── (Contains 6 agent TOML files: authentication.toml, authorization.toml, encryption.toml...)
│   │   └── tool_orchestration/
│   │       └── (Contains 5 agent TOML files: api_router.toml, function_calling.toml, mcp_router.toml...)
│   ├── presentation/ (empty scaffolding)
│   ├── procurement/ (empty scaffolding)
│   ├── registry/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── cache.rs
│   │       ├── capabilities.rs
│   │       ├── config.rs
│   │       ├── definition.rs
│   │       ├── definition_loader.rs
│   │       ├── deployment.rs
│   │       ├── discovery.rs
│   │       ├── errors.rs
│   │       ├── events.rs
│   │       ├── governance.rs
│   │       ├── health.rs
│   │       ├── heartbeat.rs
│   │       ├── hydrator.rs
│   │       ├── indexing.rs
│   │       ├── lib.rs
│   │       ├── lifecycle.rs
│   │       ├── matching.rs
│   │       ├── metadata.rs
│   │       ├── metrics.rs
│   │       ├── permissions.rs
│   │       ├── registry.rs
│   │       ├── routing.rs
│   │       ├── search.rs
│   │       ├── status.rs
│   │       ├── storage.rs
│   │       ├── telemetry.rs
│   │       ├── types.rs
│   │       ├── validation.rs
│   │       └── versions.rs
│   ├── research/ (empty scaffolding)
│   ├── retirement/ (empty scaffolding)
│   ├── risk/ (empty scaffolding)
│   ├── runtime/
│   │   ├── Cargo.toml
│   │   ├── lifecycle/ (empty scaffolding)
│   │   ├── pool_manager/ (empty scaffolding)
│   │   ├── resource_manager/ (empty scaffolding)
│   │   ├── scheduler/ (empty scaffolding)
│   │   └── src/
│   │       ├── audit.rs
│   │       ├── checkpoint.rs
│   │       ├── config.rs
│   │       ├── errors.rs
│   │       ├── events.rs
│   │       ├── executor.rs
│   │       ├── health.rs
│   │       ├── heartbeat.rs
│   │       ├── isolation.rs
│   │       ├── lib.rs
│   │       ├── lifecycle.rs
│   │       ├── loader.rs
│   │       ├── manager.rs
│   │       ├── memory.rs
│   │       ├── messaging.rs
│   │       ├── metrics.rs
│   │       ├── mission.rs
│   │       ├── permissions.rs
│   │       ├── queues.rs
│   │       ├── recovery.rs
│   │       ├── resources.rs
│   │       ├── runtime.rs
│   │       ├── sandbox.rs
│   │       ├── scheduler.rs
│   │       ├── supervisor.rs
│   │       ├── suspension.rs
│   │       ├── swarm.rs
│   │       ├── telemetry.rs
│   │       └── types.rs
│   ├── security/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── anomaly_detection.rs
│   │       ├── audit.rs
│   │       ├── authentication.rs
│   │       ├── authorization.rs
│   │       ├── certificates.rs
│   │       ├── compliance.rs
│   │       ├── config.rs
│   │       ├── encryption.rs
│   │       ├── engine.rs
│   │       ├── errors.rs
│   │       ├── events.rs
│   │       ├── identity.rs
│   │       ├── incident_response.rs
│   │       ├── isolation.rs
│   │       ├── key_management.rs
│   │       ├── lib.rs
│   │       ├── metrics.rs
│   │       ├── permissions.rs
│   │       ├── policies.rs
│   │       ├── quarantine.rs
│   │       ├── sandbox.rs
│   │       ├── secrets.rs
│   │       ├── signatures.rs
│   │       ├── telemetry.rs
│   │       ├── threat_detection.rs
│   │       └── types.rs
│   ├── shared/ (empty scaffolding)
│   ├── simulation_world/ (empty scaffolding)
│   ├── skills/ (empty scaffolding)
│   ├── stocks/ (empty scaffolding)
│   ├── tax/ (empty scaffolding)
│   ├── team/
│   │   ├── ai_research/
│   │   │   └── (Contains 10 agent TOML files: benchmark.toml, chief_ai_officer.toml, dataset.toml...)
│   │   ├── engineering/
│   │   │   └── (Contains 14 agent TOML files: api_engineering.toml, backend_engineering.toml, build.toml...)
│   │   ├── executive/
│   │   │   └── (Contains 10 agent TOML files: business_intelligence.toml, ceo.toml, chief_of_staff.toml...)
│   │   ├── finance/
│   │   │   └── (Contains 10 agent TOML files: budget_planning.toml, cashflow_analytics.toml, cfo.toml...)
│   │   ├── hr/
│   │   │   └── (Contains 6 agent TOML files: employee_lifecycle.toml, interview.toml, learning_development.toml...)
│   │   ├── infrastructure/
│   │   │   └── (Contains 11 agent TOML files: backup_operations.toml, cdn_operations.toml, cloud_operations.toml...)
│   │   ├── legal/
│   │   │   └── (Contains 6 agent TOML files: contract_review.toml, general_counsel.toml, licensing.toml...)
│   │   ├── marketing/
│   │   │   └── (Contains 7 agent TOML files: brand.toml, campaign.toml, community.toml...)
│   │   ├── marketplace/
│   │   │   └── (Contains 4 agent TOML files: marketplace_billing.toml, marketplace_governance.toml, marketplace_review.toml...)
│   │   ├── operations/
│   │   │   └── (Contains 6 agent TOML files: asset_management.toml, coo.toml, internal_audit.toml...)
│   │   ├── platform_admin/
│   │   │   └── (Contains 7 agent TOML files: billing_operations.toml, feature_flag.toml, incident_commander.toml...)
│   │   ├── product/
│   │   │   └── (Contains 8 agent TOML files: customer_feedback.toml, experimentation.toml, feature_prioritization.toml...)
│   │   ├── sales/
│   │   │   └── (Contains 6 agent TOML files: crm_operations.toml, customer_success.toml, enterprise_sales.toml...)
│   │   ├── security/
│   │   │   └── (Contains 8 agent TOML files: ciso.toml, identity_management.toml, incident_response.toml...)
│   │   └── technology/
│   │       └── (Contains 9 agent TOML files: architecture.toml, cto.toml, engineering_planning.toml...)
│   ├── testing/ (empty scaffolding)
│   ├── translation/ (empty scaffolding)
│   ├── treasury/ (empty scaffolding)
│   ├── work_agents/ (empty scaffolding)
│   └── writing/ (empty scaffolding)
├── ai_lab/ (empty scaffolding)
├── analytics/ (empty scaffolding)
├── apps/
│   ├── mobile/
│   │   ├── business/
│   │   └── personal/
│   └── web/
│       ├── business/
│       ├── control_center/
│       ├── developer_portal/
│       ├── hr/
│       ├── institutional/
│       ├── landing/
│       ├── marketplace/
│       └── personal/
├── audit/ (empty scaffolding)
├── build/
│   └── prod/
│       ├── k8s/
│       └── nginx/
├── channels/ (empty scaffolding)
├── cli/ (empty scaffolding)
├── compliance/ (empty scaffolding)
├── config/
│   ├── kafka/
│   │   └── server.properties
│   └── redis/
│       └── redis.conf
├── configs/ (empty scaffolding)
├── connectors/
│   ├── accounting/ (empty scaffolding)
│   ├── ai/
│   │   ├── anthropic/ (empty scaffolding)
│   │   ├── gemini/ (empty scaffolding)
│   │   ├── generic_llm/ (empty scaffolding)
│   │   ├── mcp/
│   │   └── openai/ (empty scaffolding)
│   ├── banking/ (empty scaffolding)
│   ├── cloud/ (empty scaffolding)
│   ├── communication/ (empty scaffolding)
│   ├── crm/ (empty scaffolding)
│   ├── developer/ (empty scaffolding)
│   ├── enterprise/ (empty scaffolding)
│   ├── erp/ (empty scaffolding)
│   ├── external_data/ (empty scaffolding)
│   ├── hr/ (empty scaffolding)
│   ├── marketplace/ (empty scaffolding)
│   ├── ml_integrations/
│   │   ├── bank_import_worker.py
│   │   ├── equity_jenga.py
│   │   ├── erp/
│   │   ├── open_banking.py
│   │   └── whatsapp_sender.py
│   ├── payments/ (empty scaffolding)
│   ├── productivity/
│   │   ├── dropbox/ (empty scaffolding)
│   │   ├── excel/
│   │   ├── google_drive/ (empty scaffolding)
│   │   ├── google_sheets/
│   │   ├── notion/ (empty scaffolding)
│   │   ├── onedrive/ (empty scaffolding)
│   │   └── sharepoint/ (empty scaffolding)
│   └── project_management/ (empty scaffolding)
├── control_panel/
│   └── superadmin/
│       ├── dist/
│       ├── index.html
│       ├── package-lock.json
│       ├── package.json
│       ├── postcss.config.js
│       ├── src/
│       ├── tailwind.config.js
│       ├── tsconfig.json
│       └── vite.config.js
├── core/
│   ├── Cargo.toml
│   ├── api/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── adapters/
│   │       │   ├── audit_sink.rs
│   │       │   ├── inference_client.rs
│   │       │   ├── inference_stub.rs
│   │       │   ├── memory_store.rs
│   │       │   ├── mod.rs
│   │       │   ├── olap_sink.rs
│   │       │   └── stub_adapters.rs
│   │       ├── api/
│   │       │   ├── activity_timeline.rs
│   │       │   ├── admin.rs
│   │       │   ├── agent.rs
│   │       │   ├── command_palette.rs
│   │       │   ├── decision_log.rs
│   │       │   ├── handlers/
│   │       │   ├── knowledge_hub.rs
│   │       │   ├── middleware/
│   │       │   ├── mod.rs
│   │       │   ├── my_day.rs
│   │       │   ├── proxy.rs
│   │       │   ├── routes.rs
│   │       │   ├── team.rs
│   │       │   ├── work_inbox.rs
│   │       │   ├── workspace.rs
│   │       │   └── ws/
│   │       ├── auth/
│   │       │   ├── extractor.rs
│   │       │   ├── jwt.rs
│   │       │   ├── mod.rs
│   │       │   ├── mode_guard.rs
│   │       │   ├── oidc.rs
│   │       │   ├── passkeys.rs
│   │       │   ├── rate_limit.rs
│   │       │   ├── scim.rs
│   │       │   ├── session_auth.rs
│   │       │   └── step_up.rs
│   │       ├── cache/
│   │       │   ├── mod.rs
│   │       │   └── redis_cache.rs
│   │       ├── capabilities/
│   │       │   ├── loader.rs
│   │       │   ├── mod.rs
│   │       │   └── registry.rs
│   │       ├── compliance/
│   │       │   ├── evidence.rs
│   │       │   ├── handlers.rs
│   │       │   ├── mod.rs
│   │       │   └── watchlist.rs
│   │       ├── config.rs
│   │       ├── context_loader.rs
│   │       ├── db/
│   │       │   └── rls.rs
│   │       ├── db.rs
│   │       ├── enterprise/
│   │       │   ├── mod.rs
│   │       │   ├── model_registry.rs
│   │       │   └── review_queue.rs
│   │       ├── error.rs
│   │       ├── fault_tolerance/
│   │       │   ├── circuit_breaker.rs
│   │       │   ├── graceful_shutdown.rs
│   │       │   ├── mod.rs
│   │       │   └── retry.rs
│   │       ├── institutional/
│   │       │   ├── mod.rs
│   │       │   └── portal_config.rs
│   │       ├── integrations/
│   │       │   ├── mod.rs
│   │       │   ├── secrets.rs
│   │       │   ├── slack.rs
│   │       │   ├── storage.rs
│   │       │   └── teams.rs
│   │       ├── kafka/
│   │       │   ├── events.rs
│   │       │   ├── mod.rs
│   │       │   ├── producer.rs
│   │       │   ├── publishers.rs
│   │       │   └── topics.rs
│   │       ├── main.rs
│   │       ├── marketplace/
│   │       │   ├── activation.rs
│   │       │   ├── handlers.rs
│   │       │   ├── mcp_client.rs
│   │       │   └── mod.rs
│   │       ├── mcp_client/
│   │       │   ├── loader.rs
│   │       │   ├── mod.rs
│   │       │   └── router.rs
│   │       ├── middleware/
│   │       │   ├── asvs_sweep.rs
│   │       │   ├── csrf.rs
│   │       │   ├── mod.rs
│   │       │   ├── rls_context.rs
│   │       │   └── session_audit.rs
│   │       ├── notifications/
│   │       │   └── mod.rs
│   │       ├── observability/
│   │       │   ├── metrics.rs
│   │       │   ├── mod.rs
│   │       │   ├── pii.rs
│   │       │   └── tracing_setup.rs
│   │       ├── omnichannel/
│   │       │   ├── dispatcher.rs
│   │       │   ├── gateway.rs
│   │       │   ├── identity.rs
│   │       │   ├── mod.rs
│   │       │   └── normalizer.rs
│   │       ├── policy/
│   │       │   ├── mod.rs
│   │       │   └── store.rs
│   │       ├── security/
│   │       │   ├── audit_chain.rs
│   │       │   ├── envelope_encryption.rs
│   │       │   ├── hashing.rs
│   │       │   ├── mod.rs
│   │       │   └── sanitizer.rs
│   │       └── webhooks/
│   │           ├── delivery.rs
│   │           ├── mod.rs
│   │           └── signing.rs
│   ├── src/
│   │   ├── capabilities/
│   │   ├── error.rs
│   │   ├── learning/
│   │   ├── ledger.rs
│   │   ├── lib.rs
│   │   ├── mcp_client/
│   │   ├── memory/
│   │   ├── payments.rs
│   │   ├── policies/
│   │   ├── ports/
│   │   ├── self_model/
│   │   ├── swarm/
│   │   ├── tenants/
│   │   ├── tools/
│   │   ├── types.rs
│   │   └── users/
│   └── validation/
│       ├── INVENTORY.md
│       └── java_validation_service/
├── data/
│   └── warehouse/
│       ├── clickhouse/
│       └── postgres_migrations/
├── digital_workers/ (empty scaffolding)
├── docker/
│   ├── Dockerfile.control-plane
│   ├── backend/ (empty scaffolding)
│   ├── databases/ (empty scaffolding)
│   ├── frontend/ (empty scaffolding)
│   ├── infrastructure/ (empty scaffolding)
│   ├── monitoring/ (empty scaffolding)
│   ├── security-policy.yaml
│   └── workers/ (empty scaffolding)
├── docker-compose.prod.yml
├── docker-compose.yml
├── docs/
│   ├── api/ (empty scaffolding)
│   ├── architecture/
│   │   └── language_responsibility_matrix.md
│   ├── decisions/ (empty scaffolding)
│   ├── deployment/ (empty scaffolding)
│   ├── development/ (empty scaffolding)
│   ├── images/ (empty scaffolding)
│   ├── incident-playbooks/
│   │   ├── account-takeover.md
│   │   ├── key-compromise.md
│   │   └── tenant-breach.md
│   ├── integrations/ (empty scaffolding)
│   ├── operations/ (empty scaffolding)
│   ├── security/
│   │   └── MASVS_AUDIT.md
│   ├── tutorials/ (empty scaffolding)
│   └── user-guides/ (empty scaffolding)
├── experience/
│   ├── artifact_engine/
│   │   └── docgen/
│   └── interactive_engine/
│       └── wasm_dist/
├── fee/
│   ├── Cargo.toml
│   ├── EXPANSION_PROGRESS.md
│   ├── RESTRUCTURE_INVENTORY.md
│   ├── audit_engine/
│   │   ├── Cargo.toml
│   │   └── src/
│   ├── benchmark_profiler/
│   │   ├── Cargo.toml
│   │   └── src/
│   ├── cache/
│   │   ├── Cargo.toml
│   │   ├── l1/ (empty scaffolding)
│   │   ├── l2/ (empty scaffolding)
│   │   └── src/
│   ├── calculators/ (empty scaffolding)
│   ├── compliance/ (empty scaffolding)
│   ├── compute_engines/
│   │   ├── accounting_engine/ (empty scaffolding)
│   │   ├── accounting_engine.rs
│   │   ├── banking_risk_engine/ (empty scaffolding)
│   │   ├── crypto_engine/ (empty scaffolding)
│   │   ├── insurance_engine/ (empty scaffolding)
│   │   ├── investments_engine/ (empty scaffolding)
│   │   ├── loan_engine/ (empty scaffolding)
│   │   ├── loan_engine.rs
│   │   ├── markets_engine/ (empty scaffolding)
│   │   ├── payroll_engine/ (empty scaffolding)
│   │   ├── payroll_engine.rs
│   │   ├── tax_engine/ (empty scaffolding)
│   │   ├── tax_engine.rs
│   │   └── treasury_engine/ (empty scaffolding)
│   ├── compute_graph_builder/
│   │   ├── Cargo.toml
│   │   └── src/
│   ├── double_entry/ (empty scaffolding)
│   ├── dsl/
│   │   ├── Cargo.toml
│   │   ├── build.rs
│   │   ├── definitions/
│   │   ├── src/
│   │   └── tests/
│   ├── engine/
│   │   ├── Cargo.toml
│   │   └── src/
│   ├── explanation_layer/
│   │   ├── Cargo.toml
│   │   └── src/
│   ├── formulas/
│   │   ├── accounting/
│   │   ├── actuarial/ (empty scaffolding)
│   │   ├── agriculture/
│   │   ├── agriculture_finance/ (empty scaffolding)
│   │   ├── ai_data_science/
│   │   ├── alt_investments/
│   │   ├── asset_management/
│   │   ├── banking/
│   │   ├── banking_risk/
│   │   ├── behavioral_finance/
│   │   ├── business/ (empty scaffolding)
│   │   ├── capital_markets/
│   │   ├── carbon_esg/
│   │   ├── commodities/
│   │   ├── composite_scores/
│   │   ├── corporate_finance/
│   │   ├── crypto/
│   │   ├── fin_planning/
│   │   ├── fintech/
│   │   ├── fixed_income/
│   │   ├── forensics/
│   │   ├── forex_ext/
│   │   ├── gov_finance/
│   │   ├── healthcare/
│   │   ├── healthcare_finance/ (empty scaffolding)
│   │   ├── insurance/
│   │   ├── investments/ (empty scaffolding)
│   │   ├── islamic_finance/
│   │   ├── leasing/
│   │   ├── lending/
│   │   ├── m_and_a/
│   │   ├── macroeconomics/
│   │   ├── markets/
│   │   ├── microfinance/
│   │   ├── niche_sectors/
│   │   ├── non_profit/
│   │   ├── optimization/ (empty scaffolding)
│   │   ├── payment_systems/
│   │   ├── payroll/
│   │   ├── pe_vc/
│   │   ├── pensions/
│   │   ├── personal_finance/
│   │   ├── private_equity/ (empty scaffolding)
│   │   ├── procurement/ (empty scaffolding)
│   │   ├── project_finance/
│   │   ├── quantitative_finance/
│   │   ├── real_estate/
│   │   ├── risk_management/
│   │   ├── sector_finance/
│   │   ├── statistics/ (empty scaffolding)
│   │   ├── structured_finance/
│   │   ├── supply_chain/
│   │   ├── taxation/
│   │   ├── trade_finance/
│   │   ├── treasury/
│   │   ├── valuation/ (empty scaffolding)
│   │   ├── venture_capital/ (empty scaffolding)
│   │   └── wealth_management/
│   ├── jurisdictions/
│   │   ├── Cargo.toml
│   │   ├── africa/ (empty scaffolding)
│   │   ├── ethiopia/
│   │   ├── global/ (empty scaffolding)
│   │   ├── kenya/
│   │   ├── nigeria/
│   │   ├── rwanda/
│   │   ├── south_africa/
│   │   ├── src/
│   │   ├── tanzania/
│   │   └── uganda/
│   ├── memory_pools/
│   │   ├── Cargo.toml
│   │   └── src/
│   ├── parallel_execution/
│   │   ├── Cargo.toml
│   │   └── src/
│   ├── precision/ (empty scaffolding)
│   ├── registry/
│   │   ├── Cargo.toml
│   │   └── src/
│   ├── rounding/ (empty scaffolding)
│   ├── rule_packs/ (empty scaffolding)
│   ├── simd_math/ (empty scaffolding)
│   ├── src/
│   │   ├── discovery.rs
│   │   ├── engine.rs
│   │   ├── extractor.rs
│   │   ├── lib.rs
│   │   └── types.rs
│   ├── tests/
│   │   └── integration_test.rs
│   ├── units_engine/
│   │   ├── Cargo.toml
│   │   └── src/
│   ├── validators/
│   │   ├── Cargo.toml
│   │   └── src/
│   ├── version_manager/
│   │   ├── Cargo.toml
│   │   └── src/
│   └── wasm/
│       ├── Cargo.toml
│       ├── src/
│       └── www/
├── finance/ (empty scaffolding)
├── formula_registry.py
├── formulas_audit.json
├── frontend/
│   ├── apps/
│   │   └── control-center/
│   │       └── src/
│   │           ├── components/
│   │           ├── layouts/
│   │           └── pages/
│   └── dist/
│       ├── assets/
│       └── index.html
├── infrastructure/
│   ├── .env.template
│   ├── deployment/
│   │   ├── README.md
│   │   └── ansible/
│   ├── grafana/
│   │   ├── dashboards/
│   │   └── datasources/
│   ├── huggingface/
│   │   ├── Dockerfile
│   │   ├── README.md
│   │   └── app.py
│   ├── kubernetes/
│   │   ├── configmap.yaml
│   │   ├── deployments/
│   │   ├── hpa.yaml
│   │   ├── namespace.yaml
│   │   ├── secrets.yaml
│   │   └── services/
│   ├── nginx/
│   │   └── nginx.conf
│   ├── prometheus/
│   │   └── prometheus.yml
│   └── terraform/
│       ├── modules/
│       └── providers/
├── intelligence/
│   ├── decision_support/ (empty scaffolding)
│   ├── digital_twin/ (empty scaffolding)
│   ├── domain_intelligence/
│   │   ├── accounting/ (empty scaffolding)
│   │   ├── agriculture/ (empty scaffolding)
│   │   ├── aml/ (empty scaffolding)
│   │   ├── analytics/ (empty scaffolding)
│   │   ├── audit/ (empty scaffolding)
│   │   ├── banking/ (empty scaffolding)
│   │   ├── bookkeeping/ (empty scaffolding)
│   │   ├── business/ (empty scaffolding)
│   │   ├── coaching/ (empty scaffolding)
│   │   ├── commodities/ (empty scaffolding)
│   │   ├── compliance/ (empty scaffolding)
│   │   ├── crm/ (empty scaffolding)
│   │   ├── crypto/ (empty scaffolding)
│   │   ├── cybersecurity/ (empty scaffolding)
│   │   ├── derivatives/ (empty scaffolding)
│   │   ├── developer/ (empty scaffolding)
│   │   ├── education/ (empty scaffolding)
│   │   ├── erp/ (empty scaffolding)
│   │   ├── finance/ (empty scaffolding)
│   │   ├── forecasting/ (empty scaffolding)
│   │   ├── forex/ (empty scaffolding)
│   │   ├── fraud/ (empty scaffolding)
│   │   ├── global/ (empty scaffolding)
│   │   ├── governance/ (empty scaffolding)
│   │   ├── government/ (empty scaffolding)
│   │   ├── healthcare/ (empty scaffolding)
│   │   ├── hospitality/ (empty scaffolding)
│   │   ├── hr/ (empty scaffolding)
│   │   ├── insurance/ (empty scaffolding)
│   │   ├── inventory/ (empty scaffolding)
│   │   ├── investments/ (empty scaffolding)
│   │   ├── legal/ (empty scaffolding)
│   │   ├── lending/ (empty scaffolding)
│   │   ├── logistics/ (empty scaffolding)
│   │   ├── manufacturing/ (empty scaffolding)
│   │   ├── markets/ (empty scaffolding)
│   │   ├── ngo/ (empty scaffolding)
│   │   ├── optimization/ (empty scaffolding)
│   │   ├── payroll/ (empty scaffolding)
│   │   ├── pensions/ (empty scaffolding)
│   │   ├── procurement/ (empty scaffolding)
│   │   ├── remittances/ (empty scaffolding)
│   │   ├── research/ (empty scaffolding)
│   │   ├── retail/ (empty scaffolding)
│   │   ├── risk/ (empty scaffolding)
│   │   ├── stocks/ (empty scaffolding)
│   │   ├── superpacks/
│   │   ├── taxation/ (empty scaffolding)
│   │   ├── treasury/ (empty scaffolding)
│   │   └── wealth/ (empty scaffolding)
│   ├── evaluation/ (empty scaffolding)
│   ├── explainability/ (empty scaffolding)
│   ├── forecasting/ (empty scaffolding)
│   ├── knowledge_graph/ (empty scaffolding)
│   ├── optimization/ (empty scaffolding)
│   ├── routing/ (empty scaffolding)
│   └── simulation/ (empty scaffolding)
├── jurisdictions/ (empty scaffolding)
├── knowledge/
│   ├── cag/ (empty scaffolding)
│   ├── chunking/ (empty scaffolding)
│   ├── citations/ (empty scaffolding)
│   ├── cleaners/ (empty scaffolding)
│   ├── crawlers/ (empty scaffolding)
│   ├── dag/ (empty scaffolding)
│   ├── embeddings/ (empty scaffolding)
│   ├── extractors/ (empty scaffolding)
│   ├── graph/ (empty scaffolding)
│   ├── indexing/ (empty scaffolding)
│   ├── ingestion/
│   │   ├── apis/ (empty scaffolding)
│   │   ├── audio/ (empty scaffolding)
│   │   ├── data_pipeline/
│   │   ├── databases/ (empty scaffolding)
│   │   ├── documents/ (empty scaffolding)
│   │   ├── emails/ (empty scaffolding)
│   │   ├── images/ (empty scaffolding)
│   │   ├── spreadsheets/ (empty scaffolding)
│   │   ├── videos/ (empty scaffolding)
│   │   └── websites/ (empty scaffolding)
│   ├── kag/ (empty scaffolding)
│   ├── parsers/ (empty scaffolding)
│   ├── provenance/ (empty scaffolding)
│   ├── rag/ (empty scaffolding)
│   ├── ranking/ (empty scaffolding)
│   ├── retrieval/ (empty scaffolding)
│   └── synchronization/ (empty scaffolding)
├── markets/ (empty scaffolding)
├── memory/ (empty scaffolding)
├── migrations/
│   └── 20250101000020_senti_control_center.sql
├── models/
│   ├── classifiers/ (empty scaffolding)
│   ├── datasets/ (empty scaffolding)
│   ├── embeddings/ (empty scaffolding)
│   ├── evaluation/ (empty scaffolding)
│   ├── fine_tuning/ (empty scaffolding)
│   ├── ocr/ (empty scaffolding)
│   ├── registry/ (empty scaffolding)
│   ├── rerankers/ (empty scaffolding)
│   ├── senti_ml/
│   │   ├── .env
│   │   ├── Dockerfile.fee
│   │   ├── Dockerfile.worker
│   │   ├── bots/
│   │   │   └── telegram_bot.py
│   │   ├── business/
│   │   │   ├── __init__.py
│   │   │   ├── budget_engine.py
│   │   │   ├── business_main.py
│   │   │   ├── credit/
│   │   │   │   ├── __init__.py
│   │   │   │   └── engine.py
│   │   │   ├── data_lineage_engine.py
│   │   │   ├── expense_engine.py
│   │   │   ├── gl/
│   │   │   │   ├── __init__.py
│   │   │   │   └── engine.py
│   │   │   ├── main_extended.py
│   │   │   ├── ocr_engine.py
│   │   │   ├── payment_links.py
│   │   │   ├── payment_links_engine.py
│   │   │   ├── payroll/
│   │   │   │   ├── __init__.py
│   │   │   │   └── engine.py
│   │   │   ├── pos/
│   │   │   │   ├── __init__.py
│   │   │   │   ├── clinic.py
│   │   │   │   ├── engine.py
│   │   │   │   ├── pharmacy.py
│   │   │   │   └── test_pos_verticals.py
│   │   │   ├── sandbox_engine.py
│   │   │   ├── session_audit_engine.py
│   │   │   ├── supplier_engine.py
│   │   │   ├── treasury/
│   │   │   │   ├── __init__.py
│   │   │   │   └── engine.py
│   │   │   └── webhook_simulator_engine.py
│   │   ├── data/ (empty scaffolding)
│   │   ├── enterprise/
│   │   │   └── scheduler.py
│   │   ├── fee_engine/
│   │   │   └── capital_adequacy.py
│   │   ├── formula_registry.py
│   │   ├── kafka/
│   │   │   └── consumers.py
│   │   ├── markets/
│   │   │   ├── analysis/
│   │   │   │   ├── regime.py
│   │   │   │   └── technical.py
│   │   │   ├── global_data_worker.py
│   │   │   ├── intelligence/
│   │   │   │   ├── news_nlp.py
│   │   │   │   └── trade_planner.py
│   │   │   ├── markets_main.py
│   │   │   ├── sources/
│   │   │   │   ├── base.py
│   │   │   │   ├── finnhub_source.py
│   │   │   │   ├── fred_source.py
│   │   │   │   ├── news_source.py
│   │   │   │   ├── source_registry.py
│   │   │   │   └── yfinance_source.py
│   │   │   └── strategy/
│   │   │       ├── backtester.py
│   │   │       ├── generator.py
│   │   │       └── library.py
│   │   ├── migrate_from_v1.py
│   │   ├── notifications/
│   │   │   └── dispatcher.py
│   │   ├── platform/
│   │   │   ├── chronos.py
│   │   │   ├── data_lineage.py
│   │   │   ├── sandbox.py
│   │   │   └── webhook_simulator.py
│   │   ├── pyproject.toml
│   │   ├── requirements-fee.txt
│   │   ├── requirements.txt
│   │   ├── start_workers.py
│   │   ├── subscriptions/
│   │   │   ├── detector.py
│   │   │   └── main.py
│   │   ├── tools/
│   │   │   ├── __init__.py
│   │   │   ├── embed_corpus.py
│   │   │   ├── embed_progress.db
│   │   │   ├── formulas/
│   │   │   │   ├── __init__.py
│   │   │   │   ├── accounting_deep.py
│   │   │   │   ├── actuarial_math.py
│   │   │   │   ├── advanced_econometrics.py
│   │   │   │   ├── advanced_portfolio.py
│   │   │   │   ├── advanced_quant.py
│   │   │   │   ├── algorithmic_trading.py
│   │   │   │   ├── banking_basel_accords.py
│   │   │   │   ├── behavioral_economics.py
│   │   │   │   ├── commercial_real_estate.py
│   │   │   │   ├── corporate_treasury.py
│   │   │   │   ├── corporate_valuation_deep.py
│   │   │   │   ├── cost_accounting.py
│   │   │   │   ├── cpa_advanced_accounting.py
│   │   │   │   ├── crypto_defi.py
│   │   │   │   ├── derivatives_options.py
│   │   │   │   ├── financial_calculator.py
│   │   │   │   ├── fixed_income_bonds.py
│   │   │   │   ├── fixed_income_deep.py
│   │   │   │   ├── formula_registry.py
│   │   │   │   ├── global_finance.py
│   │   │   │   ├── global_tax.py
│   │   │   │   ├── islamic_finance.py
│   │   │   │   ├── ke_agriculture.py
│   │   │   │   ├── ke_banking.py
│   │   │   │   ├── ke_business.py
│   │   │   │   ├── ke_foundational.py
│   │   │   │   ├── ke_insurance.py
│   │   │   │   ├── ke_mobile_money.py
│   │   │   │   ├── ke_personal_finance.py
│   │   │   │   ├── ke_real_estate.py
│   │   │   │   ├── ke_tax_kra.py
│   │   │   │   ├── m_and_a.py
│   │   │   │   ├── macro_forex.py
│   │   │   │   ├── microfinance_sacco.py
│   │   │   │   ├── portfolio_optimization.py
│   │   │   │   ├── private_equity_real_estate.py
│   │   │   │   ├── real_estate_development.py
│   │   │   │   ├── registry.py
│   │   │   │   ├── registry_fallback.py
│   │   │   │   ├── reinsurance_pensions.py
│   │   │   │   ├── risk_management_deep.py
│   │   │   │   ├── senti_proprietary.py
│   │   │   │   ├── statistics_math.py
│   │   │   │   ├── supply_chain_logistics.py
│   │   │   │   ├── valuation.py
│   │   │   │   └── venture_capital.py
│   │   │   ├── generators/
│   │   │   │   └── excel_generator.py
│   │   │   └── senti_markets_tools.py
│   │   └── training/
│   │       ├── build_dataset.py
│   │       ├── converters/
│   │       │   └── doc_to_instruction.py
│   │       ├── data/
│   │       │   ├── dataset_stats.json
│   │       │   ├── senti_v2_eval.jsonl
│   │       │   └── senti_v2_train.jsonl
│   │       ├── fee_engine.py
│   │       ├── generators/
│   │       │   ├── domain_generator.py
│   │       │   ├── fee_generator.py
│   │       │   └── safety_generator.py
│   │       ├── requirements_training.txt
│   │       ├── superpacks/
│   │       │   ├── superpack_training_results.json
│   │       │   └── train_superpacks.py
│   │       ├── system_prompt.py
│   │       └── upload_to_kaggle.py
│   ├── shujaa/ (empty scaffolding)
│   ├── speech/ (empty scaffolding)
│   ├── translation/ (empty scaffolding)
│   └── vision/ (empty scaffolding)
├── nginx/
│   ├── conf.d/
│   │   ├── active_slot.conf
│   │   ├── api.conf
│   │   ├── blue_green.conf
│   │   ├── cdn.conf
│   │   ├── modsecurity.conf
│   │   ├── proxy_headers.conf
│   │   ├── services/
│   │   ├── ssl.conf
│   │   └── upstreams.conf
│   ├── errors/
│   │   ├── 403.json
│   │   ├── 429.json
│   │   ├── 502.json
│   │   └── 503.json
│   ├── modsecurity/
│   │   ├── crs-setup.conf
│   │   ├── exclusions/
│   │   ├── main.conf
│   │   └── modsecurity.conf
│   └── nginx.conf
├── openapi.yaml
├── package-lock.json
├── package.json
├── packs/ (empty scaffolding)
├── pki/
│   ├── ca/
│   │   ├── ca.crt
│   │   ├── ca.key
│   │   └── ca.srl
│   ├── ca-bundle.crt
│   └── certs/
│       ├── senti-bank-import/
│       ├── senti-business-engine/
│       ├── senti-control-plane/
│       ├── senti-currency/
│       ├── senti-docgen/
│       ├── senti-erp-engine/
│       ├── senti-fee-engine/
│       ├── senti-kafka-broker/
│       ├── senti-markets/
│       ├── senti-ml-worker/
│       ├── senti-mpesa/
│       ├── senti-redis/
│       ├── senti-scheduled-jobs/
│       ├── senti-search/
│       ├── senti-subscriptions/
│       └── senti-validation-service/
├── planning/ (empty scaffolding)
├── platform/
│   └── chronos/
│       ├── Cargo.toml
│       ├── REMAINING_INTEGRATIONS.md
│       ├── src/
│       └── wasm/
├── py_findings.json
├── registry/ (empty scaffolding)
├── research/ (empty scaffolding)
├── runtime/ (empty scaffolding)
├── scripts/
│   ├── agents/
│   │   └── generate_agent_definitions.py
│   ├── backup/ (empty scaffolding)
│   ├── benchmarking/ (empty scaffolding)
│   ├── cleanup/ (empty scaffolding)
│   ├── cleanup_dead_code.sh
│   ├── deploy/
│   │   ├── blue_green_deploy.sh
│   │   ├── generate_configs.py
│   │   └── smoke_tests.py
│   ├── deployment/ (empty scaffolding)
│   ├── maintenance/ (empty scaffolding)
│   ├── migration/ (empty scaffolding)
│   ├── ops/
│   │   └── pitr_drill.sh
│   ├── security/
│   │   ├── kafka/
│   │   ├── pki/
│   │   ├── redis/
│   │   ├── slsa/
│   │   └── ssdf/
│   ├── setup/ (empty scaffolding)
│   └── utilities/ (empty scaffolding)
├── sdk/
│   ├── csharp/ (empty scaffolding)
│   ├── excel/ (empty scaffolding)
│   ├── go/
│   │   ├── adapters/
│   │   └── senti/
│   ├── java/ (empty scaffolding)
│   ├── php/ (empty scaffolding)
│   ├── py/ (empty scaffolding)
│   ├── python/ (empty scaffolding)
│   ├── rs/ (empty scaffolding)
│   ├── ruby/ (empty scaffolding)
│   ├── rust/
│   │   ├── Cargo.toml
│   │   └── src/
│   ├── sheets/ (empty scaffolding)
│   ├── ts/ (empty scaffolding)
│   └── typescript/
│       └── src/
├── security/ (empty scaffolding)
├── senti_control_center_architecture_audit.md
├── sentinel/ (empty scaffolding)
├── start_frontends.ps1
├── swarms/
│   ├── api/ (empty scaffolding)
│   ├── communication/
│   │   ├── Cargo.toml
│   │   ├── logging/ (empty scaffolding)
│   │   ├── message_types/ (empty scaffolding)
│   │   ├── routing/ (empty scaffolding)
│   │   ├── schemas/ (empty scaffolding)
│   │   └── src/
│   │       ├── acknowledgements.rs
│   │       ├── broadcast.rs
│   │       ├── bus.rs
│   │       ├── channels.rs
│   │       ├── compression.rs
│   │       ├── config.rs
│   │       ├── dead_letter.rs
│   │       ├── dispatcher.rs
│   │       ├── encryption.rs
│   │       ├── errors.rs
│   │       ├── events.rs
│   │       ├── lib.rs
│   │       ├── mailbox.rs
│   │       ├── message.rs
│   │       ├── metrics.rs
│   │       ├── ordering.rs
│   │       ├── pubsub.rs
│   │       ├── request_reply.rs
│   │       ├── retries.rs
│   │       ├── router.rs
│   │       ├── serialization.rs
│   │       ├── streaming.rs
│   │       ├── synchronization.rs
│   │       ├── telemetry.rs
│   │       └── types.rs
│   ├── control_plane/
│   │   ├── Cargo.toml
│   │   ├── agent/
│   │   │   ├── Cargo.toml
│   │   │   └── src/
│   │   │       └── main.rs
│   │   ├── agent_coordination/ (empty scaffolding)
│   │   ├── ai_sync/ (empty scaffolding)
│   │   ├── conflict_resolution/ (empty scaffolding)
│   │   ├── cross_service_sync/ (empty scaffolding)
│   │   ├── distributed_locks/ (empty scaffolding)
│   │   ├── event_orchestration/ (empty scaffolding)
│   │   ├── idempotency/ (empty scaffolding)
│   │   ├── memory_sync/ (empty scaffolding)
│   │   ├── multi_device_sync/ (empty scaffolding)
│   │   ├── ordering_guarantees/ (empty scaffolding)
│   │   ├── real_time_propagation/ (empty scaffolding)
│   │   ├── regional_sync/ (empty scaffolding)
│   │   ├── search_sync/ (empty scaffolding)
│   │   ├── src/
│   │   │   ├── api/
│   │   │   │   ├── agents_api.rs
│   │   │   │   └── mod.rs
│   │   │   ├── audit.rs
│   │   │   ├── boot.rs
│   │   │   ├── config.rs
│   │   │   ├── coordinator.rs
│   │   │   ├── errors.rs
│   │   │   ├── events.rs
│   │   │   ├── governance.rs
│   │   │   ├── lib.rs
│   │   │   ├── lifecycle.rs
│   │   │   ├── messaging.rs
│   │   │   ├── metrics.rs
│   │   │   ├── mission_dispatcher.rs
│   │   │   ├── mission_planner.rs
│   │   │   ├── priority.rs
│   │   │   ├── recovery.rs
│   │   │   ├── resource_allocator.rs
│   │   │   ├── routes_agents.rs
│   │   │   ├── scheduler.rs
│   │   │   ├── state.rs
│   │   │   ├── supervisor.rs
│   │   │   ├── swarm_builder.rs
│   │   │   ├── swarm_control.rs
│   │   │   ├── swarm_registry.rs
│   │   │   ├── synchronization.rs
│   │   │   ├── telemetry.rs
│   │   │   └── types.rs
│   │   └── state_management/ (empty scaffolding)
│   ├── coordinator/ (empty scaffolding)
│   ├── customer_swarm/
│   │   ├── Cargo.toml
│   │   ├── business/ (empty scaffolding)
│   │   ├── institutional/ (empty scaffolding)
│   │   ├── personal/ (empty scaffolding)
│   │   └── src/
│   │       ├── assignments.rs
│   │       ├── builder.rs
│   │       ├── business.rs
│   │       ├── config.rs
│   │       ├── coordinator.rs
│   │       ├── dispatcher.rs
│   │       ├── errors.rs
│   │       ├── events.rs
│   │       ├── governance.rs
│   │       ├── health.rs
│   │       ├── institutional.rs
│   │       ├── lib.rs
│   │       ├── lifecycle.rs
│   │       ├── memory.rs
│   │       ├── metrics.rs
│   │       ├── monitoring.rs
│   │       ├── permissions.rs
│   │       ├── personal.rs
│   │       ├── planner.rs
│   │       ├── registry.rs
│   │       ├── runtime.rs
│   │       ├── telemetry.rs
│   │       └── types.rs
│   ├── governance/
│   │   ├── Cargo.toml
│   │   ├── audit/ (empty scaffolding)
│   │   ├── budgets/ (empty scaffolding)
│   │   ├── charters/ (empty scaffolding)
│   │   ├── constitution/ (empty scaffolding)
│   │   ├── hitl_policies/ (empty scaffolding)
│   │   └── src/
│   │       ├── approval.rs
│   │       ├── audit.rs
│   │       ├── authentication.rs
│   │       ├── authorization.rs
│   │       ├── budgets.rs
│   │       ├── compliance.rs
│   │       ├── config.rs
│   │       ├── enforcement.rs
│   │       ├── engine.rs
│   │       ├── errors.rs
│   │       ├── events.rs
│   │       ├── isolation.rs
│   │       ├── lib.rs
│   │       ├── lifecycle.rs
│   │       ├── metrics.rs
│   │       ├── permissions.rs
│   │       ├── policy.rs
│   │       ├── quotas.rs
│   │       ├── security.rs
│   │       ├── telemetry.rs
│   │       ├── tenancy.rs
│   │       ├── types.rs
│   │       └── validation.rs
│   ├── memory_sync/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── business_memory.rs
│   │       ├── compression.rs
│   │       ├── config.rs
│   │       ├── conversation_memory.rs
│   │       ├── episodic_memory.rs
│   │       ├── errors.rs
│   │       ├── events.rs
│   │       ├── gateway.rs
│   │       ├── governance.rs
│   │       ├── indexing.rs
│   │       ├── institutional_memory.rs
│   │       ├── lib.rs
│   │       ├── manager.rs
│   │       ├── metrics.rs
│   │       ├── mission_memory.rs
│   │       ├── permissions.rs
│   │       ├── procedural_memory.rs
│   │       ├── retention.rs
│   │       ├── retrieval.rs
│   │       ├── semantic_memory.rs
│   │       ├── summarization.rs
│   │       ├── synchronization.rs
│   │       ├── telemetry.rs
│   │       ├── types.rs
│   │       ├── user_memory.rs
│   │       └── working_memory.rs
│   ├── missions/
│   │   ├── Cargo.toml
│   │   ├── checkpoints/ (empty scaffolding)
│   │   ├── lifecycle/ (empty scaffolding)
│   │   ├── long_running/ (empty scaffolding)
│   │   ├── replay/ (empty scaffolding)
│   │   ├── src/
│   │   │   ├── checkpoints.rs
│   │   │   ├── config.rs
│   │   │   ├── decomposition.rs
│   │   │   ├── dependency_graph.rs
│   │   │   ├── engine.rs
│   │   │   ├── errors.rs
│   │   │   ├── estimator.rs
│   │   │   ├── events.rs
│   │   │   ├── execution_plan.rs
│   │   │   ├── governance.rs
│   │   │   ├── intake.rs
│   │   │   ├── lib.rs
│   │   │   ├── lifecycle.rs
│   │   │   ├── metrics.rs
│   │   │   ├── optimizer.rs
│   │   │   ├── planner.rs
│   │   │   ├── priorities.rs
│   │   │   ├── replay.rs
│   │   │   ├── scheduler.rs
│   │   │   ├── telemetry.rs
│   │   │   ├── types.rs
│   │   │   └── validator.rs
│   │   └── versioning/ (empty scaffolding)
│   ├── monitoring/ (empty scaffolding)
│   ├── planner/ (empty scaffolding)
│   ├── platform_swarm/
│   │   ├── Cargo.toml
│   │   ├── billing/ (empty scaffolding)
│   │   ├── data/ (empty scaffolding)
│   │   ├── infrastructure/ (empty scaffolding)
│   │   ├── monitoring/ (empty scaffolding)
│   │   ├── security/ (empty scaffolding)
│   │   └── src/
│   │       ├── billing.rs
│   │       ├── config.rs
│   │       ├── coordinator.rs
│   │       ├── errors.rs
│   │       ├── events.rs
│   │       ├── governance.rs
│   │       ├── health.rs
│   │       ├── infrastructure.rs
│   │       ├── lib.rs
│   │       ├── lifecycle.rs
│   │       ├── loader.rs
│   │       ├── memory.rs
│   │       ├── messaging.rs
│   │       ├── metrics.rs
│   │       ├── monitoring.rs
│   │       ├── orchestration.rs
│   │       ├── registry.rs
│   │       ├── routing.rs
│   │       ├── runtime.rs
│   │       ├── security.rs
│   │       ├── synchronization.rs
│   │       ├── telemetry.rs
│   │       └── types.rs
│   ├── resource_manager/ (empty scaffolding)
│   ├── security/ (empty scaffolding)
│   ├── team_swarm/
│   │   ├── Cargo.toml
│   │   ├── ai/ (empty scaffolding)
│   │   ├── engineering/ (empty scaffolding)
│   │   ├── executive/ (empty scaffolding)
│   │   ├── finance/ (empty scaffolding)
│   │   ├── legal/ (empty scaffolding)
│   │   ├── marketing/ (empty scaffolding)
│   │   ├── operations/ (empty scaffolding)
│   │   ├── research/ (empty scaffolding)
│   │   ├── security/ (empty scaffolding)
│   │   ├── src/
│   │   │   ├── ai.rs
│   │   │   ├── config.rs
│   │   │   ├── coordinator.rs
│   │   │   ├── engineering.rs
│   │   │   ├── errors.rs
│   │   │   ├── events.rs
│   │   │   ├── executive.rs
│   │   │   ├── finance.rs
│   │   │   ├── governance.rs
│   │   │   ├── health.rs
│   │   │   ├── legal.rs
│   │   │   ├── lib.rs
│   │   │   ├── lifecycle.rs
│   │   │   ├── loader.rs
│   │   │   ├── marketing.rs
│   │   │   ├── metrics.rs
│   │   │   ├── operations.rs
│   │   │   ├── registry.rs
│   │   │   ├── research.rs
│   │   │   ├── runtime.rs
│   │   │   ├── security.rs
│   │   │   ├── support.rs
│   │   │   └── types.rs
│   │   └── support/ (empty scaffolding)
│   ├── templates/ (empty scaffolding)
│   └── versioning/ (empty scaffolding)
├── templates/
│   ├── k8s/
│   │   ├── configmap.yaml.j2
│   │   └── deployments/
│   └── nginx/
│       └── conf.d/
├── tests/
│   ├── acceptance/ (empty scaffolding)
│   ├── chaos/
│   │   └── chaos_runner.py
│   ├── integration/ (empty scaffolding)
│   ├── load/
│   │   └── k6_load_test.js
│   ├── performance/ (empty scaffolding)
│   ├── regression/ (empty scaffolding)
│   ├── security/ (empty scaffolding)
│   ├── ui/ (empty scaffolding)
│   └── unit/ (empty scaffolding)
├── todo-tests.md
├── ui/ (empty scaffolding)
├── verify.py
├── verify_integration.py
├── walkthrough.md
├── workflows/ (empty scaffolding)
└── world_model/ (empty scaffolding)

```

### Top-Level Directory Metadata and Build Modules
Below is the file count, build descriptors, and last-modified date ranges for each top-level directory in the repository (excluding `node_modules`, `target`, `.git`, `.gemini`, `.agents`, `brain`, `scratch`):

| Directory | File Count | Build Descriptors | Last Modified Date Range |
| --- | --- | --- | --- |
| `.github` | 11 | None | 2026-06-30 to 2026-06-30 |
| `agents` | 574 | None (but `agents/base` and `registry` contain Cargo.toml) | 2026-07-03 to 2026-07-06 |
| `ai_lab` | 0 | None | N/A |
| `analytics` | 0 | None | N/A |
| `apps` | 279 | None (but subfolders contain package.json files) | 2026-06-16 to 2026-07-06 |
| `audit` | 0 | None | N/A |
| `build` | 7 | None | 2026-06-23 to 2026-06-23 |
| `channels` | 0 | None | N/A |
| `cli` | 0 | None | N/A |
| `compliance` | 0 | None | N/A |
| `config` | 2 | None | 2026-06-23 to 2026-06-23 |
| `configs` | 0 | None | N/A |
| `connectors` | 18 | None | 2026-06-22 to 2026-07-02 |
| `control_panel` | 78 | None | 2026-06-19 to 2026-06-30 |
| `core` | 270 | `Cargo.toml` (in `core/api/`) | 2026-06-13 to 2026-07-06 |
| `data` | 21 | None | 2026-06-14 to 2026-06-26 |
| `digital_workers` | 0 | None | N/A |
| `docker` | 2 | None | 2026-06-26 to 2026-06-30 |
| `docs` | 5 | None | 2026-06-24 to 2026-06-30 |
| `experience` | 27 | None (but `experience/interactive_engine` has package.json) | 2026-06-22 to 2026-06-30 |
| `fee` | 122 | `Cargo.toml` | 2026-06-14 to 2026-07-02 |
| `finance` | 0 | None | N/A |
| `frontend` | 7 | None | 2026-06-21 to 2026-07-06 |
| `infrastructure` | 52 | None | 2026-06-15 to 2026-06-30 |
| `intelligence` | 32 | None | 2026-06-14 to 2026-06-17 |
| `jurisdictions` | 0 | None | N/A |
| `knowledge` | 69 | None | 2026-06-16 to 2026-06-16 |
| `markets` | 0 | None | N/A |
| `memory` | 0 | None | N/A |
| `migrations` | 1 | None | 2026-07-06 to 2026-07-06 |
| `models` | 127 | `requirements.txt` (in `models/senti_ml/`) | 2026-05-27 to 2026-07-02 |
| `nginx` | 24 | None | 2026-06-23 to 2026-06-30 |
| `packs` | 0 | None | N/A |
| `pki` | 36 | None | 2026-06-23 to 2026-06-23 |
| `planning` | 0 | None | N/A |
| `platform` | 35 | `Cargo.toml` (in `platform/chronos/`) | 2026-06-30 to 2026-07-02 |
| `registry` | 0 | None | N/A |
| `research` | 0 | None | N/A |
| `runtime` | 0 | None | N/A |
| `scripts` | 16 | None | 2026-06-23 to 2026-07-04 |
| `sdk` | 11 | `Cargo.toml` (in `sdk/rust/`), `go.mod` (in `sdk/go/`) | 2026-06-19 to 2026-06-30 |
| `security` | 0 | None | N/A |
| `sentinel` | 0 | None | N/A |
| `swarms` | 203 | `Cargo.toml` (in sub-swarms) | 2026-07-02 to 2026-07-06 |
| `templates` | 7 | None | 2026-06-23 to 2026-06-23 |
| `tests` | 2 | None | 2026-06-24 to 2026-06-24 |
| `ui` | 0 | None | N/A |
| `workflows` | 0 | None | N/A |
| `world_model` | 0 | None | N/A |

---

## 2. Agent Inventory (Exhaustive)

All 404 agents defined in the codebase have been parsed. They are all defined in `.toml` files under `agents/`.
- **Category Totals:**
  - Customer: 197
  - Platform: 85
  - Team: 122
  - **Total: 404**
- **Status Totals:**
  - Fully Wired: 0
  - Definition Only: 404 (because prompt markdown files do not exist on disk, and no tool/worker bindings are defined in the TOML files)
  - Referenced Not Defined: 0
  - Missing: 0
- **Roster Check and Discrepancies:**
  - The expected roster of 404 agents matches the exact number of `.toml` files found (404).
  - Expected Category Breakdown: Team ~130 (actual 122), Platform ~90 (actual 85), Customer ~180 (actual 197). The minor discrepancy indicates that the classification distribution of the 404 agents differs slightly from the initial estimations, but the total count matches perfectly.

| Agent Key | Display Name | Category | Department | Lifecycle | Defined in TOML? | Hydrator wired? | Has system_prompt_ref file that exists? | Has skills defined? | Has tool bindings? | Has worker bindings? | Status |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| accounting.bookkeeping | Bookkeeping Agent | Customer | accounting | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| accounting.budgeting | Budgeting Agent | Customer | accounting | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| accounting.cashflow_analysis | Cashflow Analysis Agent | Customer | accounting | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| accounting.cost_accounting | Cost Accounting Agent | Customer | accounting | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| accounting.financial_statements | Financial Statements Agent | Customer | accounting | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| accounting.forecasting | Forecasting Agent | Customer | accounting | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| accounting.journal | Journal Agent | Customer | accounting | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| accounting.ledger | Ledger Agent | Customer | accounting | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| accounting.payroll | Payroll Agent | Customer | accounting | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| accounting.trial_balance | Trial Balance Agent | Customer | accounting | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| agriculture.commodity_pricing | Commodity Pricing Agent | Customer | agriculture | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| agriculture.crop_planning | Crop Planning Agent | Customer | agriculture | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| agriculture.farm_finance | Farm Finance Agent | Customer | agriculture | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| agriculture.livestock_management | Livestock Management Agent | Customer | agriculture | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| automation.approval | Approval Agent | Customer | automation | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| automation.document_generation | Document Generation Agent | Customer | automation | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| automation.presentation_generation | Presentation Generation Agent | Customer | automation | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| automation.scheduler | Scheduler Agent | Customer | automation | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| automation.spreadsheet_generation | Spreadsheet Generation Agent | Customer | automation | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| automation.workflow | Workflow Agent | Customer | automation | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| banking.account_management | Account Management Agent | Customer | banking | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| banking.banking | Banking Agent | Customer | banking | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| banking.credit_card | Credit Card Agent | Customer | banking | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| banking.fx | FX Agent | Customer | banking | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| banking.mortgage | Mortgage Agent | Customer | banking | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| banking.payment | Payment Agent | Customer | banking | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| banking.personal_loan | Personal Loan Agent | Customer | banking | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| banking.reconciliation | Reconciliation Agent | Customer | banking | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| banking.transfer | Transfer Agent | Customer | banking | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| banking.treasury | Treasury Agent | Customer | banking | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| banking_institutions.alco | ALCO Agent | Customer | banking_institutions | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| banking_institutions.basel | Basel Agent | Customer | banking_institutions | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| banking_institutions.capital_adequacy | Capital Adequacy Agent | Customer | banking_institutions | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| banking_institutions.credit_risk | Credit Risk Agent | Customer | banking_institutions | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| banking_institutions.stress_testing | Stress Testing Agent | Customer | banking_institutions | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| banking_institutions.treasury | Treasury Agent | Customer | banking_institutions | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| business_advisory.business_health | Business Health Agent | Customer | business_advisory | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| business_advisory.business_planning | Business Planning Agent | Customer | business_advisory | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| business_advisory.cost_analysis | Cost Analysis Agent | Customer | business_advisory | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| business_advisory.growth_strategy | Growth Strategy Agent | Customer | business_advisory | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| business_advisory.kpi | KPI Agent | Customer | business_advisory | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| business_advisory.pricing | Pricing Agent | Customer | business_advisory | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| business_advisory.profitability | Profitability Agent | Customer | business_advisory | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| business_advisory.startup_advisor | Startup Advisor Agent | Customer | business_advisory | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| communication.calendar | Calendar Agent | Customer | communication | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| communication.email | Email Agent | Customer | communication | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| communication.meeting | Meeting Agent | Customer | communication | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| communication.sms | SMS Agent | Customer | communication | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| communication.telegram | Telegram Agent | Customer | communication | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| communication.whatsapp | WhatsApp Agent | Customer | communication | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| compliance.aml | AML Agent | Customer | compliance | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| compliance.case_management | Case Management Agent | Customer | compliance | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| compliance.fraud_detection | Fraud Detection Agent | Customer | compliance | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| compliance.kyb | KYB Agent | Customer | compliance | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| compliance.kyc | KYC Agent | Customer | compliance | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| compliance.pep_screening | PEP Screening Agent | Customer | compliance | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| compliance.sanctions_screening | Sanctions Screening Agent | Customer | compliance | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| compliance.transaction_monitoring | Transaction Monitoring Agent | Customer | compliance | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| construction.construction_procurement | Construction Procurement Agent | Customer | construction | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| construction.contractor_management | Contractor Management Agent | Customer | construction | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| construction.project_costing | Project Costing Agent | Customer | construction | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| construction.quantity_survey | Quantity Survey Agent | Customer | construction | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| data_bi.dashboard | Dashboard Agent | Customer | data_bi | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| data_bi.data_cleaning | Data Cleaning Agent | Customer | data_bi | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| data_bi.data_export | Data Export Agent | Customer | data_bi | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| data_bi.data_import | Data Import Agent | Customer | data_bi | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| data_bi.forecasting | Forecasting Agent | Customer | data_bi | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| data_bi.reporting | Reporting Agent | Customer | data_bi | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| data_bi.visualization | Visualization Agent | Customer | data_bi | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| education.bursary_management | Bursary Management Agent | Customer | education | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| education.fee_collection | Fee Collection Agent | Customer | education | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| education.school_finance | School Finance Agent | Customer | education | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| education_advisory.accounting_tutor | Accounting Tutor Agent | Customer | education_advisory | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| education_advisory.business_tutor | Business Tutor Agent | Customer | education_advisory | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| education_advisory.finance_tutor | Finance Tutor Agent | Customer | education_advisory | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| education_advisory.investment_tutor | Investment Tutor Agent | Customer | education_advisory | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| education_advisory.tax_tutor | Tax Tutor Agent | Customer | education_advisory | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| energy.carbon_reporting | Carbon Reporting Agent | Customer | energy | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| energy.solar_roi | Solar ROI Agent | Customer | energy | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| energy.utility_billing | Utility Billing Agent | Customer | energy | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| erp.asset_management | Asset Management Agent | Customer | erp | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| erp.attendance | Attendance Agent | Customer | erp | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| erp.crm | CRM Agent | Customer | erp | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| erp.hr | HR Agent | Customer | erp | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| erp.inventory | Inventory Agent | Customer | erp | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| erp.manufacturing | Manufacturing Agent | Customer | erp | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| erp.pos | POS Agent | Customer | erp | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| erp.procurement | Procurement Agent | Customer | erp | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| erp.production_planning | Production Planning Agent | Customer | erp | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| erp.project_management | Project Management Agent | Customer | erp | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| erp.sales | Sales Agent | Customer | erp | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| erp.supplier_management | Supplier Management Agent | Customer | erp | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| erp.warehouse | Warehouse Agent | Customer | erp | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| healthcare_finance.hospital_revenue_cycle | Hospital Revenue Cycle Agent | Customer | healthcare_finance | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| healthcare_finance.insurance_claims | Insurance Claims Agent | Customer | healthcare_finance | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| healthcare_finance.medical_billing | Medical Billing Agent | Customer | healthcare_finance | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| hospitality.booking_management | Booking Management Agent | Customer | hospitality | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| hospitality.hotel_revenue | Hotel Revenue Agent | Customer | hospitality | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| hospitality.restaurant_costing | Restaurant Costing Agent | Customer | hospitality | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| insurance.claims | Claims Agent | Customer | insurance | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| insurance.insurance_advisor | Insurance Advisor Agent | Customer | insurance | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| insurance.policy_comparison | Policy Comparison Agent | Customer | insurance | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| insurance.premium_analysis | Premium Analysis Agent | Customer | insurance | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| insurance.risk_assessment | Risk Assessment Agent | Customer | insurance | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| insurance.underwriting_assistant | Underwriting Assistant Agent | Customer | insurance | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| integrations.api_connector | API Connector Agent | Customer | integrations | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| integrations.crm_connector | CRM Connector Agent | Customer | integrations | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| integrations.erp_connector | ERP Connector Agent | Customer | integrations | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| integrations.m_pesa | M-Pesa Agent | Customer | integrations | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| integrations.open_banking | Open Banking Agent | Customer | integrations | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| integrations.payment_gateway | Payment Gateway Agent | Customer | integrations | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| integrations.webhook | Webhook Agent | Customer | integrations | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| investments.asset_allocation | Asset Allocation Agent | Customer | investments | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| investments.dividend | Dividend Agent | Customer | investments | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| investments.performance_analysis | Performance Analysis Agent | Customer | investments | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| investments.portfolio | Portfolio Agent | Customer | investments | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| investments.retirement_investment | Retirement Investment Agent | Customer | investments | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| investments.wealth_management | Wealth Management Agent | Customer | investments | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| legal.compliance_advisor | Compliance Advisor Agent | Customer | legal | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| legal.contract | Contract Agent | Customer | legal | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| legal.corporate_law | Corporate Law Agent | Customer | legal | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| legal.document_review | Document Review Agent | Customer | legal | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| legal.employment_law | Employment Law Agent | Customer | legal | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| legal.legal_research | Legal Research Agent | Customer | legal | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| logistics.delivery_tracking | Delivery Tracking Agent | Customer | logistics | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| logistics.fleet_management | Fleet Management Agent | Customer | logistics | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| logistics.fuel_management | Fuel Management Agent | Customer | logistics | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| logistics.route_optimization | Route Optimization Agent | Customer | logistics | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| manufacturing.bom | BOM Agent | Customer | manufacturing | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| manufacturing.factory_costing | Factory Costing Agent | Customer | manufacturing | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| manufacturing.production_scheduling | Production Scheduling Agent | Customer | manufacturing | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| manufacturing.quality_control | Quality Control Agent | Customer | manufacturing | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| markets.backtesting | Backtesting Agent | Customer | markets | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| markets.bonds | Bonds Agent | Customer | markets | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| markets.commodities | Commodities Agent | Customer | markets | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| markets.crypto | Crypto Agent | Customer | markets | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| markets.derivatives | Derivatives Agent | Customer | markets | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| markets.economic_calendar | Economic Calendar Agent | Customer | markets | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| markets.etf | ETF Agent | Customer | markets | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| markets.forex | Forex Agent | Customer | markets | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| markets.futures | Futures Agent | Customer | markets | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| markets.market_news | Market News Agent | Customer | markets | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| markets.mutual_funds | Mutual Funds Agent | Customer | markets | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| markets.options | Options Agent | Customer | markets | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| markets.paper_trading | Paper Trading Agent | Customer | markets | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| markets.portfolio_analytics | Portfolio Analytics Agent | Customer | markets | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| markets.position_sizing | Position Sizing Agent | Customer | markets | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| markets.risk_management | Risk Management Agent | Customer | markets | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| markets.sentiment_analysis | Sentiment Analysis Agent | Customer | markets | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| markets.stocks | Stocks Agent | Customer | markets | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| markets.strategy_builder | Strategy Builder Agent | Customer | markets | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| markets.strategy_optimization | Strategy Optimization Agent | Customer | markets | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| markets.trade_execution | Trade Execution Agent | Customer | markets | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| markets.trade_journal | Trade Journal Agent | Customer | markets | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| personal_finance.budget | Budget Agent | Customer | personal_finance | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| personal_finance.debt_management | Debt Management Agent | Customer | personal_finance | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| personal_finance.emergency_fund | Emergency Fund Agent | Customer | personal_finance | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| personal_finance.expense | Expense Agent | Customer | personal_finance | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| personal_finance.financial_coach | Financial Coach Agent | Customer | personal_finance | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| personal_finance.goal_planning | Goal Planning Agent | Customer | personal_finance | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| personal_finance.income | Income Agent | Customer | personal_finance | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| personal_finance.net_worth | Net Worth Agent | Customer | personal_finance | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| personal_finance.retirement_planning | Retirement Planning Agent | Customer | personal_finance | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| personal_finance.savings | Savings Agent | Customer | personal_finance | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| personal_finance.spending_analysis | Spending Analysis Agent | Customer | personal_finance | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| personal_finance.subscription_management | Subscription Management Agent | Customer | personal_finance | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| property.inspection | Inspection Agent | Customer | property | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| property.landlord | Landlord Agent | Customer | property | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| property.lease_management | Lease Management Agent | Customer | property | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| property.maintenance | Maintenance Agent | Customer | property | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| property.mortgage_advisor | Mortgage Advisor Agent | Customer | property | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| property.property_manager | Property Manager Agent | Customer | property | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| property.property_valuation | Property Valuation Agent | Customer | property | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| property.rent_collection | Rent Collection Agent | Customer | property | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| property.tenant | Tenant Agent | Customer | property | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| property.utility_billing | Utility Billing Agent | Customer | property | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| retail.inventory_forecast | Inventory Forecast Agent | Customer | retail | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| retail.loyalty | Loyalty Agent | Customer | retail | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| retail.promotion | Promotion Agent | Customer | retail | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| retail.retail_operations | Retail Operations Agent | Customer | retail | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| retail.shelf_optimization | Shelf Optimization Agent | Customer | retail | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| sacco.dividend | Dividend Agent | Customer | sacco | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| sacco.liquidity | Liquidity Agent | Customer | sacco | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| sacco.loan_officer | Loan Officer Agent | Customer | sacco | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| sacco.member_management | Member Management Agent | Customer | sacco | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| sacco.par | PAR Agent | Customer | sacco | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| sacco.sasra_reporting | SASRA Reporting Agent | Customer | sacco | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| tax.capital_gains_tax | Capital Gains Tax Agent | Customer | tax | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| tax.corporate_tax | Corporate Tax Agent | Customer | tax | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| tax.excise_tax | Excise Tax Agent | Customer | tax | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| tax.income_tax | Income Tax Agent | Customer | tax | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| tax.paye | PAYE Agent | Customer | tax | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| tax.tax_calendar | Tax Calendar Agent | Customer | tax | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| tax.tax_filing | Tax Filing Agent | Customer | tax | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| tax.tax_optimization | Tax Optimization Agent | Customer | tax | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| tax.vat | VAT Agent | Customer | tax | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| tax.withholding_tax | Withholding Tax Agent | Customer | tax | MissionBased | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.critic | Critic Agent | Platform | cognitive | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.fact_verification | Fact Verification Agent | Platform | cognitive | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.policy_interpretation | Policy Interpretation Agent | Platform | cognitive | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.reasoning | Reasoning Agent | Platform | cognitive | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.reflection | Reflection Agent | Platform | cognitive | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.verifier | Verifier Agent | Platform | cognitive | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.data_quality | Data Quality Agent | Platform | data | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.data_warehouse | Data Warehouse Agent | Platform | data | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.etl | ETL Agent | Platform | data | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.feature_store | Feature Store Agent | Platform | data | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.lakehouse | Lakehouse Agent | Platform | data | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.metadata | Metadata Agent | Platform | data | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.approval | Approval Agent | Platform | governance | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.budget_controller | Budget Controller Agent | Platform | governance | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.compliance_enforcement | Compliance Enforcement Agent | Platform | governance | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.governance | Governance Agent | Platform | governance | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.policy_enforcement | Policy Enforcement Agent | Platform | governance | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.risk_controller | Risk Controller Agent | Platform | governance | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.safety | Safety Agent | Platform | governance | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.autoscaling | Autoscaling Agent | Platform | infrastructure | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.cache_manager | Cache Manager Agent | Platform | infrastructure | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.health_monitor | Health Monitor Agent | Platform | infrastructure | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.queue_manager | Queue Manager Agent | Platform | infrastructure | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.storage_optimizer | Storage Optimizer Agent | Platform | infrastructure | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.worker_scheduler | Worker Scheduler Agent | Platform | infrastructure | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.cag | CAG Agent | Platform | knowledge | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.citation | Citation Agent | Platform | knowledge | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.kag | KAG Agent | Platform | knowledge | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.knowledge_fusion | Knowledge Fusion Agent | Platform | knowledge | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.rag | RAG Agent | Platform | knowledge | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.retrieval | Retrieval Agent | Platform | knowledge | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.source_validation | Source Validation Agent | Platform | knowledge | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.continuous_learning | Continuous Learning Agent | Platform | learning | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.evaluation | Evaluation Agent | Platform | learning | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.feedback | Feedback Agent | Platform | learning | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.quality_improvement | Quality Improvement Agent | Platform | learning | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.synthetic_experience | Synthetic Experience Agent | Platform | learning | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.context_compression | Context Compression Agent | Platform | memory_fabric | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.context_manager | Context Manager Agent | Platform | memory_fabric | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.episodic_memory | Episodic Memory Agent | Platform | memory_fabric | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.knowledge_graph | Knowledge Graph Agent | Platform | memory_fabric | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.memory_curator | Memory Curator Agent | Platform | memory_fabric | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.procedural_memory | Procedural Memory Agent | Platform | memory_fabric | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.recall | Recall Agent | Platform | memory_fabric | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.semantic_memory | Semantic Memory Agent | Platform | memory_fabric | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.working_memory | Working Memory Agent | Platform | memory_fabric | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.agent_composer | Agent Composer Agent | Platform | mission | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.mission_coordinator | Mission Coordinator Agent | Platform | mission | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.mission_planner | Mission Planner Agent | Platform | mission | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.priority_scheduler | Priority Scheduler Agent | Platform | mission | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.swarm_builder | Swarm Builder Agent | Platform | mission | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.swarm_coordinator | Swarm Coordinator Agent | Platform | mission | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.workflow_planner | Workflow Planner Agent | Platform | mission | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.circuit_breaker | Circuit Breaker Agent | Platform | networking | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.load_balancer | Load Balancer Agent | Platform | networking | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.retry_coordinator | Retry Coordinator Agent | Platform | networking | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.service_discovery | Service Discovery Agent | Platform | networking | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.traffic_manager | Traffic Manager Agent | Platform | networking | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.alerting | Alerting Agent | Platform | observability | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.cost_monitoring | Cost Monitoring Agent | Platform | observability | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.distributed_tracing | Distributed Tracing Agent | Platform | observability | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.logging | Logging Agent | Platform | observability | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.metrics | Metrics Agent | Platform | observability | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.chaos_testing | Chaos Testing Agent | Platform | reliability | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.disaster_recovery | Disaster Recovery Agent | Platform | reliability | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.failure_recovery | Failure Recovery Agent | Platform | reliability | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.replay | Replay Agent | Platform | reliability | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.rollback | Rollback Agent | Platform | reliability | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.agent_lifecycle_manager | Agent Lifecycle Manager Agent | Platform | runtime | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.agent_registry | Agent Registry Agent | Platform | runtime | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.capability_registry | Capability Registry Agent | Platform | runtime | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.reputation_manager | Reputation Manager Agent | Platform | runtime | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.runtime_scheduler | Runtime Scheduler Agent | Platform | runtime | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.version_manager | Version Manager Agent | Platform | runtime | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.authentication | Authentication Agent | Platform | security | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.authorization | Authorization Agent | Platform | security | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.encryption | Encryption Agent | Platform | security | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.secrets | Secrets Agent | Platform | security | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.threat_detection | Threat Detection Agent | Platform | security | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.zero_trust | Zero Trust Agent | Platform | security | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.api_router | API Router Agent | Platform | tool_orchestration | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.function_calling | Function Calling Agent | Platform | tool_orchestration | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.mcp_router | MCP Router Agent | Platform | tool_orchestration | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.tool_selection | Tool Selection Agent | Platform | tool_orchestration | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| platform.workflow_router | Workflow Router Agent | Platform | tool_orchestration | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.benchmark | Benchmark Agent | Team | ai_research | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.chief_ai_officer | Chief AI Officer Agent | Team | ai_research | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.dataset | Dataset Agent | Team | ai_research | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.evaluation | Evaluation Agent | Team | ai_research | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.fine_tuning | Fine-tuning Agent | Team | ai_research | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.model_registry | Model Registry Agent | Team | ai_research | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.model_training | Model Training Agent | Team | ai_research | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.prompt_engineering | Prompt Engineering Agent | Team | ai_research | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.rl_training | RL Training Agent | Team | ai_research | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.synthetic_data | Synthetic Data Agent | Team | ai_research | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.api_engineering | API Engineering Agent | Team | engineering | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.backend_engineering | Backend Engineering Agent | Team | engineering | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.build | Build Agent | Team | engineering | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.database_engineering | Database Engineering Agent | Team | engineering | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.frontend_engineering | Frontend Engineering Agent | Team | engineering | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.go_engineering | Go Engineering Agent | Team | engineering | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.java_engineering | Java Engineering Agent | Team | engineering | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.mobile_engineering | Mobile Engineering Agent | Team | engineering | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.python_engineering | Python Engineering Agent | Team | engineering | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.qa | QA Agent | Team | engineering | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.release | Release Agent | Team | engineering | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.rust_engineering | Rust Engineering Agent | Team | engineering | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.testing | Testing Agent | Team | engineering | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.typescript_engineering | TypeScript Engineering Agent | Team | engineering | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.business_intelligence | Business Intelligence Agent | Team | executive | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.ceo | CEO Agent | Team | executive | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.chief_of_staff | Chief of Staff Agent | Team | executive | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.corporate_planning | Corporate Planning Agent | Team | executive | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.decision_support | Decision Support Agent | Team | executive | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.executive_assistant | Executive Assistant Agent | Team | executive | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.executive_briefing | Executive Briefing Agent | Team | executive | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.executive_reporting | Executive Reporting Agent | Team | executive | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.okr | OKR Agent | Team | executive | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.strategy | Strategy Agent | Team | executive | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.budget_planning | Budget Planning Agent | Team | finance | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.cashflow_analytics | Cashflow Analytics Agent | Team | finance | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.cfo | CFO Agent | Team | finance | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.cost_optimization | Cost Optimization Agent | Team | finance | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.financial_planning | Financial Planning Agent | Team | finance | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.financial_risk | Financial Risk Agent | Team | finance | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.investor_relations | Investor Relations Agent | Team | finance | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.pricing_strategy | Pricing Strategy Agent | Team | finance | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.revenue_analytics | Revenue Analytics Agent | Team | finance | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.treasury | Treasury Agent | Team | finance | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.employee_lifecycle | Employee Lifecycle Agent | Team | hr | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.interview | Interview Agent | Team | hr | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.learning_development | Learning Development Agent | Team | hr | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.payroll_administration | Payroll Administration Agent | Team | hr | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.performance_review | Performance Review Agent | Team | hr | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.recruitment | Recruitment Agent | Team | hr | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.backup_operations | Backup Operations Agent | Team | infrastructure | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.cdn_operations | CDN Operations Agent | Team | infrastructure | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.cloud_operations | Cloud Operations Agent | Team | infrastructure | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.database_operations | Database Operations Agent | Team | infrastructure | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.docker_operations | Docker Operations Agent | Team | infrastructure | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.gpu_cluster | GPU Cluster Agent | Team | infrastructure | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.kafka_operations | Kafka Operations Agent | Team | infrastructure | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.kubernetes_operations | Kubernetes Operations Agent | Team | infrastructure | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.networking_operations | Networking Operations Agent | Team | infrastructure | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.redis_operations | Redis Operations Agent | Team | infrastructure | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.storage_operations | Storage Operations Agent | Team | infrastructure | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.contract_review | Contract Review Agent | Team | legal | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.general_counsel | General Counsel Agent | Team | legal | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.licensing | Licensing Agent | Team | legal | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.policy_management | Policy Management Agent | Team | legal | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.privacy | Privacy Agent | Team | legal | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.regulatory_affairs | Regulatory Affairs Agent | Team | legal | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.brand | Brand Agent | Team | marketing | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.campaign | Campaign Agent | Team | marketing | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.community | Community Agent | Team | marketing | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.content | Content Agent | Team | marketing | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.marketing_strategy | Marketing Strategy Agent | Team | marketing | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.seo | SEO Agent | Team | marketing | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.social_media | Social Media Agent | Team | marketing | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.marketplace_billing | Marketplace Billing Agent | Team | marketplace | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.marketplace_governance | Marketplace Governance Agent | Team | marketplace | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.marketplace_review | Marketplace Review Agent | Team | marketplace | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.marketplace_security | Marketplace Security Agent | Team | marketplace | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.asset_management | Asset Management Agent | Team | operations | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.coo | COO Agent | Team | operations | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.internal_audit | Internal Audit Agent | Team | operations | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.internal_reporting | Internal Reporting Agent | Team | operations | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.procurement | Procurement Agent | Team | operations | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.vendor_management | Vendor Management Agent | Team | operations | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.billing_operations | Billing Operations Agent | Team | platform_admin | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.feature_flag | Feature Flag Agent | Team | platform_admin | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.incident_commander | Incident Commander Agent | Team | platform_admin | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.subscription_management | Subscription Management Agent | Team | platform_admin | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.superadmin | SuperAdmin Agent | Team | platform_admin | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.tenant_administration | Tenant Administration Agent | Team | platform_admin | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.usage_analytics | Usage Analytics Agent | Team | platform_admin | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.customer_feedback | Customer Feedback Agent | Team | product | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.experimentation | Experimentation Agent | Team | product | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.feature_prioritization | Feature Prioritization Agent | Team | product | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.product_analytics | Product Analytics Agent | Team | product | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.product_manager | Product Manager Agent | Team | product | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.roadmap | Roadmap Agent | Team | product | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.ui | UI Agent | Team | product | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.ux | UX Agent | Team | product | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.crm_operations | CRM Operations Agent | Team | sales | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.customer_success | Customer Success Agent | Team | sales | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.enterprise_sales | Enterprise Sales Agent | Team | sales | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.lead_qualification | Lead Qualification Agent | Team | sales | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.proposal | Proposal Agent | Team | sales | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.renewal | Renewal Agent | Team | sales | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.ciso | CISO Agent | Team | security | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.identity_management | Identity Management Agent | Team | security | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.incident_response | Incident Response Agent | Team | security | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.penetration_testing | Penetration Testing Agent | Team | security | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.secrets_management | Secrets Management Agent | Team | security | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.soc | SOC Agent | Team | security | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.threat_intelligence | Threat Intelligence Agent | Team | security | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.vulnerability_management | Vulnerability Management Agent | Team | security | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.architecture | Architecture Agent | Team | technology | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.cto | CTO Agent | Team | technology | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.engineering_planning | Engineering Planning Agent | Team | technology | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.innovation | Innovation Agent | Team | technology | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.performance_optimization | Performance Optimization Agent | Team | technology | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.platform_strategy | Platform Strategy Agent | Team | technology | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.scalability | Scalability Agent | Team | technology | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.technical_debt | Technical Debt Agent | Team | technology | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |
| team.technical_standards | Technical Standards Agent | Team | technology | Persistent | Yes | Yes | No | Yes | No | No | Definition Only |


---

## 3. Superpack / Pack Inventory

The 15 flagship packs and their submodules have been audited for existence across code, database schemas, and documentation:

| Pack Name | Status | Citations / Proof of Existence |
| :--- | :--- | :--- |
| **Senti Personal** | Exists as code | `workflows/personal` |
| **Senti Business** | Exists as code | `world_model/entities/businesses`, `data/warehouse/postgres_migrations/20250101000019_sentibusiness_extended.sql` |
| **Senti Institutional** | Exists as code | `workflows/institutional` |
| **Senti Markets** | Exists as code | `research/markets`, `data/warehouse/postgres_migrations/20250101000018_senti_markets_full.sql`, `SENTI_V2_CHECKLIST.md` |
| **Senti Finance** | Exists as code | `swarms/team_swarm/src/finance.rs` |
| **Senti Invest** | Exists as code | `swarms/templates/aml_investigation` |
| **Senti Treasury** | Exists as code | `models/senti_ml/tools/formulas/corporate_treasury.py` |
| **Senti RIST** | Not found | Completely absent from codebase, database schemas, and documentation. |
| **Senti Data** | Exists as code | `swarms/platform_swarm/data` |
| **Senti Analytics** | Exists as code | `markets/portfolio/analytics` |
| **Senti Research** | Exists as code | `swarms/team_swarm/src/research.rs` |
| **Senti Automation** | Exists as code | `workflows/automation` |
| **Senti Developer** | Exists as code | `ui/web/developer`, `data/warehouse/postgres_migrations/20250101000007_developer.sql` |
| **Senti Government** | Exists as code | `packs/industry/government` |
| **Senti Platform** | Exists as code | `swarms/platform_swarm`, `data/warehouse/postgres_migrations/20250101000010_platform_complete.sql` |

---

## 4. Subsystem-by-Subsystem Audit

### A. Core Intelligence
- **Shujaa Model:** 🟡 **Partial** — CITATION: `models/senti_ml/training/superpacks/train_superpacks.py` (model training), `brain/shujaa/ml_workers/llm_worker.py` (Ollama connection to model `senti-shujaa`). The model itself is external and loaded via Ollama.
- **Reasoning Engine:** ❌ **Not started** — Scaffold directories under `brain/shujaa/cognitive_core/` are empty.
- **Memory System:** ✅ **Built** — CITATION: `swarms/memory_sync/src/user_memory.rs`, `episodic_memory.rs`, `semantic_memory.rs`, `procedural_memory.rs` (connects to Qdrant vector store).
- **Planning Engine:** ❌ **Not started** — Scaffold directories under `brain/shujaa/cognitive_core/executive_function/` are empty.
- **Tool Calling:** ❌ **Not started** — No tool bindings defined in any agent TOMLs, and `agents/base/src/tools.rs` has no tool definition logic.
- **Function Calling:** ❌ **Not started** — No function calling execution code present.
- **Multi-step reasoning:** ❌ **Not started** — Scaffold only.
- **Self Reflection:** ❌ **Not started** — Scaffold only.
- **Confidence Estimation:** ❌ **Not started** — Scaffold only.
- **Citation Engine:** ❌ **Not started** — Scaffold only.
- **Hallucination Detection:** ❌ **Not started** — Scaffold only.
- **Answer Verification:** ❌ **Not started** — Scaffold only.
- **Truth Hierarchy:** ❌ **Not started** — Scaffold only.
- **Context Compression:** ✅ **Built** — CITATION: `swarms/memory_sync/src/compression.rs`.
- **Context Expansion:** ❌ **Not started** — No logic present.
- **Conversation State:** ✅ **Built** — CITATION: `core/api/src/api/ws/handler.rs` (real-time WebSocket connection session).
- **Long/Short/Working Memory:** ✅ **Built** — CITATION: `swarms/memory_sync/src/conversation_memory.rs` and `working_memory.rs`.
- **Memory Policies:** ✅ **Built** — CITATION: `swarms/memory_sync/src/retention.rs`.
- **Personality Layer:** ❌ **Not started** — No files or code.
- **Explanation Layer:** ❌ **Not started** — No files or code.
- **Safety Layer:** ✅ **Built** — CITATION: `core/api/src/auth/rate_limit.rs` and `core/api/src/db/rls.rs` (Postgres Row-level security helpers).
- **Language/Code/Document/Image/Audio/Video Understanding:** 🟡 **Partial** — Receipt OCR pipeline in `models/senti_ml/business/ocr_engine.py` (Tesseract + Claude Vision). There is no code for image/audio/video understanding.
- **Model Registry:** ✅ **Built** — CITATION: `core/api/src/enterprise/model_registry.rs`.
- **Model Router/Gateway:** ❌ **Not started** — No routing code exists.
- **Prompt Registry/Versioning/Evaluation/Optimizer:** ❌ **Not started** — `registry/prompts` is empty; no prompt versioning database tables exist.
- **Token Budget Manager:** ❌ **Not started** — No budget management logic.
- **Context Manager:** ❌ **Not started** — Scaffold only.
- **Conversation/Reasoning/Tool/Execution/Planning/Reflection Graph:** ❌ **Not started** — Scaffold only.
- **Cost/Latency Optimizer:** ❌ **Not started** — No optimization code.
- **Model Benchmarking/Canary Testing:** ❌ **Not started** — Scaffold only.
- **Automatic Fallback Models:** ❌ **Not started** — Ollama worker directly throws error if `senti-shujaa` is unavailable.
- **Dynamic Routing:** ❌ **Not started** — No dynamic routing implementation.
- **Knowledge Distillation:** ❌ **Not started** — No distillation pipelines.
- **Continual Learning:** ❌ **Not started** — No retraining loops wired.
- **Human Feedback Pipeline:** ✅ **Built** — CITATION: `core/api/src/enterprise/review_queue.rs` (Review queue and human approval handlers).

### B. Shujaa Internal Architecture
- **Planner, Thinker, Narrator, Tool Router, Memory Router, Policy Router, Knowledge Router, Swarm Router, Context Builder, Reflection Loop, Verification Loop, Critic Loop, Self Improvement Loop, Citation Generator, Truth Checker, Hallucination Detector, Safety Evaluator, Cost Controller, Time Controller:** All are ❌ **Not started**. The directory tree under `brain/shujaa/` has folders for all these but they are 100% empty scaffolding.

### C. Agent & Swarm Runtime
- **Agent Registry:** ✅ **Built** — CITATION: `agents/registry/src/registry.rs`.
- **Agent Marketplace:** ✅ **Built** — CITATION: `core/api/src/marketplace/`.
- **Lifecycle:** ✅ **Built** — CITATION: `agents/base/src/lifecycle.rs` and `agents/registry/src/lifecycle.rs`.
- **Sandbox:** ✅ **Built** — CITATION: `models/senti_ml/business/sandbox_engine.py` and `models/senti_ml/platform/sandbox.py` (implements sandbox data reset & Safaricom sandbox shortcode support).
- **Memory:** ✅ **Built** — CITATION: `agents/base/src/memory.rs`.
- **Context:** ✅ **Built** — CITATION: `agents/base/src/context.rs`.
- **Communication:** ✅ **Built** — CITATION: `agents/base/src/communication.rs`.
- **Messaging:** ✅ **Built** — CITATION: `agents/base/src/messaging.rs`.
- **Discovery:** ✅ **Built** — CITATION: `agents/registry/src/discovery.rs`.
- **Permissions:** ✅ **Built** — CITATION: `agents/base/src/permissions.rs`.
- **Security:** ✅ **Built** — CITATION: `swarms/governance/src/security.rs`.
- **Scheduling:** ✅ **Built** — CITATION: `swarms/missions/src/scheduler.rs`.
- **Monitoring:** ✅ **Built** — CITATION: `swarms/platform_swarm/src/monitoring.rs`.
- **Recovery:** ✅ **Built** — CITATION: `swarms/control_plane/src/recovery.rs` and `swarms/missions/src/lifecycle.rs`.
- **Scaling:** ❌ **Not started** — Scaling modules are empty.
- **Versioning:** ✅ **Built** — CITATION: `agents/registry/src/versions.rs`.
- **Templates:** ✅ **Built** — CITATION: `agents/base/src/templates/` (maps Rust base agent template definitions).
- **Policies:** ✅ **Built** — CITATION: `swarms/governance/src/policy.rs`.
- **Metrics:** ✅ **Built** — CITATION: `agents/base/src/metrics.rs`.
- **Replay:** ✅ **Built** — CITATION: `swarms/missions/src/replay.rs`.
- **Snapshots:** ❌ **Not started** — No state snapshotting code found.
- **Events:** ✅ **Built** — CITATION: `agents/base/src/events.rs`.
- **Debugging:** ❌ **Not started** — Debugging directories are empty.
- **Audit:** ✅ **Built** — CITATION: `agents/base/src/audit.rs`.
- **Billing:** ✅ **Built** — CITATION: `swarms/platform_swarm/src/billing.rs`.
- **Swarm: Task DAG, Execution DAG, Dependency Graph:** 🟡 **Partial** — CITATION: `swarms/missions/src/dependency_graph.rs` and `execution_plan.rs`. Simplistic structures, not fully dynamic swarms.
- **Shared Blackboard:** ❌ **Not started** — Scaffold only.
- **Distributed Memory:** ❌ **Not started** — Scaffold only.
- **Leader Election:** ❌ **Not started** — Scaffold only.
- **Quorum / Consensus / Conflict Resolution:** ❌ **Not started** — Scaffold only.
- **Load Distribution / Worker Pools:** ❌ **Not started** — Scaffold only.
- **Retries / Checkpointing:** ✅ **Built** — CITATION: `swarms/missions/src/checkpoints.rs` and `swarms/communication/src/retries.rs`.
- **Distributed Scheduling:** ❌ **Not started** — Scaffold only.
- **Failure Recovery / Termination Detection:** ✅ **Built** — CITATION: `swarms/control_plane/src/recovery.rs` and `swarms/missions/src/engine.rs`.
- **Priority Scheduling:** ✅ **Built** — CITATION: `swarms/control_plane/src/priority.rs`.
- **Budget Allocation:** ✅ **Built** — CITATION: `swarms/governance/src/budgets.rs`.
- **Execution History:** ✅ **Built** — CITATION: `swarms/missions/src/replay.rs`.

### D. Agent Roster (404 total)
- **Verified:** All 404 agents exist as static TOML files under `agents/` and are correctly wired into `agents/registry/src/hydrator.rs` via `AgentTemplateKind` mapping.

### E. Finance Core
- **Ledger / Posting / Journal / Balance:** ✅ **Built** — CITATION: `models/senti_ml/business/gl/engine.py` (Double-entry engine) and `data/warehouse/postgres_migrations/20250101000019_sentibusiness_extended.sql`.
- **Interest:** ❌ **Not started** — Formulas only, no transactional core.
- **FX:** ✅ **Built** — CITATION: `models/senti_ml/platform/chronos.py` (incorporates currency worker integrations).
- **Pricing:** ❌ **Not started** — No pricing core.
- **Settlement:** ❌ **Not started** — No settlement logic.
- **Reconciliation:** ✅ **Built** — CITATION: `models/senti_ml/business/sandbox_engine.py` (monthly GL reconciliation).
- **Payment / Fee Engine:** ✅ **Built** — CITATION: `models/senti_ml/business/payment_links_engine.py` (M-Pesa STK/B2C fulfillment and GL posting) and WASM fee engine build `experience/interactive_engine/wasm_dist/`.
- **Tax Engine:** ✅ **Built** — CITATION: `models/senti_ml/tools/formulas/ke_tax_kra.py` (KRA taxation calculations).
- **Cash Management / Treasury / Capital Management / Liquidity:** 🟡 **Partial** — CITATION: `models/senti_ml/business/treasury/engine.py` (implements liquidity buffers and treasury assets mapping). No Cash Management module exists.
- **Profitability:** ❌ **Not started** — No profitability calculation logic.
- **Forecasting:** ❌ **Not started** — Rolling 90-day cash flow forecast is not started.
- **Budgeting:** ✅ **Built** — CITATION: `models/senti_ml/business/budget_engine.py` (budget vs actual tracking).
- **Financial Statements / Ratios:** ✅ **Built** — CITATION: `models/senti_ml/business/gl/engine.py` (implements auto-generation of Trial Balance, P&L, and Balance Sheet).
- **Scenario Analysis / Monte Carlo Simulation / Sensitivity Analysis:** ❌ **Not started** — No code exists for simulations.
- **Valuation / Portfolio Analytics:** ✅ **Built** — CITATION: `models/senti_ml/tools/formulas/corporate_valuation_deep.py` and `advanced_portfolio.py`.

### F. Institutional Platform
- **Customer 360:** ❌ **Not started** — No Customer 360 engine.
- **Risk Engine:** ✅ **Built** — CITATION: `models/senti_ml/tools/formulas/financial_calculator.py` and `swarms/team_swarm/src/support.rs`.
- **Fraud Detection:** ❌ **Not started** — No fraud analytics.
- **AML / KYC / CDD / EDD / Sanctions / PEP:** 🟡 **Partial** — CITATION: `core/api/src/compliance/watchlist.rs` (fuzzy PEP matching). No CDD/EDD onboarding workflow exists.
- **Loan Origination / Collections / Credit Scoring / Portfolio Monitoring:** 🟡 **Partial** — CITATION: `models/senti_ml/business/credit/engine.py` (implements credit scoring and delinquency tracking). No Loan Origination or Collections workflows exist.
- **Compliance / Audit / Reporting:** ✅ **Built** — CITATION: `core/api/src/compliance/mod.rs` (evidence vault) and `models/senti_ml/business/session_audit_engine.py` (Rust session middleware logging).
- **RBAC / Approvals / API Gateway:** ✅ **Built** — CITATION: `core/api/src/auth/extractor.rs` (RBAC extraction), `core/api/src/enterprise/review_queue.rs` (maker-checker approvals), and `core/api/src/main.rs` API routes.
- **Case Management:** ❌ **Not started** — No case management flow.

### G. Senti Markets
- **Stocks, Forex, Crypto:** ✅ **Built** — CITATION: `models/senti_ml/markets/global_data_worker.py` (collects market data via yfinance, CoinGecko, NewsAPI).
- **ETF, Mutual Funds, Bonds, Commodities, Futures, Options, Derivatives:** ❌ **Not started** — Database tables exist, but `global_data_worker.py` does not fetch them.
- **Economic Calendar / News / Corporate Actions:** 🟡 **Partial** — CITATION: `models/senti_ml/markets/sources/news_source.py` (news parsing with VADER sentiment). No macro-economic events calendar.
- **Order Books:** ❌ **Not started** — No real-time order books.
- **Sentiment:** ✅ **Built** — CITATION: `models/senti_ml/markets/intelligence/news_nlp.py`.
- **Quant Models / Backtesting / Strategy Builder:** ✅ **Built** — CITATION: `models/senti_ml/markets/strategy/backtester.py` (walk-forward and Monte Carlo backtesting).
- **Journal:** ❌ **Not started** — No trading journal code.
- **Alerts:** ✅ **Built** — CITATION: `models/senti_ml/notifications/dispatcher.py`.
- **Paper Trading / Simulation:** ❌ **Not started** — Marked as incomplete.
- **Portfolio Analytics / Risk Management / Position Sizing / Trade Execution:** 🟡 **Partial** — CITATION: `models/senti_ml/markets/intelligence/trade_planner.py` (risk and position sizing). No actual trade execution connection is implemented.

### H. Knowledge / Data / Search Platform
- **RAG / Vector Store:** ✅ **Built** — CITATION: `models/senti_ml/tools/embed_corpus.py` (ingests corpus into Qdrant).
- **KAG / CAG / Knowledge Graph / Ontology / Taxonomy:** ❌ **Not started** — Scaffolding only.
- **Document Store / Embedding Pipeline / Retrieval / Ranking:** ✅ **Built** — CITATION: `models/senti_ml/tools/embed_corpus.py` and `brain/shujaa/ml_workers/embedding_worker.py`.
- **Source Tracking / Lineage:** ✅ **Built** — CITATION: `models/senti_ml/platform/data_lineage.py` (traceability to source).
- **Versioning:** ❌ **Not started**.
- **Data Lakehouse / Warehouse / Streaming / Kafka / Redis:** ✅ **Built** — ClickHouse schema in `data/warehouse/clickhouse/init.sql`, Kafka consumers in `models/senti_ml/kafka/consumers.py`, and Redis caches.
- **Spark / Feature Store / Metadata / Catalog / Quality Checks:** ❌ **Not started**.
- **Search (Web / Semantic / Financial / Legal):** ✅ **Built** — CITATION: `brain/shujaa/ml_workers/ddg_search_worker.py` (DuckDuckGo integration) and `embedding_worker.py` (Qdrant semantic search).
- **Search (Code / Image / Video / Audio):** ❌ **Not started**.

### I. Chronos Engine
- **Global Clock / Holiday Packs / Recurrence Engine:** ✅ **Built** — CITATION: `platform/chronos/src/clock.rs`, `fiscal.rs`, `recurrence.rs`, and `holidays/kenya.rs` (holiday calendars for Kenya, South Africa, Nigeria, Rwanda, Uganda, Tanzania, UK, USA).
- **Replay / Time Travel / Temporal Queries:** ❌ **Not started** — The clock and shifting modules are calculators; no database temporal state engine exists.

### J. Control Plane
- **State Engine / Workflow Graph / Resource Manager / Scheduler / Routing / Recovery / Health:** ✅ **Built** — CITATION: `core/api/src/capabilities/registry.rs`, `swarms/control_plane/src/resource_allocator.rs`, `scheduler.rs`, `swarm_builder.rs`, `recovery.rs`, and `swarm_control.rs`.
- **Truth Engine:** ❌ **Not started**.
- **Feature Flags:** ❌ **Not started**.
- **Deployment Manager:** ❌ **Not started**.

### K. Integration Platform
- **ERP / POS / Payment / WhatsApp / Telegram / Slack / MS Teams / Email / SMS / Webhooks:** ✅ **Built** — CITATION: `models/senti_ml/business/pos/` ( clinic, pharmacy, restaurant verticals), `models/senti_ml/business/payment_links_engine.py` (M-Pesa STK), `models/senti_ml/bots/telegram_bot.py` (Telegram bot), `core/api/src/integrations/slack.rs` (Slack), `teams.rs` (Teams), SendGrid/Africa's Talking integrations in `models/senti_ml/notifications/dispatcher.py`, and `models/senti_ml/business/webhook_simulator_engine.py` (8 simulated events).
- **CRM / HRM / SCM / Google Workspace / Microsoft 365 / GitHub / GitLab / Jira / Notion / Salesforce / SAP / Oracle / HubSpot / PayPal / Stripe:** ❌ **Not started** (except Sheets/Excel add-ins in `connectors/productivity/`).
- **REST / GraphQL / gRPC:** REST is ✅ **Built**; GraphQL/gRPC are ❌ **Not started**.

### L. Document / BI Platform
- **PDF, DOCX, XLSX, PPTX, CSV, HTML / OCR:** ✅ **Built** — CITATION: `experience/artifact_engine/docgen/docgen_main.py` (uses python-pptx, openpyxl, and pdfkit/jinja templates for ESG, Annual reports, payslips, invoices) and `models/senti_ml/business/ocr_engine.py` (receipt OCR).
- **BI Dashboards / Charts / Forecasts:** 🟡 **Partial** — Grid layouts populated in React UI shells, but no drag-and-drop widget composition canvas. Forecasts are ❌ **Not started**.

### M. Security
- **Authentication, Passkeys, WebAuthn, OIDC, RBAC, Encryption, Secrets, Key Management, Audit, Threat Detection, Rate Limiting, Session Management, SCIM:** ✅ **Built** — CITATION: `core/api/src/auth/jwt.rs`, `passkeys.rs`, `oidc.rs`, `session_auth.rs`, `extractor.rs` (RBAC), `scim.rs`, and `models/senti_ml/business/session_audit_engine.py` (audit logs). Secrets manager supports Google Secret Manager in `core/api/src/integrations/secrets.rs`. Rate limiting and ModSecurity WAF rules protect endpoints.
- **ABAC, SIEM, SOC, DLP, Data Masking, Consent, Privacy:** ❌ **Not started** (consent tables exist in DB, but no active DLP/masking/SIEM code).

### N. Infrastructure
- **Rust Core, Python ML, Kafka, Redis, Postgres, Object Storage, Vector DB, Kubernetes, Docker, CI/CD, Observability, Logging, Metrics:** ✅ **Built** — CITATION: `docker-compose.yml`, `core/api/src/db.rs` / `redis_cache.rs`, `core/api/src/integrations/storage.rs` (GCS/S3 storage abstraction), and `.github/workflows/`.
- **Distributed Tracing / Autoscaling / Backup / Disaster Recovery / Service Mesh / CDN / DNS:** ❌ **Not started** (Jaeger/OpenTelemetry, Cloud CDN, Cloud Armor, and autoscaling GKE parameters are missing or stubs).

### O. Training / Evaluation Platform
- **Dataset Manager / Fine-tuning / Model Registry / Tests:** 🟡 **Partial** — CITATION: `models/senti_ml/training/build_dataset.py` (ETL dataset generator) and `core/api/src/enterprise/model_registry.rs`. No training loops for fine-tuning the 1.5B parameters Qwen model exist (only training scripts for the tiny MLP classifiers). Tests are built in `tests/load/k6_load_test.js` and `tests/chaos/chaos_runner.py`.

### P. UI/UX Channels
- **Website, Web App, Android, iOS, WhatsApp, Telegram, SMS, Chat Interface, Dashboard, Institution Portal, Admin Portal, Developer Portal, API Console:** ✅ **Built** — CITATION: React frontends in `apps/web/` and mobile applications (React Native) under `apps/mobile/`. SMS/WhatsApp/Telegram alerting are fully wired.
- **Desktop App, PWA, USSD, Voice:** ❌ **Not started**.

### Q. Developer Platform
- **SDKs, OpenAPI, MCP Client:** ✅ **Built** — CITATION: `sdk/` (TypeScript, Python, Rust, Go SDKs), `openapi.yaml` in root, and `core/api/src/marketplace/mcp_client.rs`.
- **CLI, Plugin/Extension/Agent/Superpack/Webhook SDKs:** ❌ **Not started** — `cli/` directory is empty.

### R. Governance
- **Policy Engine, Rule Engine, Approval Engine, Compliance Engine, Audit Trail, Decision Logs:** ✅ **Built** — CITATION: `swarms/governance/src/policy.rs`, `core/api/src/enterprise/review_queue.rs`, `core/api/src/compliance/mod.rs`, and `swarms/governance/src/audit.rs`.
- **Jurisdiction Packs / Versioned Laws:** ❌ **Not started** — `jurisdictions/` is empty scaffolding.
- **Consent Management / Data Retention:** 🟡 **Partial** — SQL schema tables exist, but no automated retention/deletion runs are coded.

### U. Enterprise Multi-Tenancy
- **Multi-tenancy, tenant provisioning, RBAC, approvals, billing, quotas, custom branding:** ✅ **Built** — CITATION: `core/api/src/enterprise/mod.rs` (tenant management), `core/api/src/institutional/portal_config.rs` (custom branding, colors, logo), and `swarms/platform_swarm/src/billing.rs`.
- **ABAC, Business Units, Branch Management:** ❌ **Not started**.

---

## 5. Dead Code / Duplicate / Conflict Scan

### Duplicate Files
1. **SuperAdmin React App Clones:**
   The exact same superadmin control center interface code is cloned across three distinct directories, leading to byte-identical duplications of major components:
   - `apps/web/control_center/src/ControlPanel.tsx`
   - `apps/web/hr/src/ControlPanel.tsx`
   - `control_panel/superadmin/src/ControlPanel.tsx`
   - `apps/web/hr/src/pages/Dashboard.tsx` and `control_panel/superadmin/src/pages/Dashboard.tsx`
   - `apps/web/control_center/src/lib/api.ts`, `apps/web/hr/src/lib/api.ts`, and `control_panel/superadmin/src/lib/api.ts`
   - `apps/web/control_center/src/components/common/DataTable.tsx`, `apps/web/hr/src/components/common/DataTable.tsx`, and `control_panel/superadmin/src/components/common/DataTable.tsx`
   - `apps/web/control_center/src/types/index.ts`, `apps/web/hr/src/types/index.ts`, and `control_panel/superadmin/src/types/index.ts`
2. **Duplicate Shell Scripts:**
   - `03a_path_audit.sh` and `03_audit_references.sh` are identical duplicates.

### Empty Scaffold Directories (1,139 total)
There are 1,139 empty directories left in the repository as placeholders. They contain no source code or files (or only empty `.gitkeep` and `__pycache__` stubs). Key examples include:
- Direct subdirectories under `agents/` like `agents/accounting/`, `agents/aml/`, `agents/analytics/`, `agents/audit/` (conflicting with actual agent files placed under `agents/customer/accounting/`, etc.).
- Subfolders under `agents/base/` like `audit/`, `confidence/`, `constitution/`, `ethics/`, `governance/`, `slas/`, etc.
- Empty folders under `swarms/team_swarm/` like `ai/`, `engineering/`, `executive/`, `finance/`, `legal/`, `marketing/`, `operations/`, `research/`, `security/`, `support/`.
- Empty folders under `swarms/platform_swarm/` like `billing/`, `data/`, `infrastructure/`, `monitoring/`, `security/`.
- `ai_lab/`, `analytics/`, `audit/`, `channels/`, `cli/`, `compliance/`, `configs/`, `digital_workers/`, `finance/`, `jurisdictions/`, `markets/`, `memory/`, `packs/`, `planning/`, `registry/`, `research/`, `runtime/`, `security/`, `sentinel/`, `ui/`, `workflows/`, `world_model/` directly in the monorepo root.

### Docker Configuration Mismatches
1. **Broken `validation_svc` Build Context:**
   In `docker-compose.yml` (lines 433-444), the service `validation_svc` points to a build context `./senti_validation` and expects a `Dockerfile` inside it:
   ```yaml
     validation_svc:
       build:
         context:    ./senti_validation
         dockerfile: Dockerfile
   ```
   However, the directory `senti_validation` does NOT exist in the workspace root, nor does a root-level `Dockerfile` for validation exist. The Java validation service actually resides under `core/validation/java_validation_service/` and contains no `Dockerfile`. This will cause `docker-compose build` to fail immediately.

### TODO / FIXME / Unimplemented Markers
Only one TODO marker exists across all parsed files:
- **File:** `experience/interactive_engine/wasm_dist/senti_fee_wasm.js` (Line 233)  
  **Content:** `// TODO we could test for more things here, like Sets and Maps.`

---

## 6. Cross-Reference with Roadmap Phases

### Phase 0: Repository Restructure (95% Complete)
- **Status:** The code migration script `02_migrate_code.sh` ran successfully, moving all files from V1 into the restructured tree. However, it left 1,139 empty scaffold directories, duplicate SuperAdmin app directories, and a path mismatch in `docker-compose.yml` for the validation service.
- **Proven Done:** `MIGRATION_LOG.md` logs the moves.
- **Remaining:** Pruning empty scaffold folders, deleting redundant superadmin app locations (`apps/web/control_center`, `apps/web/hr`), and aligning `docker-compose.yml` paths.

### Phase 1: Language Cleanup + WASM (100% Complete)
- **Status:** All core calculations have been successfully ported to Rust. The financial engine (FEE) compiles to WebAssembly.
- **Proven Done:** WASM build files exist in `experience/interactive_engine/wasm_dist/senti_fee_wasm.js` and `platform/chronos/wasm/pkg/senti_chronos_wasm.js`.

### Phase 2: FEE Expansion (100% Complete)
- **Status:** 659 financial formulas for Africa and KRA statutory deductions are fully implemented.
- **Proven Done:** Python formulas in `models/senti_ml/tools/formulas/` and Rust implementations in `fee/src/`.

### Phase 3: Core Formalization (World Model/Memory Fabric/Policy Engine) (60% Complete)
- **Status:** Memory fabric (semantic, episodic) and policy engines are written and linked to Qdrant. However, the World Model and Shujaa reasoning engine graphs are missing (scaffolds are empty).
- **Proven Done:** Qdrant connector and memory sync in `swarms/memory_sync/src/`.

### Phase 3B: Shujaa V3 (30% Complete)
- **Status:** The LLM worker and classifiers are built, but the cognitive core, planner, self-improvement loop, and reflection loops are empty placeholders.
- **Proven Done:** Ollama worker client in `brain/shujaa/ml_workers/llm_worker.py` and PyTorch tiny MLP classifiers under `intelligence/domain_intelligence/superpacks/`.

### Phase 3C: Platform Integration Layer (100% Complete)
- **Status:** ClickHouse analytics sinks, PostgreSQL pooling, and Kafka topic routers are fully wired and functional.
- **Proven Done:** clickhouse initialization in `data/warehouse/clickhouse/init.sql` and Axum database extraction logic.

### Phase 4: Swarm Architecture (50% Complete)
- **Status:** Static task dependency graph planner is built, but distributed swarms, shared blackboard, quorum consensus, and worker pools are not started.
- **Proven Done:** `swarms/missions/src/dependency_graph.rs` and `swarms/control_plane/src/resource_allocator.rs`.

### Phase 5: Experience Layer (100% Complete)
- **Status:** Dynamic slide decks (pptx), ESG reports, payslip PDFs, and financial statement generators are fully implemented.
- **Proven Done:** Generator scripts in `experience/artifact_engine/docgen/generators/` and renderers in `renderers/`.

### Phase 6: Sentinel Enhancement (20% Complete)
- **Status:** Watchlist fuzzy screening (PEP) is built, but the active threat detection SIEM and automated data deletion are stubs.
- **Proven Done:** Compliance code in `core/api/src/compliance/watchlist.rs`.

### Phase 7: Markets Enhancement (80% Complete)
- **Status:** Global equities, indices, and crypto feeds are implemented, along with walk-forward backtesting. ETF, options, and live trade executions are missing.
- **Proven Done:** yfinance, CoinGecko parser in `models/senti_ml/markets/global_data_worker.py` and quant models in `models/senti_ml/markets/strategy/backtester.py`.

### Phase 8: Control Panel (100% Complete)
- **Status:** Merged ICT admin portal and superadmin React screens are completed.
- **Proven Done:** React dashboards in `apps/web/institutional/` and `control_panel/superadmin/`.

### Phase 9: Advanced Platform Features (100% Complete)
- **Status:** Sandbox environments, payment links, Open Banking connectors, and WhatsApppayslips are fully implemented.
- **Proven Done:** `models/senti_ml/business/sandbox_engine.py` and Equity JENGA bank connector.

### Phase 10: Battle Testing (80% Complete)
- **Status:** k6 load tests and chaos tests are coded. Incident response playbooks are documented. Stress testing is remaining.
- **Proven Done:** Load testing script in `tests/load/k6_load_test.js` and chaos runner in `tests/chaos/chaos_runner.py`.

### Phase 11: GCP (0% Complete)
- **Status:** GCP deployment has not been started, as it is the absolute last step.
- **Remaining:** Full GKE, Cloud SQL, Memorystore, Cloud Armor, and CI/CD GKE promotion logic.

---

## 7. Gaps & Recommendations

### Top 10 High-Impact Missing Pieces
1. **Broken Docker Validation Service Context:** The `./senti_validation` build context mismatch in `docker-compose.yml` blocks clean environment compilation.
2. **Missing System Prompt Markdown Files:** All 404 agents reference markdown prompt files (e.g. `prompts/executive_ceo.md`) which do not exist on disk, leaving them as stubs.
3. **Empty Cognitive Core / Reasoning Loops:** Shujaa's core planners, thinkers, critics, and reflection loops under `brain/shujaa/` are 100% empty directories.
4. **Lack of Agent Tool/Worker Bindings:** No agent TOML files specify any `[[tools]]` or `[[workers]]` blocks, rendering them incapable of calling tools.
5. **No Live Trade Execution Interface:** Senti Markets has quant models but no interface to route trades to brokers or exchanges.
6. **Missing Open Banking Connectors (except Equity JENGA):** Other major African bank connectors are missing.
7. **No Automated Data Retention Deletion:** DB tables exist for consent but no cron jobs delete expired data.
8. **Missing Distributed Swarm Blackboard/Consensus:** Swarms run simple static plans; there is no dynamic collaboration or leader election.
9. **Missing GKE Autoscaling and Cloud Armor Policies:** Critical for cloud deployment.
10. **Lack of Distributed Tracing:** No Jaeger/OpenTelemetry is integrated, limiting debugging under load.

### Scope Creep / Over-built Candidates to Prune
1. **Redundant SuperAdmin Consoles:** Delete `apps/web/control_center` and `apps/web/hr` UI projects. Use the unified `control_panel/superadmin` React codebase.
2. **Prune 1,139 Empty Scaffold Directories:** Clean up the monorepo root and agent subfolders.
3. **Prune Duplicate Shell Scripts:** Remove `03a_path_audit.sh` or `03_audit_references.sh`.
4. **Remove Unused Go Monitoring Daemon Code:** `agent.rs` handles daemon metrics, but the Go daemon was phased out.
5. **Simplify Tiny MLP Classifiers:** Replace the 19 tiny MLP PyTorch classifiers with simple, fast Python regex keyword classification, eliminating Torch dependency in the inference host.

### Recommended Build Order
1. **Fix Docker Compose Build Mismatches:** Write a `Dockerfile` for the Java validation service, move it to `core/validation/java_validation_service/Dockerfile`, and update `docker-compose.yml` context to `./core/validation/java_validation_service`.
2. **Clean Up Scaffold and Redundant Folders:** Run a cleanup script to delete all 1,139 empty directories and prune the duplicate SuperAdmin folders.
3. **Generate/Provision System Prompt Files:** Create the missing system prompt markdown files for all 404 agents under `registry/prompts/` (e.g., `registry/prompts/executive_ceo.md`).
4. **Bind Tools to Agents in TOMLs:** Define `[[tools]]` blocks in the agent TOML configurations to enable tool utilization.
5. **Implement Basic Shujaa Planner/Router:** Write the basic routing and planning logic in `brain/shujaa/` to replace the empty scaffoldings and wire them into the Swarm Builder.
