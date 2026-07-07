# CHARTER: sentinel/

**Scope:** Senti Sentinel — the Financial Crime Intelligence Platform. Not an LLM wrapper: a real multi-engine system (Graph, Behavioral, Risk, Typology, Rule, Simulation engines + specialist ML models), with Shujaa as its reasoning/communication interface, not its decision-maker. This is the single widest vision-to-code gap in the entire repository — currently only a PEP fuzzy-matcher exists (`core/api/src/compliance/watchlist.rs`).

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
