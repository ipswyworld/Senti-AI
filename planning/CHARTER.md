# CHARTER: planning/

**Scope:** The Planning & Execution Engine — Senti's long-running, pausable/resumable goal-decomposition system. This is thoughts.md's #1-ranked missing foundational system: turning a goal ("expand my business to Uganda") into objectives, tasks, dependencies, and a trackable, adaptable execution plan that can pause for approvals, wait on external events, and re-plan when things change.

**Existing sub-structure** (pre-scaffolded, no implementation yet):
- Core engine: `goal_decomposition/`, `dependency_graph/`, `execution_engine/`, `state_manager/`, `strategic/` — the generic, domain-agnostic planning machinery.
- Domain applications: `budgeting/`, `investments/`, `retirement/`, `forecasting/`, `optimization/`, `scenarios/`, `simulations/` — these are planning *use cases* that consume the core engine above, not separate planning systems. A budgeting plan and a business-expansion plan both decompose into goals/tasks/dependencies via the same core; the domain folders hold the domain-specific decomposition rules.

**Canonical decision (Track 0):** `planning/` is the source of truth for planning logic. `swarms/missions/` (built) is the execution *runtime* that runs whatever a plan here produces — don't duplicate task-DAG execution here, delegate to it. `swarms/planner/` is a thin swarm-side adapter that calls into this engine. `brain/shujaa/planning/` is Shujaa's own model-side planning *strategy* (how it proposes a plan) — it should call this engine, not reimplement planning.

**Backlog reference:** `SENTI_TODO.md`, Track 2 [AI/LLM Infrastructure] #3. Priority HIGH. Dependency: Track 1 tool-calling groundwork.

**Do not build here:** Mission execution/checkpointing (→ `swarms/missions/`), Shujaa's plan-proposal prompting (→ `brain/shujaa/planning/`), swarm-level task allocation (→ `swarms/planner/`).
