# CHARTER: brain/shujaa/orchestration/

**Scope (Task 0.3, resolved):** Shujaa's **request-time** routing — the dispatch that happens *during a single Shujaa invocation*, deciding which tool/model/pack/agent/workflow to call and how to build the final response.

**Existing sub-structure** (pre-scaffolded, no implementation yet): `request_manager/`, `tool_router/`, `model_router/`, `pack_router/`, `agent_router/`, `workflow_router/`, `response_builder/`, `inference_orchestrator/`, `retrieval_router/`.

**Resolved division of labor (the three "routing homes"):**
- **`brain/shujaa/orchestration/`** (this folder) — Shujaa's own request-scoped dispatch, one invocation at a time.
- **`intelligence/routing/`** — the higher-level layer that dispatches *between* swarms/domains/superpacks *before* a request even reaches a specific agent (meta_router, domain_router, capability_router, priority_router, execution_router).
- **`registry/`** (root) — the shared Model/Prompt/Capability catalog both of the above read from. Neither routing layer owns the catalog; they consult it.

**Backlog reference:** `SENTI_TODO.md`, Track 4 (Shujaa runtime wrapper) enrichment notes; Track 0 "Registry / Routing" cluster.

**Do not build here:** Cross-swarm/domain dispatch (→ `intelligence/routing/`), the model/prompt/capability catalog itself (→ `registry/`).
