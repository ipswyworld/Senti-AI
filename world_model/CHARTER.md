# CHARTER: world_model/

**Scope:** The World Model — an entity/relationship graph (owns/works-with/owes/subscriptions), not documents and not just memory. thoughts.md's #2-ranked missing foundational system: a living representation of a person's or business's reality (JB owns Business A, owes a mortgage, works with an accountant), not a pile of conversation transcripts.

**Existing sub-structure** (pre-scaffolded, no implementation yet): `entities/`, `relationships/`, `events/`, `graph/`, `queries/`, `simulation/` (feeds the Simulation Engine / Digital Twin), `collective_intelligence/` (anonymous cross-tenant patterns, e.g. "restaurants in Nairobi spending 12% more on cooking oil"), `synchronization/`, `api/`.

**Canonical decision (Track 0):** built on top of the Knowledge Graph (`intelligence/knowledge_graph/`) and the existing Memory Fabric (`swarms/memory_sync/`) — this is the entity/relationship layer that sits above raw memory, not a replacement for either.

**Backlog reference:** `SENTI_TODO.md`, Track 2 [AI/LLM Infrastructure] #1. Priority HIGH. Dependency: Memory Fabric (built), Knowledge Graph.

**Do not build here:** Raw conversation/episodic storage (→ `swarms/memory_sync/`), Company Memory's organizational decision-graph (→ `memory/` root — a related but distinct graph, for the *company*, not customer entities).
