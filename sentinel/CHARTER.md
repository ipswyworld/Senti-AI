# CHARTER: sentinel/

**Scope:** Senti Sentinel — the Financial Crime Intelligence Platform. Not an LLM wrapper: a real multi-engine system (Graph, Behavioral, Risk, Typology, Rule, Simulation engines + specialist ML models), with Shujaa as its reasoning/communication interface, not its decision-maker.

**Status correction (2026-07-17): the "only a PEP fuzzy-matcher exists" framing is stale.** Real code now exists: `core/api/src/sentinel_operations.rs` (alerts, playbooks, cyber_risk/insider_risk detectors) and `core/api/src/sentinel.rs` (rule engine: large-transaction, rapid-succession, shared-ownership-graph detectors, the last one reusing World Model's `kg_entities`/`kg_relationships`). The remaining real gap (task #167, in progress) is the ML/graph/correlation depth layer — entity-resolution correlation, a deterministic risk-ranking scorer, a statistical sequence-anomaly detector, a behavioral-deviation detector, a simulation lab, and a continuous-learning feedback loop — built as real, deterministic/statistical algorithms now. This CHARTER's "specialist ML models" (Behavior GNN, Sequence Transformer, Account Embeddings, Anomaly Autoencoder) remain an honest, named, deferred follow-up: they need real domain training data (Track 4's corpus doesn't cover this domain) and GPU training infrastructure, neither of which exist yet — not something to fabricate.

**RIST decision (2026-07-17):** Senti RIST's scope is formally absorbed into this platform (risk/graph/correlation) plus `security/`'s Governance Center (security/trust) — see `security/CHARTER.md`'s matching note. Closes task #70.

**Existing sub-structure** (pre-scaffolded, no implementation yet — maps closely to the full Sentinel spec):
- `graph/`, `models/`, `correlation/` — the Graph Engine, specialist ML models (Behavior Model, Graph GNN, Account Embeddings, Sequence Transformer, Entity Resolution, Anomaly Autoencoder, Risk Ranking Model).
- `sequence_engine/` — the "financial sequence language" concept: tokenizing a customer's transaction history and predicting the next financial event, GPT-style, where deviation from prediction is the anomaly signal.
- `detections/`, `monitoring/`, `alerts/` — the operational monitoring/detection stage.
- `investigations/`, `case_manager/`, `evidence/`, `sar_generator/` — the investigation workflow and Suspicious Activity Report drafting.
- `responses/`, `playbooks/` — the response/remediation stage.
- `simulation_lab/` — the AlphaGo-style self-play simulation ("create an AI criminal laboratory," generate synthetic financial-crime scenarios, validate detection).
- `research_cluster/`, `learning/` — the never-sleeping research pipeline and governed continuous learning (new findings validated before influencing production).
- `knowledge_graph/` — the Financial Crime Knowledge Graph (FATF typologies, Wolfsberg/Basel guidance, internal case history).
- `domains/` — the expanding mission list: AML, counter-terrorist financing, sanctions, fraud, anti-bribery/corruption, insider trading, market abuse, tax evasion, trade-based crime, crypto intelligence, mule detection, beneficial ownership — **explicitly including cyber risk and insider risk**, which weren't named in earlier passes.
- `api/` — external interface, including the formal Sentinel/Shujaa contract (Sentinel owns detection/evidence/typology identification; Shujaa owns reasoning/explanation; the Control Plane owns governance/permissions/audit).

**Canonical decision (Track 0/Track 2):** build for real — this is comparable in scope to Senti Markets, treat as its own epic. Sequence: Knowledge Brain (knowledge_graph) → specialist models → simulation → human-intelligence feedback loop → research cluster, per the 5-phase training methodology.

**Backlog reference:** `SENTI_TODO.md`, Track 2 [Backend] #3. Priority HIGH.

**Do not build here:** The Senti RIST scoping decision (fold into Sentinel + `security/`, or ship standalone — still a pending decision, not code, per Track 2 [Backend] #4).
