# CHARTER: registry/ (root)

**Scope:** The unified Model/Prompt/Capability Registry and discovery layer — genuinely new, not a duplicate of the registries that already exist.

**Existing sub-structure** (pre-scaffolded, no implementation yet): `agents/`, `channels/`, `connectors/`, `dashboards/`, `marketplace/`, `models/`, `packs/`, `policies/`, `prompts/`, `skills/`, `templates/`, `tools/`, `versions/`, `workflows/` — i.e. a much broader unified discovery/catalog layer than "just" model/prompt registry: pack_registry, tool_registry, connector_registry, workflow_registry, and capability_registry all belong here as named sub-components.

**Canonical decision (Track 0):** this folder **indexes and references** the registries that already exist and work — `agents/registry/` (built, agent instance registry) and `fee/registry/` (built, formula/unit registry) — rather than duplicating them. Its own subfolder `registry/agents/` should be a thin index pointing at `agents/registry/`, not a competing agent registry.

**Part of the routing resolution (Task 0.3):** `registry/` is the shared catalog that both `brain/shujaa/orchestration/` (Shujaa's request-time routers) and `intelligence/routing/` (the swarm/domain-dispatch layer) read from — it does not itself perform routing.

**Backlog reference:** `SENTI_TODO.md`, Track 2 [AI/LLM Infrastructure] #8. Priority MEDIUM.

**Do not build here:** A second agent-instance registry (→ `agents/registry/`, already built), a second formula/unit registry (→ `fee/registry/`, already built), request-time or domain-dispatch routing logic itself (→ `brain/shujaa/orchestration/`, `intelligence/routing/` respectively).
