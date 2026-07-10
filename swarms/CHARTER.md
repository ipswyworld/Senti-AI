# CHARTER: swarms/

**Scope:** Multi-agent swarm coordination — communication, distributed consensus/sync (control plane), governance, long-running mission execution, monitoring, and the three swarm categories (customer, team, platform).

**Existing sub-structure** (mix of built and pre-scaffolded):
- `missions/{checkpoints, lifecycle, long_running, replay, versioning}/` — **built**, real task-DAG execution runtime (confirmed in Track 0).
- `memory_sync/` — **built**, the real memory fabric infrastructure (confirmed in Track 0 — `memory/` root builds Company Memory on top of this, unchanged).
- `governance/{audit, budgets, charters, constitution, hitl_policies}/` — `audit.rs`/`policy.rs` **built**; `charters/`, `constitution/`, `hitl_policies/` are the Governance Center scaffolding (Track 2 [Compliance] #2).
- `control_plane/{agent, agent_coordination, ai_sync, conflict_resolution, cross_service_sync, distributed_locks, event_orchestration, idempotency, memory_sync, multi_device_sync, ordering_guarantees, real_time_propagation, regional_sync, search_sync, state_management}/` — distributed swarm consensus (shared blackboard, leader election, quorum) — Track 2 [AI/LLM Infrastructure] #9.
- `planner/{dependency_graph, execution_plan, goal_decomposition, resource_estimation}/` — **thin swarm-side adapter only** (Task 0 Planning cluster resolution) — the real Planning & Execution Engine lives at `planning/` root.
- `templates/{aml_investigation, audit_preparation, board_report, business_plan, loan_approval, market_analysis, monthly_close, mortgage_application, payroll_run, tax_return}/` — pre-built multi-agent workflow templates.
- `customer_swarm/{business, institutional, personal}/`, `team_swarm/{ai, engineering, executive, finance, legal, marketing, operations, research, security, support}/`, `platform_swarm/{billing, data, infrastructure, monitoring, security}/` — the three swarm categories, each empty pending their respective agent domains getting real tool bindings.
- `coordinator/`, `resource_manager/`, `versioning/`, `security/`, `monitoring/{cost_tracker, health, live_dashboard, performance, timeline}/`, `api/`, `communication/{logging, message_types, routing, schemas}/`.

**Canonical decision (Track 0):** `swarms/missions` and `swarms/memory_sync` stay exactly as built, no migration. `swarms/planner` = thin adapter feeding into `planning/` root, not a second planning engine. Empty `swarms/*/security/` (e.g. `team_swarm/security/`) fold into calling `agents/security` — no third security implementation.

**Backlog reference:** `SENTI_TODO.md`, Track 2 [AI/LLM Infrastructure] #9 (distributed consensus), [Compliance] #2 (Governance Center), #3 dependency for the Planning & Execution Engine.

**Do not build here:** Single-agent execution (→ `agents/runtime`), the Planning Engine itself (→ `planning/` root), platform security engine (→ `agents/security`, `security/` root).
