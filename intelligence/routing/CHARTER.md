# CHARTER: intelligence/routing/

**Scope (Task 0.3, resolved):** The higher-level dispatch layer that decides which swarm/domain/superpack should even handle a request, *before* it reaches a specific Shujaa invocation or agent. Distinct from `brain/shujaa/orchestration/`, which handles routing *within* a single Shujaa invocation.

**Existing sub-structure** (pre-scaffolded, no implementation yet): `meta_router/`, `domain_router/`, `capability_router/`, `priority_router/`, `model_router/`, `execution_router/`.

**Resolved division of labor:** see `brain/shujaa/orchestration/CHARTER.md` for the full three-way split (this folder / Shujaa's orchestration / the shared `registry/` catalog).

**Backlog reference:** `SENTI_TODO.md`, Track 0 "Registry / Routing" cluster.

**Do not build here:** Request-scoped tool/model/pack dispatch within one Shujaa call (→ `brain/shujaa/orchestration/`), the shared catalog of models/prompts/capabilities (→ `registry/` root).
