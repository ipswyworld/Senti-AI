# Senti V2 — Structured Build TODO
**Supersedes the "prune scaffold directories" guidance in `SENTI_ROADMAP.md` §4 Phase 1.**
**Date:** 2026-07-07

## How this document works

A direct census of the repository found **1,283 recursively-empty directories**, collapsing to **369 distinct "root" placeholders** (the topmost empty directory in each empty subtree). Every one of those 369 was cross-referenced against `thoughts.md`. Conclusion: **the empty directories are the build plan.** They are not migration debris. Delete none of them as part of general cleanup — each is either (a) a named capability from `thoughts.md` waiting to be built, (b) a structural refactor placeholder next to already-working code, or (c) one of a handful of clusters where 2-4 folders compete to be the "home" of the same concept and need one canonical owner. This document resolves (c), then lays out (a) and (b) as the actual backlog, and treats Shujaa training as its own parallel track per your direction.

---

## Track 0 — Architecture Consolidation Decisions

These are cheap, code-free decisions (mostly a `CHARTER.md` in each folder stating its scope) that should happen **before** any of Track 0's sibling folders get real code, so two teams don't build the same thing in two places. Proposed canonical split for each cluster:

| Cluster | Competing folders | Proposed canonical split |
|---|---|---|
| **Planning** | `planning/` (root, empty), `swarms/planner/` (empty), `swarms/missions/` (built — task DAG), `brain/shujaa/planning/` (empty) | `planning/` = the new **Planning & Execution Engine** (goal decomposition, pausable/resumable long-running plans) — thoughts.md's #1 missing system. `swarms/missions` = the existing execution runtime that runs whatever `planning/` produces (keep as-is). `swarms/planner` = thin swarm-side adapter that calls `planning/`. `brain/shujaa/planning` = the model-side prompting/strategy for *how Shujaa proposes* a plan, feeding into `planning/`, not a competing implementation. |
| **Security** | `security/` (root, empty), `agents/security/` (built), `core/api/src/security/` (built), `swarms/security/`, `swarms/platform_swarm/security/`, `swarms/team_swarm/security/` (all empty) | `agents/security` = agent-runtime security controls (keep, built). `core/api/src/security` = API/edge-layer security — envelope encryption, audit chain (keep, built). `security/` (root) = **new** Security/Governance Center product surface: SIEM, SOC, DLP, data masking, ABAC — currently 0% built anywhere. The three empty `swarms/*/security/` folders are audited during this task: if they have no working sibling `.rs` file, they fold into calling `agents/security`; do not build a third security implementation. |
| **Audit** | `audit/` (root, empty), `agents/base/audit.rs`+`audit/` folder (built + refactor placeholder), `swarms/governance/audit/` (empty, sibling to built `audit.rs`) | Keep `agents/base/audit.rs` and `swarms/governance/audit.rs` as the raw audit-event writers (built, no change). `audit/` (root) = **new** Decision Log / audit aggregation & query layer — the product-facing feature already stubbed at `core/api/src/api/decision_log.rs`. The two empty sibling folders are refactor placeholders for later file-splitting, not new capability. |
| **Compliance** | `compliance/` (root, empty), `core/api/src/compliance/` (built — PEP watchlist, evidence vault), `fee/compliance/` (empty), `intelligence/domain_intelligence/compliance/` (empty), `agents/compliance/` (empty, flat override layer) | `core/api/src/compliance` = working AML/KYC screening + evidence vault (extend, don't replace). `compliance/` (root) = **new** CDD/EDD onboarding workflow + case management (Phase 1 gap), built on top of the existing crate. `fee/compliance` = regulatory-capital / reserve-requirement math (deterministic finance side, distinct scope). `intelligence/domain_intelligence/compliance` = the Superpack knowledge/reasoning corpus for compliance topics. `agents/compliance` = the per-domain agent override layer (per your confirmation below). |
| **Finance / Markets / Research / Analytics** (the "flagship pack" pattern) | root `finance/`, `markets/`, `research/`, `analytics/` (all empty) vs. the real engines in `fee/`, `models/senti_ml/business/`, `models/senti_ml/markets/`, and internal team-agent files (`swarms/team_swarm/src/finance.rs`, `research.rs`) | **General rule:** each root-level pack folder (`finance/`, `markets/`, `research/`, `analytics/`, and by extension `treasury/`-type concepts once split out) becomes a **thin product/orchestration layer** that presents the already-built deterministic engines as a coherent customer-facing pack. It does not reimplement ledger/backtesting/GL logic — it composes it. **Correction to the prior audit:** the earlier Pack Inventory cited `research/markets` as proof Senti Markets exists in code — that path does not exist; `research/` is entirely empty. The real Markets code lives in `models/senti_ml/markets/`. Likewise `research/` (the actual Senti Research *pack*, e.g. paper/patent/market/competitor research) has **no code anywhere** — `swarms/team_swarm/src/research.rs` is Senti's *internal* AI-research team agent, a different thing entirely. Treat Senti Research as a real, mostly-unbuilt pack, not a checked box. |
| **Jurisdictions** | `jurisdictions/` (root, empty), `fee/jurisdictions/{africa,global,kenya,...}/` (partially built) | `fee/jurisdictions/` = tax/statutory math per country (existing, keep). `jurisdictions/` (root) = **new** legal/regulatory rule packs per country (KYC document requirements, licensing, versioned law text) — the Governance "Jurisdiction Packs" concept, a distinct scope from the finance math. |
| **Memory** | `memory/` (root, empty), `swarms/memory_sync/` (built — the real memory fabric), `agents/base/memory.rs`+`memory/` folder | `swarms/memory_sync` = the memory fabric infrastructure (existing, keep). `memory/` (root) = **new** Company Memory — the organizational knowledge graph (decisions, incidents, policy changes linked to people/systems/outcomes) built on top of the existing fabric, not a replacement for it. |
| **Runtime** | `runtime/` (root, empty), `agents/runtime/` (built crate) + its empty `{lifecycle,pool_manager,resource_manager,scheduler}/` subfolders | `agents/runtime` = single-agent execution engine (existing, keep). `runtime/` (root) = **new** fleet-level stateless agent-pool / horizontal-autoscaling manager (the "10,000 Tax Agent instances, borrow/reset/return" design from thoughts.md). `agents/runtime/pool_manager` likely folds into this new `runtime/` rather than duplicating it — resolve during implementation, not before. |
| **Registry** | `registry/` (root, empty), `agents/registry/` (built — agent instance registry), `fee/registry/` (built — formula/unit registry) | Keep both built registries as-is (different domains). `registry/` (root) = **new** unified Model/Prompt/Capability Registry (model versions, prompt versions, capability catalog) — genuinely new, not a duplicate. |

**Task 0.1 [DevOps/Backend] — Write a one-paragraph `CHARTER.md` in each of the ~15 root-level empty directories above**, stating the canonical scope decided here, so no engineer builds the wrong thing in the wrong folder. **Priority: HIGH** (cheap, unblocks everything else). **Dependency: none.**

**Task 0.2 [Backend] — Design the `agents/<domain>/` per-domain agent-override layer** (confirmed as an intentional future capability, not a duplicate to delete): define what an "override" means (per-tenant prompt overrides? per-tenant tool permission overrides? per-deployment behavior tweaks over the base `agents/customer/<domain>/*.toml`?) and how the hydrator resolves base-definition + override at load time. **Priority: MEDIUM** (needed before Phase 2 wires tools to agents, so the binding format accounts for overrides from day one). **Dependency: none, but sequence before Phase 2 tool-binding work.**

---

## Track 1 — Kenya Stability & Core Hardening (unchanged from `SENTI_ROADMAP.md`, corrected)

Everything in `SENTI_ROADMAP.md` Phase 1 still applies **except** the scaffold-pruning item, which is now Task 0 above plus:

- **[DevOps]** Delete only the two redundant SuperAdmin app copies (`apps/web/control_center`, `apps/web/hr`); keep `control_panel/superadmin`. **HIGH.**
- All PKI/secret-rotation, docker-compose fix, RLS audit, CDD/EDD workflow, and M-Pesa hardening tasks from `SENTI_ROADMAP.md` §4 Phase 1 stand as written.

---

## Track 2 — Senti AI Capability Expansion (corrected + expanded against the real empty-dir map)

Each item below now names the actual folder it should be built in, using the Track 0 canonical-home decisions.

### [AI/LLM Infrastructure]
1. **World Model** (`world_model/`) — entity/relationship graph (owns/works-with/owes/subscriptions). **HIGH.** Dependency: Memory Fabric (built), Knowledge Graph (`intelligence/knowledge_graph/`, next item).
2. **Knowledge Graph / Ontology / Taxonomy** (`intelligence/knowledge_graph/`, `knowledge/{kag,cag,graph}/`) — currently fully empty; foundational for World Model and Company Memory. **HIGH.**
3. **Planning & Execution Engine** (`planning/`, per Track 0) — long-running, pausable/resumable goal decomposition. **HIGH.** Dependency: Phase 1 tool-calling groundwork.
4. **Trust & Explainability Layer** (`intelligence/explainability/`) — confidence, sources, reasoning chain surfaced on every answer; Citation Engine + Hallucination Detection. **HIGH.** Dependency: none additional.
5. **Simulation Engine / Digital Twin** (`intelligence/digital_twin/`, `intelligence/simulation/`) — scenario modeling (hiring, VAT change, FX shock). **MEDIUM.** Dependency: World Model + Finance Core forecasting.
6. **Automation & Workflow Engine** (`workflows/`) — real cross-system business workflows (invoice→OCR→approval→post→pay→notify→archive). **HIGH.** Dependency: Phase 1 tool-calling.
7. **Decision Engine** (`intelligence/decision_support/`) — ranks/recommends actions (best loan across N banks), not just lists options. **MEDIUM.** Dependency: World Model.
8. **Model/Prompt/Capability Registry** (`registry/`, per Track 0) — Model Router, Prompt versioning/evaluation, capability catalog. **MEDIUM.**
9. **Distributed swarm consensus** (`swarms/control_plane/{event_orchestration,conflict_resolution,distributed_locks,ordering_guarantees,idempotency}/`) — shared blackboard, leader election, quorum; makes "swarms" real dynamic collaboration instead of a static DAG. **MEDIUM.** Dependency: existing Communication bus + Control Plane.
10. **Bind tools/workers to the remaining ~390 non-Kenya-critical agents**, batched by pack, feeding through the Task 0.2 override-layer design. **MEDIUM.**

### [Backend]
1. **Response Composer + Artifact Engine** — one query produces a coordinated bundle (doc + spreadsheet + dashboard + deck). **HIGH.** Dependency: existing docgen/OCR/excel-export + Planning Engine.
2. **Senti UI Runtime** (`ui/`) — in-chat interactive charts/tables/forms/spreadsheets/canvas. **MEDIUM.** Dependency: Response Composer.
3. **Senti Sentinel** (`sentinel/`) — build as a real multi-engine platform (Graph, Behavioral, Risk, Typology, Rule engines + the GNN/sequence-transformer models from thoughts.md) rather than an LLM wrapper. **HIGH** — the single widest vision-to-code gap found. Dependency: ClickHouse/Kafka (built) + World Model.
4. **Senti RIST** — per your prior direction this stays a scoping decision, not a build task yet: decide whether RIST's intended scope (Risk/Intelligence/Security/Trust) folds into Sentinel + the new `security/` Governance Center, or ships as its own pack. **HIGH priority, but as a decision, not code.**
5. **Senti Finance / Markets / Research / Analytics packs** (`finance/`, `markets/`, `research/`, `analytics/`, per Track 0) — build as thin orchestration layers over the existing engines. Research in particular needs real capability (paper/patent/market/competitor research), not just an orchestration shell, since no underlying engine exists yet for it. **HIGH** for Finance/Markets (engines already exist, this is mostly composition), **MEDIUM-HIGH** for Research (needs the underlying capability too).
6. **Superpacks** (`intelligence/domain_intelligence/<domain>/`, 48 empty domains: accounting, aml, banking, healthcare, legal, markets, risk, etc.) — the actual specialist domain knowledge/reasoning layer behind the 404 agents. **HIGH** — this is arguably the single largest and most valuable backlog cluster in the whole repo; sequence by which domains are Kenya-critical first (accounting, banking, compliance/aml, taxation, sacco-equivalent), then expand.
7. **Verify functional depth of existing Control Center handlers** (`command_palette.rs`, `decision_log.rs`, `knowledge_hub.rs`, `my_day.rs`, `work_inbox.rs`, `activity_timeline.rs`) — write acceptance tests, complete partial ones, and wire `decision_log.rs` specifically to the new `audit/` aggregation layer from Track 0. **MEDIUM-HIGH.**
8. **Feature Flags** system — foundational for Workspace Composer and Sandbox. **MEDIUM.**
9. **Workspace Composer** — declarative role+department+project+permission → assembled UI. **MEDIUM.** Dependency: RBAC (built) + Feature Flags.

### [Data/Analytics]
1. **Company Memory** (`memory/` root, per Track 0) — organizational knowledge graph. **MEDIUM.** Dependency: Knowledge Graph.
2. **Finance Data Lakehouse** as a distinct analytical product surface, extending existing ClickHouse warehouse. **MEDIUM.**
3. **Knowledge ingestion pipelines by media type** (`knowledge/ingestion/{apis,audio,databases,documents,emails,images,spreadsheets,videos,websites}/`) — currently only OCR (images, partial) exists; the rest are unbuilt. **MEDIUM.**

### [DevOps/Security]
1. **Full observability / request-replay tracing** via OpenTelemetry — increasingly necessary as Planning/Automation/Sentinel engines introduce longer-running executions. **HIGH.**
2. **Security/Governance Center** (`security/` root, per Track 0) — SIEM, SOC, DLP, data masking, ABAC. **MEDIUM-HIGH**, sequence after Phase 1's basic secret hygiene is fixed.

### [Compliance]
1. **CDD/EDD onboarding + case management** (`compliance/` root, per Track 0), built against the existing `core/api/src/compliance` crate. **HIGH**, carried from Phase 1 if not already done.
2. **Governance Center** (`swarms/governance/{charters,constitution,hitl_policies}/`) — policy/approvals/retention/legal holds/AI policies/access reviews, plus the new `jurisdictions/` (root) legal rule packs. **MEDIUM.**

---

## Track 3 — Multi-Region Scalability & Localization (unchanged from `SENTI_ROADMAP.md`, jurisdiction split clarified)

- **Jurisdiction rule packs** now clearly split: `fee/jurisdictions/` = tax/statutory math (existing), `jurisdictions/` (root) = legal/regulatory/KYC rule packs (new, per Track 0). Build both per new country, not a single merged concept.
- **Truth Platform siblings to Chronos** (Identity Truth, Policy Truth, Geography Truth) — still no dedicated folders found for these; if this direction is confirmed, they'd need new top-level folders created (not present in the current empty-dir census), separate task to scaffold them.
- All other Phase 3 items from `SENTI_ROADMAP.md` (multi-currency ledger, African payment rails, GKE autoscaling, multi-region PKI, Shujaa localization) stand as written.

---

## Track 4 — Shujaa Training (parallel track, decoupled from Phase 1/2/3 engineering timeline)

Per your direction: `brain/shujaa/`'s cognitive-core folders are **not** a near-term hand-coding task. The confirmed split:

- **`ai_lab/`** — the training pipeline home: `datasets/`, `synthetic_data/`, `fine_tuning/`, `evaluations/`, `distillation/`, `reinforcement_learning/`, `red_team/`, `experiments/`. This is where the Kaggle-TPU CPT→SFT→DPO curriculum from your dataset plan actually runs.
- **`models/`** — the versioned artifact registry: `registry/`, `classifiers/`, `embeddings/`, `evaluation/`, `fine_tuning/`, `shujaa/` (final checkpoints, tokenizer, config).
- **`brain/shujaa/`** — the thin runtime wrapper: `inference/`, `orchestration/`, `tool_use/`, `memory_bridge/`, `reasoning/`, `reflection/`, `safety/`, `self_model/`. This can be engineered in parallel with training (it's mostly glue code — load model, call tools, run a reflection pass) and gets progressively simpler to *use* as training does more of the behavioral work, but it is not blocked on training completion to start.

### Suggested curriculum sequencing (from your dataset-strategy notes)
1. Web-scrape + curate real data across: finance, business, law, AI/CS, Kenya/East Africa (target ~95% real for Continued Pretraining).
2. Generate synthetic data for SFT-stage behaviors: response style, planning, tool use, finance workflows, agent orchestration (target ~40-60% synthetic at this stage).
3. Stage the curriculum, not a single mixed run: general reasoning refresh → finance → business → law → Kenya/East Africa → agent behavior → tool use → long-context reasoning → evaluation.
4. Explicitly include **Time** as a first-class training dimension (calendars, fiscal/tax years, amortization, settlement/value dates, time-series reasoning) — but the model should reason *about* time, not be the source of the current time; that stays Chronos's job.
5. Include **political science / public policy / public finance / economic policy** as factual-analytical training data (how policy affects tax/inflation/business), explicitly excluding partisan-opinion training data.
6. Build the evaluation suite before or alongside each stage (finance, accounting, tax, business, reasoning, coding, safety) so every Shujaa release is benchmarked against the last, not just eyeballed.
7. Version releases like software (`Shujaa 1.0` → `1.1` → `2.0`) with a clear changelog of what each version improved, to make regressions easy to catch and roll back.

**Priority: HIGH strategically, but explicitly non-blocking** — Phase 1/2 engineering work (tool bindings, Planning Engine, Sentinel, Superpacks) should proceed on its own timeline; Shujaa's trained checkpoint becomes a pluggable improvement to the reasoning quality of an already-functioning system, not a prerequisite for it to exist.

---

## Summary: what changed from `SENTI_ROADMAP.md`

1. **Retracted:** "prune the 1,139 empty scaffold directories." Replaced with Track 0 (name/scope each root placeholder) and Task 0.2 (design the confirmed agent-override layer).
2. **Corrected:** the prior audit's citation of `research/markets` as proof Senti Markets pack exists — that path doesn't exist; Markets code is real but lives in `models/senti_ml/markets/`, and Senti Research (the actual pack) has no engine at all yet, contrary to how it read in the original Pack Inventory.
3. **Added:** Track 0 consolidation decisions for Planning / Security / Audit / Compliance / Finance-Markets-Research-Analytics / Jurisdictions / Memory / Runtime / Registry.
4. **Split off:** Shujaa training into its own parallel track (Track 4), decoupled from the Phase 1-3 engineering timeline, following your Qwen CPT→SFT→DPO + Kaggle plan.
5. **Confirmed unchanged:** the security/PKI findings and Phase 1 hardening tasks in `SENTI_ROADMAP.md` — none of that was affected by this correction.
