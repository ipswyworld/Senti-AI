# Senti V2 — Layers 14-19, Full Detail

Companion to `SENTI_BUILD_LAYERS.md`'s summary section for these six layers.
Every folder count and empty-vs-real split below was verified directly against
the live filesystem (`find`) on 2026-07-13, not copied from the summary — three
real discrepancies against the original plan text were found and are called
out explicitly where they occur. These are the layers that come *after*
Layer 13 (compliance/security/audit hardening, done) and are **production**-gating,
not beta-gating — per this session's own sequencing, a closed beta does not need
any of these.

---

## Layer 14 — Genuinely New Product-Facing Subsystems

*Nothing real exists yet anywhere in the repo for these — full builds, not
wrappers. Three folders: `channels/`, `ui/`, `cli/`.*

### `channels/` — 11 subfolders, all empty except `CHARTER.md`

```
channels/api, channels/email, channels/portal, channels/push, channels/slack,
channels/sms, channels/teams, channels/telegram, channels/ussd,
channels/voice, channels/whatsapp
```

**Real, per CHARTER.md:** `email/`, `slack/`, `sms/`, `teams/`, `telegram/`,
`whatsapp/` already have **working implementations elsewhere** —
`core/api/src/integrations/`, `models/senti_ml/bots/`,
`models/senti_ml/notifications/dispatcher.py`. This folder's job for those six
is reference/consolidation, not new code — same "thin wrapper over a real
backend" pattern as Layer 12.

**Genuinely new work:** `ussd/` and `voice/` (voice needs its own
stt/tts/nlp/agents breakdown). `api/` and `portal/` are also unbuilt — likely a
unified send/receive API surface across all channels, and a self-service
channel-config admin portal, respectively (not explicitly resolved by
CHARTER.md; a follow-up scoping note before building).

**Priority:** LOW-MEDIUM per CHARTER.md, demand-driven.

### `ui/` — 2 top-level, 10 leaf subfolders, all empty except `CHARTER.md`

```
ui/web/{business,developer,institutional,landing,marketplace,personal,superadmin}
ui/mobile/{business,personal}
```

**Critical clarification (resolved by reading CHARTER.md directly, not
assumed):** this is **not** `senti_control_centre/` (the staff/admin console)
and it is **not** the same thing as task #68 ("Senti UI Runtime," marked
complete). Task #68 built the **backend half only** —
`core/api/src/ui_runtime.rs` (287 lines, real): a `UIBlock` schema and a
generic auto-detection function that turns any JSON response into renderable
block metadata (charts/tables/forms), distinct from `response_composer.rs`'s
downloadable-file artifacts. That file's own header states plainly: *"ui/
itself was 100% unimplemented... before this pass"* — meaning even after
task #68, this `ui/` folder (the actual frontend component libraries that
**consume** `UIBlock` and render it — React or equivalent) remains 100%
unbuilt. CHARTER.md's own framing: task #68 decided *what* to render, `ui/`
is *how* it renders.

**Real work needed:** actual frontend rendering components (interactive
charts, tables, forms, spreadsheets, canvas, dashboards, PDF viewer,
mini-apps) per platform target (web business/institutional/developer/
landing/marketplace/personal/superadmin, mobile business/personal), consuming
the already-real `UIBlock` contract.

**Priority:** MEDIUM per CHARTER.md. Dependency: `ui_runtime.rs` (done).

### `cli/` — 3 subfolders, all empty except `CHARTER.md`

```
cli/commands, cli/config, cli/output
```

**Real work needed:** a Developer Platform CLI, built on top of the SDKs
already scaffolded in `sdk/` (see Layer 19 below — most of those are also
empty; `sdk/rust` and `sdk/go` are the only two with real content) and the
OpenAPI spec at repo root. CHARTER.md is explicit: not a new API client
layer, a CLI that drives the existing SDKs.

**Priority:** unscoped/low. Ties to Plugin SDK (task #91, done) since a CLI
typically scaffolds/tests plugins.

---

## Layer 15 — Markets Remaining Depth

**115 empty folders under `markets/` confirmed directly** (matches the
summary's estimate). 7 top-level folders already have one real Python file
each from Layer 6 — `markets/api/integration_layer.py`,
`markets/digital_twin/market_brain.py`,
`markets/knowledge_graph/market_knowledge_engine.py`,
`markets/learning/continuous_learning_engine.py`,
`markets/quant_lab/strategy_marketplace.py`,
`markets/risk/portfolio_intelligence.py`,
`markets/screeners/personalization.py` — all their **nested** subfolders
below that top-level file are still empty.

| Folder | Empty subfolders | Real backend to wrap / extend |
|---|---|---|
| `data_engine/` | 29 (incl. 9 African + 10 global provider stubs: NSE, JSE, NGX, BRVM, DSE, ESE, GSE, RSE, USE / Alpaca, Binance, CBK, Coinbase, CoinGecko, Finnhub, FRED, NewsAPI, Polygon, Tiingo, yfinance) | Real market-data pipeline hardening + actual provider connectors — genuinely new integration work, one per exchange/data source. |
| `technical/` | 6 (chart_intelligence, indicators, order_flow, patterns, regimes, volume) | Likely thin wrappers over already-real `models/senti_ml/markets/analysis/*.py` (Layer 1 / task #80) — verify each against that file before building. |
| `risk/` (nested) | 6 (correlation, drawdown, exposure, liquidity, stress_testing, tail) | Extends the real `risk/portfolio_intelligence.py` (Layer 6) — same pattern as Layer 12's "reference the real top-level file." |
| `trading_intelligence/` | 4 (execution_awareness, session_intelligence, trade_filtering, trade_plans) | New — no existing backend found to reference. |
| `intelligence/` | 45 (by far the largest single bucket: equities/8, macro/6, events/4, news/6, portfolio_builder/7, conversational_research/3, cross_asset/1) | New — a real market-research/analysis engine, genuinely large scope on its own. |
| `quant_lab/` (nested) | 8 (alpha_factory, backtesting, factor_research, portfolio_research, strategy_decay, strategy_library, strategy_ranking, walk_forward) | Extends real `quant_lab/strategy_marketplace.py` (Layer 6). |
| `digital_twin/` (nested) | 4 (asset_nodes, propagation, relationship_graph, updates) | Extends real `digital_twin/market_brain.py` (Layer 6). |
| `prediction/` | 5 (direction, regime, scenarios, uncertainty, volatility) | New — check against `swarms/team_swarm` or `intelligence/` prediction backends for overlap before building. |
| `portfolio/` | 5 (analytics, factor_exposure, heatmaps, hedging, optimization) | Extends real `risk/portfolio_intelligence.py`. |
| `research_institute/` | 6 (anomaly_research, factor_discovery, knowledge_graph, paper_ingestion, publications, validations) | New. |
| Small/flat | `alerts/`, `calendar/`, `fundamentals/`, `market_memory/`, `replay/`, `watchlists/` (each empty, no nesting) | New, individually small scope each. |

**Sequencing note:** `technical/`, `risk/` (nested), `quant_lab/` (nested),
`digital_twin/` (nested), and `portfolio/` are the cheapest — they extend
already-real Layer 6 files, same wrapper pattern as Layer 12. `data_engine/`
(provider connectors) and `intelligence/` (45 empty folders alone) are the
real heavy lifting in this layer.

---

## Layer 16 — Brain/Shujaa Deep Cognitive Subsystems

**110 empty folders confirmed directly** under `brain/shujaa/` (matches the
summary). Already tracked as tasks #130-133 — no new tasks needed, just
execution. Real breakdown:

| Folder | Empty subfolders | What each is |
|---|---|---|
| `cognitive_core/` | **46** | By far the largest: `capability_awareness/` (6: agent_pool_status, fallback_planner, fee_availability, model_availability, service_capability_api, tool_registry_reader), `cognitive_modes/` (8: creative, fast, finance, markets, planning, research, sentinel, teaching), `executive_function/` (6: completion_review, goal_decomposition, progress_monitor, replanning, task_scheduler, task_switching), `predictive/` (3: forecasting, scenario_reasoning, simulation), `resource_awareness/` (5: compute_budget, degradation_planner, gpu_monitor, model_selector, queue_manager), `self_improvement/` (5: failure_learner, human_feedback, pattern_store, post_mission_reflection, routing_optimizer), `temporal_reasoning/` (5: calendar, deadline_tracker, forecasting, historical, relative_time), `thinking_budget/` (4: allocator, early_exit, mode_budgets, resource_adjuster), plus 4 flat ones (confidence_engine, introspection, meta_reasoning, strategy_selection). |
| `reasoning/` | **13** | deductive, inductive, abductive, causal, financial, legal, mathematical, temporal, graph, confidence, explanations, traces, validation — the "12 dedicated mode implementations" the summary references (13 counted directly; one more than estimated). `brain/shujaa/reasoning/__init__.py` (already real, this session confirmed it dispatches by `ReasoningMode` enum) currently handles all of these through one generic LLM-prompted dispatch function — these empty folders are presumably meant to hold mode-*specific* logic beyond generic prompting (e.g. `mathematical/` doing real symbolic/numeric verification, not just asking the model to "reason mathematically"). |
| `perception/` | **11** | attachment_handler, context_builder, document, emotion_detector, entity_extractor, intent_extractor, multimodal, normalizer, text, vision, voice. `brain/shujaa/perception/__init__.py` (already real) currently only does generic text normalization — these are the modality-specific handlers (vision, voice, document parsing) it doesn't have yet. |
| `inference/` | **1** (the folder itself, no subfolders) | Not a build task — task #130 is specifically to **document the decision** of what this folder is for, since `brain/shujaa/`'s real inference already happens via `ml_workers/` (the 5 deployed workers) and `adapters/` (backend selection) — `inference/` may be redundant with those, or may be a distinct real concept. Resolve via CHARTER before writing any code here. |

**Sequencing note:** given this session just fixed the "brain/shujaa was
never booted" gap (task #161's sibling problem, one layer up — see
`brain/shujaa/api/server.py`), building these 110 subsystems now has a real,
live place to land (the `shujaa_cognitive_api` service), rather than being
built into a service that still doesn't run.

---

## Layer 17 — Packs Marketplace (genuinely 0% built)

**48 empty folders confirmed directly** under `packs/` (matches the
summary), plus a real `packs/CHARTER.md`:

```
packs/agent, packs/business_function, packs/capability, packs/developer,
packs/domain, packs/foundation, packs/industry, packs/integration,
packs/jurisdiction, packs/marketplace, packs/template, packs/workflow
```

Per `packs/CHARTER.md`'s already-resolved scope: this is the **third-party
Skills/Knowledge Marketplace**, explicitly distinct from the flagship packs
(`finance/`, `markets/`, `sentinel/`, `research/`, `analytics/` — those stay
flat root folders, covered by Layers 12 and 15, not this layer).

**Real foundation already exists to build on:** `core/src/pack_common/`
(real contract layer, Layer 3) and `plugin_sdk.rs` (task #91, done). Nothing
in `packs/` itself exists beyond these 12 pre-scaffolded category folders.

**Real work needed:** marketplace mechanics — listing, discovery,
install/uninstall flow, versioning, per-category pack schemas (agent packs
vs. workflow packs vs. jurisdiction packs are genuinely different shapes).
This is a full, real marketplace product, not a wrapper.

---

## Layer 18 — Knowledge / Fee / Runtime Remaining Depth

*Smaller, more contained pockets than 15-17.*

### `knowledge/cag/` — 6 empty subfolders

```
knowledge/cag/company_profiles, embeddings_cache, exchange_rates,
market_summaries, tax_rules, ttl_manager
```

**Correction against the plan doc:** the summary estimated "44 empty" for
this folder — verified directly, it's **6**, not 44 (the 44 was likely
double-counting `knowledge/ingestion/`'s already-real subtree, or a stale
estimate from before this session's earlier work). Real scope: a
cache-augmented-generation layer, distinct from the already-real
`knowledge/ingestion/` (Layer 1).

### `fee/` compute/cache/compliance — partially real already

```
fee/compute_engines/{accounting,banking_risk,crypto,insurance,investments,
  loan,markets,payroll,tax,treasury}_engine  (10 empty)
fee/calculators  (empty)
fee/compliance   (empty)
fee/cache/{l1,l2}  (empty)
```

**Important finding, verified directly:** `fee/cache/` is **not** fully
empty — `fee/cache/src/lib.rs` is a real, working Rust module (`Lazy<Mutex<
HashMap<String, Value>>>`-backed L1 in-memory cache, confirmed by reading it)
sitting alongside the empty `l1/`/`l2/` subfolders. Before building anything
here: verify whether `l1/`/`l2/` are meant to be Python/config wrappers
around that real Rust cache (matching this session's established pattern)
rather than a second cache implementation. Same verify-before-build caution
applies to `compute_engines/*` and `calculators/` — check `fee/src/formulas/`
(already real) first; the plan doc's own framing is "likely mostly a
wrapper/cache layer, not new math," not confirmed either way yet.

### `runtime/` observability — 5 empty subfolders

```
runtime/api, runtime/logging, runtime/metrics, runtime/monitoring,
runtime/tracing
```

Real scope: the observability half of Layer 3's `senti-fleet-runtime`
(`runtime/` crate — `pool_manager.rs`, `scheduler.rs`, `resource_manager.rs`,
`invocation.rs`, all real per `SENTI_BUILD_LAYERS.md`'s own #86 entry) that
Layer 3 didn't build — a real metrics/tracing surface over the already-real
pool/scheduler, not a new runtime.

---

## Layer 19 — Long-Tail Expansion & Tooling

*Lowest priority — genuinely fine to defer indefinitely.*

| Folder | Real count (verified) | Scope |
|---|---|---|
| `jurisdictions/*` | 120 empty (16 top-level jurisdiction folders) | Per-country agents/fee_extensions/languages/laws/packs/regulations beyond Kenya — Track 3 #110, already scoped, just needs executing here. |
| `connectors/*` | 71 empty, 17 category folders (accounting, ai, banking, cloud, communication, crm, developer, enterprise, erp, external_data, hr, marketplace, ml_integrations, payments, productivity, project_management + more) | Additional AI providers beyond what's wired, additional accounting/payment/ERP/CRM integrations. |
| `models/*` (root) | 12 empty (classifiers, datasets, embeddings, evaluation, fine_tuning, ocr, rerankers, shujaa, speech, translation, vision) | Mostly Track 4 ML-training territory, not backend work. `models/registry/` and `models/senti_ml/` are real and NOT part of this — don't touch. |
| `sdk/` | **Correction against the plan doc, real finding:** the summary said "only `sdk/rust` is real today" — verified directly, that's wrong on two counts. `sdk/go` has **7 real files** (never mentioned in the plan at all), and there are **duplicate, empty sibling folders** sitting alongside real ones: `sdk/py` (empty) next to `sdk/python` (1 file, real), `sdk/rs` (empty) next to `sdk/rust` (2 files, real), `sdk/ts` (empty) next to `sdk/typescript` (1 file, real). `sdk/csharp`, `sdk/excel`, `sdk/java`, `sdk/php`, `sdk/ruby`, `sdk/sheets` are genuinely empty, no duplicate. **Recommendation: the three duplicate-empty folders (`py`, `rs`, `ts`) are very likely dead scaffolding, not real future work** — worth a deliberate decision (fold, per this session's established "defer don't delete" convention) before Layer 19 execution, rather than treating them as 3 more languages to build. |
| `docs/` | 6 files across 12 category folders (api, architecture, decisions, deployment, development, images, incident-playbooks, integrations, operations, security, tutorials, user-guides) | Dedicated documentation site — mostly empty. |
| `scripts/` | 17 files across 13 category folders (agents, backup, benchmarking, cleanup, deploy, deployment, ops, security, setup, utilities + 3 more) — **note `deploy/` and `deployment/` both exist**, possible naming duplication worth a quick check before adding to either. | Operational tooling. |
| `tests/` | 3 files across 9 category folders (acceptance, chaos, integration, load, performance, regression, security, ui, unit) | Dedicated top-level test suites beyond the inline `#[cfg(test)]`/direct-execution verification this whole multi-session build has used so far. |
| `configs/` | 1 file across 5 environment folders (development, local, production, staging, testing) | Per-environment config split — already tracked as task #106. |
| `docker/` | 3 files across 6 folders (backend, databases, frontend, infrastructure, monitoring, workers) | Per-service compose split. |
| `analytics/` | 2 files across 5 folders (bi, clickhouse, grafana, metrics, prometheus) | Observability stack config — ties to task #101 (full observability/request-replay tracing). |

---

## Cross-layer notes

- **Nothing in Layers 14-19 blocks a closed beta.** Per this session's own
  sequencing (compile check → #161 → Layer 13 → integration smoke test →
  beta), these six layers are the path from beta to full production.
- **Three real corrections found against the original plan doc** this pass:
  `knowledge/cag/` is 6 empty folders, not 44; `sdk/` has a real `go`
  implementation the plan never mentioned, plus 3 likely-dead duplicate empty
  folders (`py`/`rs`/`ts`) sitting next to their real counterparts; `fee/cache/`
  already has one real Rust file, it isn't purely empty scaffolding.
- **Recommended execution order**, cheapest/most-connected first: Layer 18
  (small, several pieces already partially real) → Layer 15's already-real
  extensions (technical/risk/quant_lab/digital_twin/portfolio nested
  subfolders) → Layer 16 (now has a real place to run, post-#161) → Layer 14
  (three genuinely new, self-contained products) → Layer 17 (full new
  marketplace) → Layer 19 (lowest priority, mostly tooling/ops, explicitly
  fine to defer).
