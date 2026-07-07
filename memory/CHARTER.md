# CHARTER: memory/ (root)

**Scope: RESOLVED, narrowly.** This folder is **Company Memory only** — the organizational knowledge graph (decisions, incidents, policy changes linked to people/systems/outcomes). It is explicitly **not** a replacement for, or eventual migration target of, the working memory fabric.

**Existing sub-structure** (pre-scaffolded): `working/`, `episodic/`, `semantic/`, `procedural/`, `long_term/`, `organizational/`, `personalization/`, `compression/`, `retrieval/`, `indexing/`, `retention/`, `versioning/`, `policies/`. **Important:** despite this rich structure closely mirroring the full Memory Platform concept, the decision (confirmed with the project owner) is that `swarms/memory_sync/` — built, real Rust crate implementing conversation/episodic/semantic/procedural memory, already used by other swarm crates — remains the memory fabric infrastructure, unchanged. Migrating it here would be pure churn with no functional upside. Of the subfolders above, only `organizational/` (plus whatever `versioning/`/`retention/`/`policies/` Company Memory itself needs) is this folder's actual scope; the rest (`working/`, `episodic/`, `semantic/`, `procedural/`, `compression/`, `retrieval/`, `indexing/`) describe the fabric that stays in `swarms/memory_sync/`.

**Canonical decision (Track 0, confirmed):** build Company Memory as a knowledge graph *on top of* the existing fabric (query it, don't replace it).

**Backlog reference:** `SENTI_TODO.md`, Track 2 [Data/Analytics] #1. Priority MEDIUM. Dependency: Knowledge Graph.

**Do not build here:** Working/episodic/semantic/procedural memory infrastructure (→ `swarms/memory_sync/`, already built — do not migrate).
