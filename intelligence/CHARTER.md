# CHARTER: intelligence/

**Scope:** The reasoning/decision-support layer above raw knowledge — domain-specific "superpack" knowledge/reasoning behind the agent fleet, cross-swarm/domain routing, explainability, forecasting, simulation, and decision support.

**Existing sub-structure** (fully empty except the one already-charter'd subfolder):
- `routing/{capability_router, domain_router, execution_router, meta_router, model_router, priority_router}/` — **already has its own `CHARTER.md`** (Task 0.3): the cross-swarm/domain-dispatch layer that decides which swarm/domain/superpack handles a request *before* it reaches a specific agent — distinct from `brain/shujaa/orchestration/`'s request-time routing (single invocation) and `registry/` root (the shared catalog both read from). See that file for the full three-way split.
- `domain_intelligence/<~52 domains>/` — accounting through wealth (accounting, agriculture, aml, analytics, audit, banking, bookkeeping, business, coaching, commodities, compliance, crm, crypto, cybersecurity, derivatives, developer, education, erp, finance, forecasting, forex, fraud, global, governance, government, healthcare, hospitality, hr, insurance, inventory, investments, legal, lending, logistics, manufacturing, markets, ngo, optimization, payroll, pensions, procurement, remittances, research, retail, risk, stocks, superpacks, taxation, treasury, wealth) — **the Superpacks**, the specialist knowledge/reasoning layer behind the ~404 agents. Track 2 [Backend] #6 calls this "likely the single largest, most valuable cluster in the repo."
- `explainability/` — Trust & Explainability Layer: confidence/sources/reasoning-chain on every answer, Citation Engine + Hallucination Detection (Track 2 [AI/LLM Infrastructure] #4).
- `digital_twin/`, `simulation/` — Simulation Engine / Digital Twin (Track 2 #5).
- `decision_support/` — Decision Engine: ranks/recommends actions rather than just listing them (Track 2 #7).
- `knowledge_graph/` — companion to `knowledge/{kag,cag,graph}/` (Track 2 #2).
- `evaluation/`, `forecasting/`, `optimization/`.

**Canonical decision:** `domain_intelligence/<domain>/` = Superpacks, sequence Kenya-critical domains first (matching Track 1's agent tool-binding priority: tax, banking, sacco, compliance). `routing/` follows its own already-written charter.

**Backlog reference:** `SENTI_TODO.md`, Track 2 [Backend] #6 (Superpacks, **HIGH**), [AI/LLM Infrastructure] #2, #4, #5, #7.

**Do not build here:** Request-time single-invocation routing (→ `brain/shujaa/orchestration/`), the shared model/prompt/capability catalog (→ `registry/` root), raw retrieval substrate (→ `knowledge/`).
