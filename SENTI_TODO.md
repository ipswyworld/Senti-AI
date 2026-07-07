# Senti V2 — Structured Build TODO
**Supersedes the "prune scaffold directories" guidance in `SENTI_ROADMAP.md` §4 Phase 1.**
**Date:** 2026-07-07 (fully consolidated — all addenda merged into the track structure below)

## How this document works

A direct census of the repository found **1,283 recursively-empty directories**, collapsing to **369 distinct "root" placeholders** (the topmost empty directory in each empty subtree). Every one of those 369 was cross-referenced against `thoughts.md` and two further batches of notes. Conclusion: **the empty directories are the build plan.** They are not migration debris. Delete none of them as part of general cleanup — each is either (a) a named capability waiting to be built, (b) a structural refactor placeholder next to already-working code, or (c) one of a handful of clusters where 2-4 folders competed to be the "home" of the same concept and needed one canonical owner. Track 0 resolves (c). Tracks 1-4 lay out (a) and (b) as the actual backlog, organized by phase and engineering track, fully merged — nothing here lives in a separate "addendum" anymore.

---

## Track 0 — Architecture Consolidation Decisions ✅ DONE (2026-07-07)

Cheap, code-free decisions (mostly a `CHARTER.md` per folder) that happen **before** any sibling folder gets real code, so two teams don't build the same thing twice.

**Completed:**
- **Task 0.1** — `CHARTER.md` written into all 21 root-level folders (`planning/`, `security/`, `audit/`, `compliance/`, `finance/`, `markets/`, `research/`, `analytics/`, `jurisdictions/`, `memory/`, `runtime/`, `registry/`, `sentinel/`, `ui/`, `workflows/`, `world_model/`, `digital_workers/`, `packs/`, `channels/`, `cli/`, `ai_lab/`). Each states canonical scope, an inventory of the real pre-existing sub-structure found underneath it (see note below), and explicit "do not build here" cross-references.
- **Task 0.2** — `agents/OVERRIDE_LAYER_DESIGN.md` written: full schema for the per-tenant/per-deployment `AgentOverride` type, file-naming convention (`agents/<domain>/<agent>.override.toml`), loader/hydrator changes needed (design only, not yet implemented in Rust), and the narrowing-only safety invariant so an override can never grant more permission than the base definition allows.
- **Task 0.3** — `CHARTER.md` written into `brain/shujaa/orchestration/` and `intelligence/routing/`, stating the resolved three-way routing split (Shujaa's request-time routing / cross-swarm domain dispatch / shared registry catalog).

**Important discovery made while writing these:** the 21 root folders are not empty — each already has a rich, pre-existing sub-directory scaffold (dated 2026-06-30, predating this session) that the original top-level census never drilled into, because it only needed to find the topmost empty boundary. Every charter above now documents the real sub-structure found (e.g. `markets/` already has `data_engine/, quant_lab/, prediction/, digital_twin/, research_institute/,` etc. matching the full Markets v2 spec almost exactly; `sentinel/` already has `sequence_engine/, sar_generator/, simulation_lab/, research_cluster/`, etc.). This is good news — the architecture skeleton is considerably more complete than believed; what's missing is code inside these already-planned folders, not the planning itself.

| Cluster | Competing folders | Canonical split |
|---|---|---|
| **Planning** | `planning/` (root, empty), `swarms/planner/` (empty), `swarms/missions/` (built — task DAG), `brain/shujaa/planning/` (empty) | `planning/` = new **Planning & Execution Engine**. `swarms/missions` = existing execution runtime (keep). `swarms/planner` = thin swarm-side adapter. `brain/shujaa/planning` = model-side planning strategy, feeds into `planning/`. |
| **Security** | `security/` (root, empty), `agents/security/` (built), `core/api/src/security/` (built), `swarms/{*}/security/` (empty) | `agents/security` = agent-runtime security (keep). `core/api/src/security` = API/edge security (keep). `security/` (root) = new Security/Governance Center: SIEM, SOC, DLP, ABAC. Empty `swarms/*/security/` fold into calling `agents/security`, no third implementation. |
| **Audit** | `audit/` (root, empty), `agents/base/audit.rs` (built), `swarms/governance/audit.rs` (built) | Keep both raw audit-event writers as-is. `audit/` (root) = new Decision Log aggregation/query layer, wired to `core/api/src/api/decision_log.rs`. |
| **Compliance** | `compliance/` (root, empty), `core/api/src/compliance/` (built), `fee/compliance/` (empty), `intelligence/domain_intelligence/compliance/` (empty), `agents/compliance/` (empty, override layer) | `core/api/src/compliance` = working AML/KYC + evidence vault (extend). `compliance/` (root) = new CDD/EDD + case management. `fee/compliance` = regulatory-capital math. `intelligence/domain_intelligence/compliance` = Superpack knowledge corpus. `agents/compliance` = per-domain override layer. |
| **Finance/Markets/Research/Analytics** | root `finance/`, `markets/`, `research/`, `analytics/` (empty) vs. real engines in `fee/`, `models/senti_ml/business/`, `models/senti_ml/markets/` | Each root pack folder = thin product/orchestration layer over the real engines, not a reimplementation. **Correction to prior audit:** `research/markets` (cited as proof Markets exists) doesn't exist; real Markets code is in `models/senti_ml/markets/`. Senti Research (the pack) has **no engine anywhere** — `swarms/team_swarm/src/research.rs` is Senti's internal R&D team agent, unrelated. |
| **Jurisdictions** | `jurisdictions/` (root, empty), `fee/jurisdictions/` (partial) | `fee/jurisdictions/` = tax/statutory math (keep). `jurisdictions/` (root) = new legal/regulatory rule packs per country. |
| **Memory** | `memory/` (root, empty), `swarms/memory_sync/` (built — real fabric) | **Resolved:** `swarms/memory_sync` stays the memory fabric infrastructure, unchanged, no migration. `memory/` (root) = new Company Memory only (org knowledge graph), built on top of the fabric. |
| **Runtime** | `runtime/` (root, empty), `agents/runtime/` (built) | `agents/runtime` = single-agent execution engine (keep). `runtime/` (root) = new fleet-level Agent Runtime Platform (stateless pooling, autoscaling) — see Track 2. |
| **Registry / Routing** | `registry/` (root, empty), `agents/registry/` (built), `fee/registry/` (built), `brain/orchestration/` (empty, request-time routers), `intelligence/routing/` (empty, domain-dispatch routers) | Keep both built registries as-is. **Resolved:** `brain/orchestration` = Shujaa's request-time routing (tool/model/pack/agent/workflow routers + response builder) during a single invocation. `intelligence/routing` = the higher-level layer that dispatches *between* swarms/domains/superpacks before a request even reaches a specific agent. `registry/` (root) = the shared Model/Prompt/Capability catalog both read from. Three distinct scopes, one clean division — write it into each `CHARTER.md` before any of the three gets code. |

**Task 0.1 [DevOps/Backend]** — Write a `CHARTER.md` in each root-level empty directory above, stating the canonical scope. **HIGH**, cheap, unblocks everything. Dependency: none.

**Task 0.2 [Backend]** — Design the `agents/<domain>/` per-domain override layer (confirmed intentional, not a duplicate): define what "override" means and how the hydrator resolves base TOML + override. **MEDIUM.** Sequence before Phase 2 tool-binding.

**Task 0.3 [Backend]** — Write the three `CHARTER.md`s for `brain/orchestration`, `intelligence/routing`, and `registry/` per the resolved routing division above. **MEDIUM.** Sequence before any Shujaa orchestration or swarm-dispatch code is written.

---

## Track 1 — Kenya Stability & Core Hardening

### [DevOps/Security]
1. **Revoke/rotate the entire PKI hierarchy** — new CA, reissue all 17 service certs, purge `pki/ca/ca.key` + all `tls.key` from git history. **HIGH**, first.
2. **Rotate JWT_SECRET, HASH_SALT, MASTER_ENCRYPTION_KEY, DB/Redis passwords**; remove hardcoded fallbacks in `config.rs`/`main.rs`; fail-fast if secrets missing in prod. **HIGH.**
3. **Fix `.gitignore`** — exclude `pki/ca/`, `*.tls.key`, `.env*`, `secrets/`. **HIGH.** Dependency: 1-2.
4. **Add a secret-scanning CI gate** (gitleaks/trufflehog). **HIGH.** Dependency: 1-3.
5. **Fix `docker-compose.yml`'s broken `validation_svc` build context.** **MEDIUM.**
6. **Remove hardcoded default passwords** from `docker-compose.yml`/`.prod.yml`. **HIGH.** Dependency: 2.
7. **Delete the two redundant SuperAdmin app copies** — *(done: `apps/web/control_center` + `control_panel/superadmin` merged into `senti_control_centre/`, `apps/web/hr` deleted)*.
8. **`clippy::unwrap_used`/`panic` deny-lint pass** across Rust crates. **MEDIUM.**

### [Backend]
1. **Define real `[[tools]]`/`[[workers]]` bindings** for Kenya-critical agents: `tax.*`, `banking.*`, `sacco.*`, `compliance.aml`, `compliance.kyc`, `integrations.m_pesa`, `integrations.open_banking`. **HIGH.** Dependency: Security tasks above.
2. **Write system-prompt markdown files** for that same subset first. **HIGH**, parallel with #1.
3. **Harden M-Pesa**: C2B validation/confirmation callbacks, STK timeout/reversal, idempotent reconciliation. **HIGH.** Dependency: #1.
4. **Formalize Open Banking abstraction**; ship a second bank connector beyond Equity JENGA. **MEDIUM.**

### [AI/LLM Infrastructure]
1. **Minimal Shujaa Planner/Router** in `brain/shujaa/orchestration/` — single "classify → pick tool → call → return" loop. **HIGH.** Dependency: Backend #1.
2. **Automatic fallback handling** when Ollama `senti-shujaa` is unreachable. **HIGH.**

### [Data/Analytics]
1. **Audit Postgres RLS coverage** on every tenant-scoped table across all 20 migrations. **HIGH.**
2. **Automated data-retention deletion jobs** for consent/PII tables. **MEDIUM.**

### [Compliance]
1. **Real CDD/EDD onboarding workflow** (today only PEP fuzzy-matching exists). **HIGH** — CBK/SASRA exposure.
2. **Minimal case management** for AML/compliance investigations. **MEDIUM.** Dependency: #1.

---

## Track 2 — Senti AI Capability Expansion

### [AI/LLM Infrastructure]

**Core platform**
1. **World Model** (`world_model/`) — entity/relationship graph. **HIGH.** Dependency: Memory Fabric (built), Knowledge Graph (#2).
2. **Knowledge Graph / Ontology / Taxonomy** (`intelligence/knowledge_graph/`, `knowledge/{kag,cag,graph}/`) — fully empty today; foundational for #1 and Company Memory. **HIGH.**
3. **Planning & Execution Engine** (`planning/`) — long-running, pausable/resumable goal decomposition. **HIGH.** Dependency: Track 1 tool-calling.
4. **Trust & Explainability Layer** (`intelligence/explainability/`) — confidence/sources/reasoning chain on every answer; Citation Engine + Hallucination Detection. **HIGH.**
5. **Simulation Engine / Digital Twin** (`intelligence/digital_twin/`, `intelligence/simulation/`). **MEDIUM.** Dependency: #1 + Finance Core forecasting.
6. **Automation & Workflow Engine** (`workflows/`) — real cross-system workflows (invoice→OCR→approval→post→pay→notify→archive), built on explicit `state_machine`, `transaction_manager`, `command_processor`, and `event_processor` modules in `core/`. **HIGH.** Dependency: Track 1 tool-calling.
7. **Decision Engine** (`intelligence/decision_support/`) — ranks/recommends actions, not just lists them. **MEDIUM.** Dependency: #1.
8. **Model/Prompt/Capability Registry** (`registry/`, per Task 0.3). **MEDIUM.**
9. **Distributed swarm consensus** (`swarms/control_plane/{event_orchestration,conflict_resolution,distributed_locks,...}/`) — shared blackboard, leader election, quorum. **MEDIUM.**
10. **Bind tools/workers to the remaining ~390 agents**, batched by pack, through the Task 0.2 override design. **MEDIUM.**
11. **Policy Engine** — layered resolution: `Kenyan Tax Policy → EU GDPR → Organization Policy → Department Policy → User Permissions → Runtime Decision`, checked before every action. **HIGH.** Dependency: extend existing `swarms/governance/src/policy.rs`.
12. **Continuous Learning System** — operational rule learning (Observation → Evaluation → Human Approval → Rule Candidate → Testing → Deployment), distinct from Track 4's model training. **MEDIUM.** Dependency: Decision Log + Company Memory.
13. **Identity Graph** — links passport/license/national ID/business ownership/biometrics/banks/M-Pesa/social+dev+cloud accounts/crypto wallets into one identity. **MEDIUM.** Dependency: Track 3's Identity Truth engine, if pursued.
14. **MCP Layer completion** — `connectors/ai/mcp/{registry,server,discovery,permissions,quotas,caching,authentication,health,versioning,audit}/` are all empty despite "MCP Client: Built." Without these, no third-party MCP connector can be registered or discovered. **HIGH** — blocks Plugin SDK below.

**Senti Markets v2** *(current state: only stock/forex/crypto ingestion + walk-forward/Monte Carlo backtesting + VADER sentiment exist; treat as its own epic, comparable in scope to Sentinel; meta-capabilities — freshness, provenance, regime awareness, risk framing, explainability, feedback learning, governance — are "the bones," bake into every item below from day one)*
15. **Prediction Engine** — probabilistic outputs only (direction/volatility/regime-shift probability with confidence bands), never point predictions. **MEDIUM.** Dependency: Markets #2-#3 below.
16. **Market Knowledge Engine** — structured knowledge of every methodology (ICT, Wyckoff, SMC, Dow Theory, Elliott Wave, Market Profile, Gann, stat arb, pairs trading, carry trade) as a knowledge-graph/RAG corpus, understanding assumptions/failure modes without endorsing any one as "correct." **MEDIUM.** Dependency: #2 above.
17. **Continuous Learning Engine (Markets-specific)** — 24/7 governed research loop (download→clean→index→cluster→retrain→drift-detect), validated before production impact. **MEDIUM.** Dependency: #12 above + Track 4 training infra.
18. **Market Brain / Market Digital Twin** — continuously updated knowledge graph of every asset/sector/country/macro indicator with relationship propagation. **LOW-MEDIUM**, longest-horizon item here. Dependency: sequence after #1 (World Model) exists.

### [Backend]

**Core capabilities**
1. **Response Composer + Artifact Engine** — one query → coordinated doc+spreadsheet+dashboard+deck bundle. **HIGH.** Dependency: existing docgen/OCR/excel-export + Planning Engine.
2. **Senti UI Runtime** (`ui/`) — in-chat interactive charts/tables/forms/spreadsheets/canvas. **MEDIUM.** Dependency: #1.
3. **Senti Sentinel** (`sentinel/`) — build as a real multi-engine platform (Graph, Behavioral, Risk, Typology, Rule, Simulation engines + specialist ML models), explicitly including **cyber risk** and **insider risk** as named domains alongside AML/CTF/sanctions/fraud/market-abuse/tax-evasion, structured operationally as monitoring → detections → investigations → alerts → responses → playbooks. **HIGH** — the single widest vision-to-code gap in the repo. Dependency: ClickHouse/Kafka (built) + World Model.
4. **Senti RIST** — scoping decision only: fold into Sentinel + `security/` Governance Center, or ship standalone. **HIGH as a decision**, not code yet.
5. **Senti Finance/Markets/Research/Analytics packs** — thin orchestration layers over existing engines; Research needs the underlying capability built too (no engine exists yet). **HIGH** (Finance/Markets), **MEDIUM-HIGH** (Research).
6. **Superpacks** (`intelligence/domain_intelligence/<domain>/`, 48 empty domains) — the specialist knowledge/reasoning layer behind the 404 agents. **HIGH** — likely the single largest, most valuable cluster in the repo. Sequence Kenya-critical domains first.
7. **Verify functional depth of existing Control Center handlers** (`command_palette.rs`, `decision_log.rs`, `knowledge_hub.rs`, `my_day.rs`, `work_inbox.rs`, `activity_timeline.rs`); wire `decision_log.rs` to the Track 0 audit-aggregation layer. **MEDIUM-HIGH.**
8. **Feature Flags** system. **MEDIUM.**
9. **Workspace Composer** — *(confirmed already built server-side: `core/api/src/api/workspace.rs`'s `compose_workspace` does real DB-driven role→template resolution with inheritance. Remaining work is seed-data completion — see below, not new engineering.)*

**Senti Control Centre — Role & Workspace Template Completion**
10. **Seed `platform_roles` for the remaining ~120 roles** (of 140 total in `roles.ts`; only 20 exist in the DB today) — key, display_name, category, description, risk_level, requires_approval, default_template. **HIGH.** Dependency: #11 below.
11. **Add the 5 missing `workspace_templates`**: `compliance`, `data_ml`, `support`, `hr`, `org_admin`, mining `workstations.ts`'s existing nav data as the source rather than inventing it fresh. **HIGH.**
12. **Fix the `company_memory`/`approvals` nav-section mismatch** in `WorkstationLayout.tsx`'s `ALL_NAV_SECTIONS` map — both are declared by seeded templates but don't exist on the frontend, so they silently vanish. **MEDIUM.** Dependency: `company_memory` needs the Company Memory feature to exist first; `approvals` can be fixed immediately (`review_queue.rs` already exists).
13. **Retire `roles.ts`'s dead `workstation` field + delete `workstations.ts`**, only after #10-11 are done and verified working end-to-end. **LOW**, cleanup, do last.

**Senti Markets v2 (backend half)**
14. **Global Market Intelligence + Market Data Engine** — symbol/instrument normalization (tickers/ISINs/FIGIs), multi-vendor ingestion beyond current yfinance/CoinGecko (Polygon, Tiingo, Alpaca, IBKR, Binance, TradingView, SEC EDGAR), corporate actions handling, market session/holiday calendars, provenance/staleness/quality scoring on every feed. **HIGH** — foundation everything else depends on; sequence first.
15. **Technical/Pattern/Volume/Regime/Volatility/Liquidity analysis engine** — standard indicators, chart pattern detection, volume profile, regime detection. **HIGH.** Dependency: #14.
16. **Quant Research Lab** (Strategy Library + Alpha Factory + Factor Research + Portfolio Research) — strategy discovery with guardrails against hallucinated "alpha," realistic-cost backtesting, decay monitoring. **HIGH**, builds on existing `backtester.py`. Dependency: #14-15.
17. **Trading Intelligence + Risk/Portfolio Intelligence** — trade plan generation, portfolio heatmaps, factor exposure; execution-*aware*, not execution. **MEDIUM.** Dependency: #14-16.
18. **Integration Layer** — MetaTrader/TradingView/IBKR/Binance/custom quant engines via MCP. **MEDIUM.** Dependency: **blocked on MCP Layer completion (AI/LLM #14 above)**.
19. **Personalization tiers** (Beginner Investor / Active Trader / Institutional) — same Senti AI, different capabilities unlocked. **MEDIUM** — reuse the Workspace Composer mechanism above, don't build a second permission system.
20. **Quant Strategy Marketplace (internal)** — compare a connected user's strategy against the accumulated validated-strategy library. **LOW for now**, sequence last — needs #16's library to actually exist first.

**Agent Runtime Platform**
21. **Formalize the fleet-level Agent Runtime Platform** (`runtime/` root) — Agent Scheduler + Agent Pool Manager + Resource Manager, with explicit `dispatcher`, `queues`, `pipeline`, `sessions`, `recovery`, `retries`, `checkpoints`, `sandbox` subcomponents. Stateless instantiation (request → load context/memory/policies → execute → save → destroy, ~300ms), pooled instances (borrow → reset → clear → return), autoscaling, per-tenant isolation, backpressure, agent versioning. **HIGH** — foundational to every agent working at any real scale; shapes how Track 1's tool-binding should be designed even before scale hits.

**Digital Workers** *(promoted from a one-line placeholder — `digital_workers/` currently fully empty)*
22. **`digital_workers/personal/`** — finance_assistant, budgeting, reminders, planning, concierge. **MEDIUM.**
23. **`digital_workers/business/`** — accountant, bookkeeper, payroll_officer, finance_manager, procurement_officer, inventory_manager, hr_assistant, customer_support, sales_assistant, compliance_officer, operations_manager. **MEDIUM.**
24. **`digital_workers/institutional/`** — risk_officer, aml_officer, fraud_analyst, auditor, regulator, treasury_officer, investment_officer, credit_officer, portfolio_manager, executive_assistant. **MEDIUM.**
25. **`digital_workers/{shared,memory,scheduling,reporting,objectives,monitoring,api}/`** — shared plumbing. **MEDIUM.** Dependency for 22-25: thin persona layer over the same agent runtime/tool-binding/memory infra already being built — not a second agent system. Worth deciding whether this and the 140-role catalog in `roles.ts` end up as one source of truth rather than two catalogs that drift apart.

**Platform & Developer Experience**
26. **AI-native Collaboration** ⭐⭐⭐⭐⭐ — multi-party co-editing on shared artifacts, tracking who-changed-what/pending approvals/conflicts. **HIGH.** Dependency: Response Composer/Artifact Engine (#1).
27. **Universal Search** ⭐⭐⭐⭐⭐ — one search bar across chat/email/invoices/ERP/spreadsheets/PDFs/Teams/WhatsApp/memory/databases. **HIGH.** Dependency: Knowledge ingestion pipelines (Data/Analytics #3) actually indexing these sources.
28. **Semantic Command System** ⭐⭐⭐⭐☆ — natural-language-executable commands ("Pay salaries," "Close books"), beyond the current navigation-only `command_palette_actions`. **MEDIUM.** Dependency: Automation & Workflow Engine (AI/LLM #6).
29. **Plugin SDK** ⭐⭐⭐⭐⭐ — third-party agents/dashboards/connectors/workflows/industry packs, "like VS Code extensions." **HIGH.** Dependency: MCP Layer completion + Model/Prompt/Capability Registry.
30. **AI Studio** ⭐⭐⭐⭐☆ — no-code agent builder for institutions. **MEDIUM.** Dependency: Plugin SDK + Superpacks.
31. **Business Units / Branch Management** — flagged ❌ in the original audit's Enterprise Multi-Tenancy section, never scoped until now. **MEDIUM.** Dependency: existing tenant/org model in `core/api/src/enterprise/`.
32. **GraphQL/gRPC API surfaces** — REST is built; these are ❌ not started. **LOW-MEDIUM**, demand-driven, don't build speculatively.

### [Data/Analytics]
1. **Company Memory** (`memory/` root, per Task 0 resolution) — organizational knowledge graph. **MEDIUM.** Dependency: Knowledge Graph.
2. **Finance Data Lakehouse** — distinct analytical product surface, extending existing ClickHouse warehouse. **MEDIUM.**
3. **Knowledge ingestion pipelines by media type** (`knowledge/ingestion/{apis,audio,databases,documents,emails,images,spreadsheets,videos,websites}/`) — only OCR (partial) exists today. **MEDIUM.**
4. **Dedicated Data Platform subsystem** — distinct from the Lakehouse (that's analytics/BI); this is the operational layer: storage orchestration, schema evolution, backup/DR, catalog+lineage, retention/lifecycle, encryption/key management, cross-region replication, ETL/ELT, data quality validation, governance, ML feature stores, institutional data-sharing interfaces. Explicitly "the missing architectural layer," a peer to the Control Plane. **HIGH.** Dependency: none blocking, but sequence early — Senti Markets, Company Memory, and the Lakehouse all end up depending on pieces of it.
5. **Reputation Engine** — business trust profile (on-time payments, tax compliance, cash-flow health) consumable by banks/insurers/suppliers with consent. **MEDIUM.** Dependency: Finance Data Lakehouse + Company Memory.
6. **Economic Network / Collective Intelligence** — supplier→manufacturer→distributor→retailer→consumer relationship modeling + anonymous cross-tenant trend analytics. **LOW**, most futuristic item in the whole backlog — revisit once Data Platform + World Model have shipped.

### [DevOps/Security]
1. **Full observability / request-replay tracing** via OpenTelemetry. **HIGH** — increasingly necessary as Planning/Automation/Sentinel introduce longer executions.
2. **Security/Governance Center** (`security/` root) — SIEM, SOC, DLP, ABAC. **MEDIUM-HIGH**, sequence after Track 1's secret hygiene lands.
3. **Chronos: `OrganizationTimePolicy` and `UserTimeProfile` objects** — the two specific things named as missing from an otherwise-built Chronos engine (confirmed absent from `platform/chronos/REMAINING_INTEGRATIONS.md`). **MEDIUM.** Dependency: none, Chronos core is stable.
4. **Chronos: Time-Travel / Replay / Temporal Queries** — flagged ❌ in the original audit, confirmed still absent. Powers "what did my business look like 18 months ago"/"undo everything after March 6." **MEDIUM.** Dependency: Audit trail + Event Store (Kafka), both already built.
5. **Service Mesh + dedicated Secrets Vault** — distinct from the ad hoc `secrets.rs` GCP integration. **LOW**, revisit once multi-region is actually being built.
6. **Split `configs/` by environment** (`development/, staging/, production/, testing/, local/`) rather than a flat placeholder. **LOW**, do when this folder gets its first real content.

### [Compliance]
1. **CDD/EDD onboarding + case management** (`compliance/` root), built against the existing `core/api/src/compliance` crate — carried from Track 1 if not already done. **HIGH.**
2. **Governance Center** (`swarms/governance/{charters,constitution,hitl_policies}/`) + `jurisdictions/` (root) legal rule packs. **MEDIUM.**
3. **Confirm the `canOnboard` design intent** — only 5 of 140 roles are marked onboardable today (superadmin, founder, hr_director, hr_manager, hr_bp). Confirm whether this is intentional (HR onboards a base role, then assigns the specific title) or more roles should be directly onboardable. **MEDIUM** — a product decision, resolve before the role-seeding task above is finalized.
4. **Customer Success Platform** — Senti monitoring its own customers' adoption/churn-risk/training-needs and proactively nudging them. **MEDIUM.** Dependency: Activity Timeline + Company Memory.

---

## Track 3 — Multi-Region Scalability & Localization

- **Jurisdiction rule packs**, split per Track 0: `fee/jurisdictions/` (tax math, existing) + `jurisdictions/` root (legal/KYC/licensing, new) per new country. **HIGH.**
- **Multi-currency ledger support** — pricing/settlement engines (FX already exists). **HIGH.**
- **Truth Platform siblings to Chronos** (Identity Truth, Policy Truth, Geography Truth) — no dedicated folders exist yet; would need new top-level scaffolding if pursued. **MEDIUM.**
- **Multi-region data residency** (Africa/Europe/N. America/Asia) with local storage + global control-plane coordination. **LOW** until a first non-Kenya customer is signed, but decide the storage-tiering/partitioning design now.
- **Additional African payment rails** (MTN MoMo, Airtel Money) + bank connectors for Nigeria/Rwanda/Tanzania/Uganda/South Africa. **HIGH** for the pan-African goal.
- **GKE autoscaling, Cloud Armor, CDN/DNS, distributed tracing** for multi-region traffic. **HIGH once a second region is committed to — must follow Track 1's security hardening, never precede it.**
- **Multi-region PKI rollout** using the rotated CA hierarchy from Track 1. **MEDIUM.**
- **Shujaa localization** (Swahili, French, Arabic, Portuguese). **MEDIUM.**

---

## Track 4 — Shujaa Training (parallel track, decoupled from Tracks 1-3's timeline)

Confirmed split:
- **`ai_lab/`** — training pipeline home: `datasets/`, `synthetic_data/`, `fine_tuning/`, `evaluations/`, `distillation/`, `reinforcement_learning/`, `red_team/`, `experiments/`. Kaggle-TPU CPT→SFT→DPO curriculum runs here.
- **`models/`** — versioned artifact registry: `registry/`, `classifiers/`, `embeddings/`, `evaluation/`, `fine_tuning/`, `shujaa/` (checkpoints, tokenizer, config).
- **`brain/shujaa/`** — thin runtime wrapper: `inference/`, `orchestration/`, `tool_use/`, `memory_bridge/`, `reasoning/`, `reflection/`, `safety/`, `self_model/`. Engineer in parallel with training — it's glue code that gets simpler to *use* as training does more of the behavioral work, but isn't blocked on training completion to start. Two structural refinements: `brain/reasoning/` should support distinct modes (deductive, inductive, abductive, causal, financial, legal, mathematical, temporal, graph, explainability), not one generic path; `brain/orchestration/` should be request_manager + tool_router + model_router + pack_router + agent_router + workflow_router + response_builder, per Task 0.3's routing division.

### Suggested curriculum sequencing
1. Web-scrape + curate real data across finance, business, law, AI/CS, Kenya/East Africa (~95% real for Continued Pretraining).
2. Generate synthetic data for SFT-stage behaviors — response style, planning, tool use, finance workflows, agent orchestration (~40-60% synthetic).
3. Stage the curriculum, not one mixed run: general reasoning → finance → business → law → Kenya/East Africa → agent behavior → tool use → long-context reasoning → evaluation.
4. Include **Time** as a first-class training dimension (calendars, amortization, settlement dates, time-series reasoning) — reason *about* time, never be the source of "now" (that's Chronos's job).
5. Include political science/public policy/public finance as factual-analytical data; explicitly exclude partisan-opinion data.
6. Build the evaluation suite before/alongside each stage so every release is benchmarked against the last.
7. Version releases like software (1.0 → 1.1 → 2.0) with a clear changelog, for easy regression rollback.

**Priority: HIGH strategically, explicitly non-blocking** — Track 1/2 engineering proceeds on its own timeline regardless of training progress.

---

## Open items still pending your input

Part 3 of the "V3 Repository Structure" was received (as an image: Packs, Registry, Workflows, Connectors, Experience, Artifact Engine, Models, Agents, Swarms, Platform, Observability, Data). Compared section-by-section against the current tree and this backlog. Result below: one real architectural fork that needs your decision before any of the affected tasks above get file paths finalized, plus a handful of new small tasks and enrichments.

### Resolved: flagship packs stay flat (Option A)

**Decided:** keep the current flat structure. `finance/`, `markets/`, `sentinel/`, `research/`, `analytics/`, and the rest of the flagship packs remain **independent root-level folders**, exactly as Track 0 already scoped them — no change to any already-planned task's file paths. `packs/` (root) stays reserved for its original Track 0 purpose: the Skills/Knowledge Marketplace, i.e. third-party and installable packs, not the first-party flagship ones.

**`pack_common/`'s shared contract layer is still worth building** — every pack, flagship or third-party, benefits from one shared contract (what a "pack" must implement: lifecycle hooks, event schemas, capability declarations). Given Option A, its natural home is **`packs/pack_common/{contracts, events, interfaces, schemas, utils}/`**, living alongside the marketplace infrastructure it primarily serves (third-party packs need this contract most), while flagship packs at root can still import from it. This is a clean foundation for the Plugin SDK (Track 2 [Backend] #29) to build on. **MEDIUM.** Dependency: none blocking, but sequence before Plugin SDK work starts.

### Smaller new tasks

1. **[Backend] `shared/` cross-language library** (`rust_lib/`, `python_lib/`, `proto/`, `schemas/`, `types/`, `constants/`, `utils/`) — doesn't exist at all today. A real gap: Rust and Python currently share nothing explicitly, which is exactly the kind of drift that causes the same constant or type to be redefined slightly differently in two languages. `proto/` also gives the GraphQL/gRPC item (Track 2 [Backend] #32) a concrete home to start from. **MEDIUM.**
2. **[Backend] Voice interface** (`experience/voice/{stt,tts,nlp,agents}/`) — promoted from a passing mention in the UI/UX Channels gap to an explicit task. **LOW-MEDIUM**, demand-driven like USSD.
3. **[Backend] Notification Center with AI-based alert grouping** (`experience/notifications/{in_app,email,sms,push}/`) — this was named in the original thoughts.md sweep ("dedupe 35 alerts into 3 categories") but never got its own numbered task in the final merge. Fixing that now. **MEDIUM.**
4. **[DevOps] Contract testing** (`tests/contract/`) — worth calling out explicitly given how API-heavy and multi-service this architecture is; a schema/contract break between two internal services is a very plausible failure mode here. **MEDIUM.**
5. **[DevOps] ADR practice** (`docs/adr/`) — lightweight, pairs naturally with the Decision Log feature already planned. **LOW.**
6. **[DevOps] Helm charts** (`infrastructure/helm/`) alongside the existing raw K8s manifests — enrichment to Track 3's GKE autoscaling item, not a new task. **LOW**, sequence with Track 3.

### Enrichments (fold into existing tasks, no new task needed)
- **Registry** (Track 2 [AI/LLM Infrastructure] #8): should explicitly contain `pack_registry/`, `tool_registry/`, `connector_registry/`, `workflow_registry/`, `capability_registry/` as named sub-components, indexing/referencing the already-built `agents/registry/` and `fee/registry/` rather than duplicating them.
- **Automation & Workflow Engine** (Track 2 [AI/LLM Infrastructure] #6): add explicit `sagas/` (saga pattern for distributed transactions — genuinely useful given the Kafka event-driven architecture) alongside the already-noted state_machine/transaction_manager/command_processor/event_processor.
- **Policy Engine** (Track 2 [AI/LLM Infrastructure] #11): give it a concrete data home — `models/rules/{business_rules,risk_rules,compliance_rules}/` as versioned, structured rule definitions, rather than leaving "policy" purely conceptual.
- **Artifact Engine** (Track 2 [Backend] #1): add explicit `signing/` (digital signatures for documents) as a named sub-component — was mentioned in thoughts.md's Document System section but never named as a concrete piece.

### Recommendation on `platform/` (applying the same logic you already approved for Memory)
The Part 3 tree shows `platform/{identity, auth, authorization, tenancy, billing, plans, quotas, audit, settings}/` as siblings to the already-built `platform/chronos/`. Auth, authorization, tenancy, and billing already exist and work (`core/api/src/auth/`, `core/api/src/enterprise/`) — following the same reasoning you accepted for `swarms/memory_sync`, I'd recommend **not** migrating that already-working code into `platform/` just for tidiness. Keep `platform/` scoped to genuinely new work — the Identity/Policy/Geography Truth engines from Track 3 — and leave auth/tenancy/billing where they already work. Flagging this so you can override it, but treating it as decided unless you say otherwise, consistent with how Memory was resolved.

### Noted, not acted on
- `experience/{web,mobile}/` vs. the current `apps/web/*` + `apps/mobile/*` — Part 3 suggests eventually consolidating the customer-facing frontends under `experience/`. Given the real migration cost (9 web workspaces + 2 mobile apps) and that we just finished consolidating `senti_control_centre/`, I'm not recommending this now — noting it exists as a future option, not a task.
- `configs/{env,app,logging,security,observability,feature_flags}/` (by concern) vs. the earlier-noted `configs/{development,staging,production,testing,local}/` (by environment) — these aren't mutually exclusive (could nest as `configs/<env>/<concern>/`), low urgency either way since the folder has no content yet.
- `connectors/` organized by connection type (data_sources/apis/systems/messaging) vs. the current domain-based organization (banking/crm/erp/hr) — noted, not changing; domain-based mapping to business capability seems more useful here and isn't causing any confusion today.

---

## Summary: what changed across this document's history

1. **Retracted:** "prune the 1,139 empty scaffold directories" — replaced with Track 0 (name/scope each root placeholder) + Task 0.2 (agent-override layer design).
2. **Corrected:** the prior audit's citation of `research/markets` as proof Senti Markets exists — that path doesn't exist; real Markets code lives in `models/senti_ml/markets/`; Senti Research (the pack) has no engine anywhere.
3. **Resolved:** Memory stays split (Company Memory only at root, fabric stays in `swarms/memory_sync`); the three routing homes (`brain/orchestration`, `intelligence/routing`, `registry/`) get one `CHARTER.md` each with a stated division of labor.
4. **Fully merged:** every item from the role/template audit, the Senti Markets v2 specification, the Data Platform and Agent Runtime Platform gaps, Digital Workers, and the full `thoughts.md` gap sweep is now in the numbered Track 1-4 lists above — nothing lives in a separate addendum anymore.
5. **Split off:** Shujaa training into its own parallel track (Track 4), decoupled from Tracks 1-3, following the Qwen CPT→SFT→DPO + Kaggle plan.
6. **Unchanged:** the security/PKI findings and Track 1 hardening tasks from `SENTI_ROADMAP.md` — none of the above affected them.
