# Senti AI System Audit & Roadmap

**Author:** Principal FinTech Architect / Core Systems Auditor (Claude, Antigravity session)
**Date:** 2026-07-07
**Workspace audited:** `C:\Users\LENOVO\Desktop\senti_v2` (commit `89d8c98e`)
**Inputs synthesized:** live repository (19,775-node/26,584-edge graphify knowledge graph, 1,243 files, ~948k words), `SENTI_V2_ARCHITECTURAL_AUDIT.md` (2,357-line prior audit dated same day), `thoughts.md` (8,075-line founder/AI planning transcript), plus a targeted secrets/credential sub-audit performed for this report.

---

## 1. Existing System Inventory (What We Have)

### 1.1 Implemented Capabilities

**Agent & Swarm Runtime — structurally complete, functionally inert.**
404 agents exist as `.toml` definitions (197 Customer, 85 Platform, 122 Team) under `agents/`, all correctly parsed and hydrated into `agents/registry/src/hydrator.rs`. Every supporting mechanic around an agent is built and cited: lifecycle (`agents/base/src/lifecycle.rs`, `agents/registry/src/lifecycle.rs`), memory/context/communication/messaging (`agents/base/src/{memory,context,communication,messaging}.rs`), discovery, permissions, security, scheduling, monitoring, recovery, versioning, templates, policies, metrics, replay, events, audit, billing. Swarm control plane (`swarms/control_plane/`), governance (`swarms/governance/`), missions/task-DAG planner (`swarms/missions/`), memory sync (`swarms/memory_sync/`), and platform/team/customer swarms all have real Rust source, not stubs.

However — **0 of 404 agents have a system-prompt file, a tool binding, or a worker binding.** "Hydrator wired = Yes" only means the TOML loads into the registry; it does not mean the agent can execute a task. This is the single most consequential fact in this audit (see §3).

**Finance Engine (FEE) — real and substantial.** 659 financial formulas implemented in Python (`models/senti_ml/tools/formulas/`) and mirrored/accelerated in Rust (`fee/src/`, compute engines for accounting/loan/payroll/tax), compiled to WebAssembly (`experience/interactive_engine/wasm_dist/senti_fee_wasm.js`). Double-entry ledger, journal, trial balance, P&L, balance sheet auto-generation (`models/senti_ml/business/gl/engine.py`). Budget engine, credit scoring engine, treasury engine (liquidity buffers), tax engine (KRA-specific), payroll engine all exist as working Python modules.

**Chronos time engine — fully built.** Global clock, fiscal calendars, recurrence engine, and holiday packs for Kenya, South Africa, Nigeria, Rwanda, Uganda, Tanzania, UK, and USA (`platform/chronos/src/`), with WASM bindings.

**Memory Fabric — built and wired to Qdrant.** Semantic, episodic, procedural, conversation, and working memory all implemented (`swarms/memory_sync/src/*_memory.rs`), with retention policies, compression, and summarization.

**Security & Auth — built (with critical hygiene failures, see §2.3).** JWT, passkeys/WebAuthn, OIDC, SCIM, rate limiting, session auth, RBAC extraction (`core/api/src/auth/`), envelope encryption, audit chains, PII-aware observability, ModSecurity WAF rules, Postgres row-level security (`core/api/src/db/rls.rs`).

**Integrations — real, Kenya-first.** M-Pesa STK Push/B2C with GL posting (`models/senti_ml/business/payment_links_engine.py`), Equity Bank JENGA Open Banking connector, WhatsApp/Telegram bots, Slack and MS Teams connectors, SendGrid/Africa's Talking notification dispatch, POS verticals for clinic/pharmacy/restaurant, webhook simulator with 8 simulated event types, a Safaricom-aware sandbox environment.

**Markets — real market data + backtesting.** yfinance/CoinGecko/NewsAPI ingestion, VADER sentiment on news, walk-forward and Monte Carlo backtesting (`models/senti_ml/markets/strategy/backtester.py`). No live trade execution, and ETFs/options/futures/bonds have DB schemas but no data feed wired.

**Document/BI generation — real.** DOCX/XLSX/PPTX/PDF/CSV generation for ESG reports, annual reports, payslips, invoices (`experience/artifact_engine/docgen/`); receipt OCR via Tesseract + Claude Vision.

**Data platform — real.** ClickHouse warehouse (`data/warehouse/clickhouse/init.sql`), 20 Postgres migrations, Kafka consumers/producers, Redis caching, GCS/S3 storage abstraction.

**Control Center UX — partially real, unassessed depth.** `core/api/src/api/` contains handler files for several capabilities thoughts.md flagged as "still missing": `command_palette.rs`, `decision_log.rs`, `knowledge_hub.rs`, `my_day.rs`, `work_inbox.rs`, `activity_timeline.rs`, `workspace.rs`, `team.rs`. **Their functional completeness was not verified in this audit** — treat as "scaffolded, unknown depth" rather than "built" or "missing." One unified React/Vite/TS/Tailwind/Zustand superadmin console exists (with two stale duplicate copies — see §3).

### 1.2 Tech Stack & Architecture

| Layer | Stack |
|---|---|
| Control plane / backend | Rust workspace (`Cargo.toml`, 30+ member crates), Axum 0.7 web framework, `sqlx` 0.7 (Postgres), `clickhouse` 0.11, `rdkafka` 0.36, `deadpool-redis`, `webauthn-rs`, `jsonwebtoken`, `oauth2`, `aes-gcm`/`hkdf` for envelope encryption |
| AI/ML | Python (`models/senti_ml/`), Ollama-hosted `senti-shujaa` model (external), PyTorch tiny MLP classifiers (19 of them) for domain routing, Qdrant vector store |
| Frontend (web) | React 18.3 + Vite 5 + TypeScript + Tailwind 3 + Zustand, 9 npm workspaces (`personal`, `business`, `institutional`, `developer_portal`, `marketplace`, `landing`, `control_center`, `hr`, `shared`) plus a separate `control_panel/superadmin` app |
| Mobile | React Native (Expo-style config) — `apps/mobile/{personal,business}` |
| Data | PostgreSQL (system of record + RLS), ClickHouse (OLAP), Kafka (event bus), Redis (cache/session), Qdrant (vectors), object storage (GCS/S3 abstraction) |
| WASM | Rust→WASM for the fee engine and Chronos, shipped to `experience/interactive_engine/wasm_dist/` and `platform/chronos/wasm/` |
| Infra/deploy | Docker Compose (dev + prod), Kubernetes manifests (`infrastructure/kubernetes/`), Terraform (`infrastructure/terraform/`), Nginx + ModSecurity WAF, Prometheus/Grafana, PKI via internal CA (`pki/`) |
| SDKs | TypeScript, Python (scaffold only), Rust, Go — plus `openapi.yaml` at repo root |

### 1.3 Active Integrations

| Integration | Status |
|---|---|
| M-Pesa (Safaricom Daraja) | ✅ Built — STK Push, B2C, sandbox shortcode support |
| Equity Bank JENGA (Open Banking) | ✅ Built |
| WhatsApp / Telegram / SMS | ✅ Built |
| Slack / MS Teams | ✅ Built |
| Email (SendGrid) / Africa's Talking | ✅ Built |
| Other African bank connectors | ❌ Not started (Equity is the only bank) |
| CRM/ERP/HRM external systems (Salesforce, SAP, HubSpot, etc.) | ❌ Not started |
| Payment gateways beyond M-Pesa (Stripe, PayPal) | ❌ Not started |
| Google Workspace / Microsoft 365 / GitHub / Jira / Notion | ❌ Not started (only Excel/Sheets add-ins exist) |
| Live market trade execution (brokers/exchanges) | ❌ Not started |

---

## 2. Gap Analysis & Missing Capabilities (What is Missing)

### 2.1 Omissions from thoughts.md

thoughts.md is best read as three layers: (a) the Control Center / agent-org philosophy, (b) an exhaustive capability checklist ("Core Intelligence" through ~24 numbered platform sections), and (c) a later, more ambitious architectural layer (World Model, Planning Engine, Sentinel-as-platform, Response Composer, Senti UI Runtime, Truth Platform siblings). Cross-referencing against the code:

**Fully absent, explicitly named as top priority by the founder's own ranking ("Missing Foundational Systems," thoughts.md):**
1. **Planning and Execution Engine** — long-running, pausable/resumable goal decomposition. Called out in thoughts.md as *the single most important omission*. Code reality: `brain/shujaa/cognitive_core/executive_function/` is 100% empty.
2. **World Model** — entity/relationship graph (owns/works-with/owes/subscriptions). Code reality: `world_model/` is an empty top-level scaffold directory; Knowledge Graph work in `intelligence/knowledge_graph/` is also empty.
3. **Simulation Engine / Digital Twin** ("what if we hire, VAT changes, FX shock"). Code reality: `intelligence/digital_twin/` empty; no scenario/Monte Carlo simulation beyond markets backtesting.
4. **Trust and Explainability Layer** (confidence, sources, reasoning chain on every answer). Code reality: Citation Engine, Hallucination Detection, Answer Verification, Truth Hierarchy are all ❌ not started.
5. **Automation and Workflow Engine** (real business workflows: invoice→OCR→approval→accounting→payment→notify→archive). Code reality: `workflows/` is empty; only isolated point solutions (OCR engine, payment links engine) exist, not a connecting workflow layer.

**Shujaa's own internal architecture** — Planner, Thinker, Narrator, Tool Router, Memory Router, Policy Router, Knowledge Router, Swarm Router, Context Builder, Reflection/Verification/Critic/Self-Improvement Loops, Citation Generator, Truth Checker, Hallucination Detector, Safety Evaluator, Cost/Time Controllers — **all 100% empty scaffolding** under `brain/shujaa/`. Only the Ollama client wrapper (`brain/shujaa/ml_workers/llm_worker.py`) and embedding/search workers exist.

**Sentinel** — thoughts.md describes an entire second AI platform: Graph Engine, Behavioral Engine, Risk Engine, Typology Engine, Rule Engine, Simulation Engine, GNN/sequence-transformer ML models, a "financial sequence language" for anomaly detection, AlphaGo-style self-play for synthetic fraud scenarios, and a dedicated LoRA "Sentinel Adapter" on top of Shujaa. Code reality: `sentinel/` is an empty top-level directory; the only related code is PEP fuzzy-matching in `core/api/src/compliance/watchlist.rs`. This is the largest single vision-to-code gap in the entire audit.

**Senti RIST** — proposed as one of the ~15 flagship packs (Risk, Intelligence, Security, Trust). **Confirmed completely absent** from code, schema, and docs (per prior audit's Pack Inventory).

**Response Composer / Artifact Engine / Senti UI Runtime** — the later-stage vision of one query producing a coordinated bundle of document + spreadsheet + dashboard + slide deck, with an "Artifact Graph" tracking dependencies between generated artifacts. Code reality: individual generators exist (docgen, OCR, excel export) but no composer/classifier layer sits between agent output and these renderers, and no in-chat interactive canvas exists.

**Truth Platform siblings to Chronos** (Identity Truth, Policy Truth, Geography Truth engines) — proposed as parallel foundational engines to Chronos. None exist; `jurisdictions/` (the closest analog) has only empty per-country folders.

**Governance Center, Workspace Composer, Feature Flags, Command Palette (execution layer, not just route stub), Universal Search, Notification grouping, AI-native Collaboration, Semantic Command System, Plugin SDK, AI Studio (no-code agent builder), Finance Data Lakehouse (as a distinct product), Full observability/request-replay tracing, layered Policy Engine, Customer Success Platform** — all described at length in thoughts.md's final "still missing" sections; none have corresponding implementation beyond isolated fragments (RBAC exists; a general Feature Flag system does not; OpenTelemetry/distributed tracing is absent per the prior audit's Infrastructure section).

**Company Memory** (organizational knowledge graph linking decisions, incidents, policy changes, people, and systems) — thoughts.md's closing recommendation. No code exists; this is a genuinely novel differentiator worth sequencing deliberately rather than losing in the backlog.

### 2.2 Omissions from SENTI_V2_ARCHITECTURAL_AUDIT.md still unaddressed

Carried forward verbatim from the prior audit's "Gaps & Recommendations," confirmed still open as of this session:

1. Broken `docker-compose.yml` build context for `validation_svc` (points at non-existent `./senti_validation`) — blocks `docker-compose build` from a clean checkout.
2. No system-prompt markdown files for any of the 404 agents.
3. No `[[tools]]` / `[[workers]]` bindings in any agent TOML — agents cannot call tools.
4. No live trade execution interface for Senti Markets.
5. Only one working bank connector (Equity JENGA).
6. No automated data-retention deletion jobs (consent/retention tables exist, unused).
7. No distributed swarm blackboard/consensus/leader-election — "swarms" are currently static dependency-graph plans, not dynamic multi-agent collaboration.
8. No GKE autoscaling / Cloud Armor policies — GCP deployment phase is at 0%.
9. No distributed tracing (Jaeger/OpenTelemetry).
10. 1,139 empty scaffold directories and duplicate SuperAdmin React consoles (`apps/web/control_center`, `apps/web/hr`, `control_panel/superadmin` are byte-identical clones) still unpruned.

### 2.3 Technical Gaps: Security, Logging, Error Handling, Data Privacy

A dedicated secrets/credential sub-audit was run for this report (not present in the prior audit) and found issues serious enough to gate everything else in Phase 1:

| # | Finding | Severity | Location |
|---|---|---|---|
| 1 | Root CA private key **and 17 service TLS private keys are committed to git** (tracked since the initial commit) | **CRITICAL** | `pki/ca/ca.key`, `pki/certs/*/tls.key` (incl. `senti-mpesa`, `senti-control-plane`, `senti-fee-engine`) |
| 2 | Hardcoded dev-fallback secrets compiled into the backend, will silently activate if env vars are unset | **CRITICAL** | `core/api/src/config.rs` (JWT_SECRET, HASH_SALT, WhatsApp tokens), `core/api/src/main.rs` (DB/Redis passwords) |
| 3 | `.env` with a real-format `MASTER_ENCRYPTION_KEY` (base64) and the same JWT/hash-salt dev values committed to git | **CRITICAL** | `senti_v2/.env` |
| 4 | `.gitignore` does not exclude `pki/`, `*.key`, or `secrets/` — the leak is structural, not a one-off mistake | **HIGH** | `.gitignore` |
| 5 | `docker-compose.yml` ships default passwords for Postgres/Redis/ClickHouse via `${VAR:-senti_dev_pass}`-style fallbacks | **HIGH** | `docker-compose.yml` |
| 6 | `secrets.rs` falls back to plain env vars with no secure-storage enforcement outside GCP | **MEDIUM** | `core/api/src/integrations/secrets.rs` |

Beyond secrets: the prior audit's dead-code scan found **exactly one TODO marker in the entire 1,243-file corpus.** For a codebase this size with this much scaffolding, that is not a sign of completeness — it indicates that incomplete work is represented as *empty directories* rather than *marked-incomplete code*, which is easy to overlook when skimming a file tree, and that no systematic `unwrap()`/`panic!`/error-swallowing audit has been done. Recommend a `clippy::unwrap_used` deny-lint pass and a logging/observability audit (no OpenTelemetry, no confirmed structured-log correlation IDs beyond `tracing` crate presence) before Phase 1 exit.

Data privacy: consent and retention exist as DB tables only; nothing enforces them. No DLP, data masking, or SIEM/SOC tooling exists despite being architected for in thoughts.md.

---

## 3. Codebase vs. Documentation Discrepancies

- **"404 agents" reads as complete; it is 0% functionally complete.** The registry, hydrator, lifecycle, memory, and permissions machinery around agents is genuinely well-built — but every agent is an empty shell with no prompt, no tools, and no workers. A stakeholder reading `SENTI_V2_CHECKLIST.md` or the agent count could reasonably believe Senti has 404 working AI employees; it has 404 database rows describing employees who haven't been hired yet.
- **Senti RIST and Sentinel are discussed at length across thoughts.md as flagship, heavily-differentiated products** (Sentinel alone gets a multi-page architecture: GNNs, sequence transformers, AlphaGo-style simulation), yet **RIST does not exist anywhere in the codebase** and Sentinel is a single empty directory plus one watchlist matcher. This is the widest single gap between narrative ambition and shipped code.
- **Shujaa is described as the philosophical core of the entire product** ("Senti → Control Plane → Shujaa → Superpacks → Agents"), but its cognitive architecture directory (`brain/shujaa/cognitive_core/`) is **100% empty**. What exists is a thin Ollama HTTP client. The "brain" of Senti is currently a network call to an external model with no reasoning, planning, reflection, or verification wrapped around it.
- **Security documentation implies a mature posture** (`docs/security/MASVS_AUDIT.md`, three incident-response playbooks) while the actual repository has a committed CA private key and hardcoded production-fallback secrets. The *documentation and design* of the security layer (RBAC, WebAuthn, envelope encryption, audit chains) is genuinely strong; the *artifact hygiene* around secrets contradicts that maturity.
- **`docker-compose.yml` cannot currently be stood up from a clean checkout** (broken `validation_svc` build context), which contradicts any documentation implying the stack is dev-ready out of the box.
- **Three byte-identical copies of the SuperAdmin/Control Center React app exist** (`apps/web/control_center`, `apps/web/hr`, `control_panel/superadmin`), which will silently diverge the moment any one of them is edited — a discrepancy between the "one adaptive workspace, one UI template" philosophy in thoughts.md and the actual repository state (three templates, not one).
- **Correction (see `SENTI_TODO.md`):** a follow-up pass mapped all 369 root-level empty-scaffold directories against `thoughts.md` individually. The great majority (World Model, Sentinel, Planning Engine, Workflows, UI Runtime, Company Memory, Superpacks under `intelligence/domain_intelligence/`, etc.) are **intentional placeholders for named, high-value capabilities**, not dead scaffolding — the earlier framing of them as inflation/cruft in this report was wrong and is superseded by `SENTI_TODO.md`. The one confirmed genuine duplication is the SuperAdmin React app (three byte-identical copies, see above) — that finding stands. The 46 flat `agents/<domain>/` folders (e.g. `agents/aml/`, `agents/banking/`) alongside the populated `agents/customer/<domain>/` equivalents were confirmed by the founder to be an intentional future per-domain agent-override layer, not a duplicate to delete.

---

## 4. Exhaustive Phased Execution Backlog

## Phase 1: Kenya Stability & Core Hardening

**Goal:** the platform is safe to run in production for a Kenyan customer, the repo builds cleanly from a fresh checkout, and at least the Kenya-critical agents can execute real tasks end-to-end.

### [DevOps/Security]
1. **Revoke and rotate the entire PKI hierarchy.** Generate a new CA, reissue all 17 service certificates, and purge `pki/ca/ca.key` + all `tls.key` files from git history (`git filter-repo` or BFG). **Priority: HIGH.** Dependency: none — do this first; nothing else in this phase should be considered "secure" until it's done.
2. **Rotate `JWT_SECRET`, `HASH_SALT`, `MASTER_ENCRYPTION_KEY`, DB/Redis passwords.** Remove all hardcoded fallback values from `core/api/src/config.rs` and `main.rs`; make the process **fail to start** if a required secret env var is absent in `APP_ENV=production`. **Priority: HIGH.** Dependency: none, parallel with #1.
3. **Fix `.gitignore`** to exclude `pki/ca/`, `pki/certs/*/tls.key`, `.env`, `.env.production`, `secrets/`. **Priority: HIGH.** Dependency: #1/#2 (do after rotation, so the fix doesn't just hide a still-leaked key).
4. **Add a secret-scanning CI gate** (gitleaks or trufflehog) to `.github/workflows/security-scan.yml` so this cannot silently recur. **Priority: HIGH.** Dependency: #1–#3.
5. **Fix the `validation_svc` build context** in `docker-compose.yml` — write a `Dockerfile` for the Java validation service under `core/validation/java_validation_service/` and correct the compose path. **Priority: MEDIUM.** Dependency: none.
6. **Remove default password fallbacks** from `docker-compose.yml`/`docker-compose.prod.yml` for Postgres/Redis/ClickHouse; require explicit `.env` values with no baked-in defaults for prod compose file. **Priority: HIGH.** Dependency: #2.
7. **Delete only the two redundant SuperAdmin app copies** (`apps/web/control_center`, `apps/web/hr`), keeping `control_panel/superadmin` as canonical (or vice versa — pick one and update `package.json` workspaces + CI accordingly). **Do not prune the empty scaffold directories** — see `SENTI_TODO.md` for the corrected mapping; most of them are unbuilt capability placeholders, not cruft. **Priority: MEDIUM.** Dependency: none.
8. **Add a `clippy::unwrap_used` / `clippy::panic` deny-lint pass** across Rust crates to surface unhandled error paths before they hit Kenyan production traffic. **Priority: MEDIUM.** Dependency: none.

### [Backend]
1. **Define real `[[tools]]`/`[[workers]]` bindings for the Kenya-critical agent subset**: `tax.*`, `banking.*`, `sacco.*`, `compliance.aml`, `compliance.kyc`, `integrations.m_pesa`, `integrations.open_banking`. Implement the dispatch logic currently missing from `agents/base/src/tools.rs`. **Priority: HIGH.** Dependency: security hardening above (do not wire live money-moving tools on top of leaked credentials).
2. **Write system-prompt markdown files** for that same Kenya-critical subset first, not all 404 at once. **Priority: HIGH.** Dependency: none, parallel with #1.
3. **Harden M-Pesa integration**: C2B validation/confirmation callback handling, STK timeout/reversal flows, idempotent reconciliation on webhook retries. **Priority: HIGH.** Dependency: #1.
4. **Formalize the Open Banking abstraction** so a second bank connector (e.g., KCB, Co-operative Bank) is a config/adapter addition, not new core code; ship at least one additional connector. **Priority: MEDIUM.** Dependency: none.
5. **Verify the three SuperAdmin app clones are actually reconciled**, not just deleted — audit for behavioral drift between them before deletion in case one has newer fixes the others lack. **Priority: MEDIUM.** Dependency: DevOps #7.

### [AI/LLM Infrastructure]
1. **Build a minimal Shujaa Planner/Router** to replace the empty `brain/shujaa/cognitive_core/` — even a single-step "classify intent → pick tool → call → return" loop unblocks the "definition-only agent" problem at its root. **Priority: HIGH.** Dependency: Backend #1 (tool bindings must exist for the router to call).
2. **Add automatic fallback/error handling** for when the Ollama `senti-shujaa` model is unreachable (currently hard-errors). **Priority: HIGH.** Dependency: none.

### [Data/Analytics]
1. **Audit and confirm Postgres RLS coverage** on every tenant-scoped table across all 20 migrations (RLS logic exists in `core/api/src/db/rls.rs`/middleware, but per-table coverage was not verified in either audit). **Priority: HIGH.** Dependency: none.
2. **Implement automated data-retention deletion jobs** for consent/PII tables that currently exist schema-only. **Priority: MEDIUM.** Dependency: none.

### [Compliance]
1. **Build a real CDD/EDD onboarding workflow** — today only PEP fuzzy-matching exists (`core/api/src/compliance/watchlist.rs`); there is no structured customer due-diligence flow, which is a real regulatory exposure for a Kenyan fintech (CBK/SASRA expectations). **Priority: HIGH.** Dependency: none.
2. **Build minimal case management** for compliance/AML investigations (currently absent). **Priority: MEDIUM.** Dependency: Compliance #1.

---

## Phase 2: Senti AI Capability Expansion

**Goal:** build the capabilities thoughts.md identifies as the real differentiators, in the order the founder's own "top 5 missing foundational systems" ranking implies, without re-litigating what Phase 1 already stabilized.

### [AI/LLM Infrastructure]
1. **Planning & Execution Engine** — long-running, pausable/resumable goal decomposition, replacing the current static task-DAG planner. **Priority: HIGH.** Dependency: Phase 1 Shujaa Planner/Router.
2. **World Model** — entity/relationship graph (owns / works-with / owes / subscriptions). **Priority: HIGH.** Dependency: existing Memory Fabric (built) + a real Knowledge Graph implementation (currently scaffolding only).
3. **Trust & Explainability Layer** — surface confidence, sources, reasoning chain, and policies-checked on every answer. **Priority: HIGH.** Dependency: Citation Engine + Hallucination Detection (both must be built; currently ❌).
4. **Simulation Engine / Digital Twin** — scenario modeling (hiring, VAT change, FX shock, supplier loss). **Priority: MEDIUM.** Dependency: World Model (#2) + Finance Core forecasting (not yet started).
5. **Automation & Workflow Engine** — real cross-system business workflows (invoice→OCR→categorize→approval→post→pay→notify→archive), not isolated agent calls. **Priority: HIGH.** Dependency: Phase 1 tool-calling.
6. **Bind tools/workers to the remaining ~390 non-Kenya-critical agents**, batched by pack (markets, personal_finance, erp, legal, etc.). **Priority: MEDIUM.** Dependency: the tool-binding pattern established in Phase 1.
7. **Distributed swarm consensus** (shared blackboard, leader election, quorum) so "swarms" become real dynamic collaboration instead of a static dependency graph. **Priority: MEDIUM.** Dependency: existing Communication bus + Control Plane (both built).

### [Backend]
1. **Response Composer + Artifact Engine** — a classification/orchestration layer that turns one user request into a coordinated bundle (doc + spreadsheet + dashboard + deck). **Priority: HIGH** (thoughts.md treats this as a core differentiator). Dependency: existing docgen/OCR/excel-export tooling + Planning Engine (#1 above).
2. **Senti UI Runtime** — in-chat interactive charts/tables/forms/spreadsheets/dashboards/canvas. **Priority: MEDIUM.** Dependency: Response Composer.
3. **Build Senti Sentinel as a real multi-engine platform** (Graph Engine, Behavioral Engine, Risk Engine, Typology Engine, Rule Engine, plus the ML models thoughts.md specifies) rather than an LLM wrapper. **Priority: HIGH** — currently the single widest vision-to-code gap. Dependency: ClickHouse/Kafka data platform (built) + World Model.
4. **Scope and (re)build Senti RIST from zero**, or formally fold its intended scope (Risk/Intelligence/Security/Trust) into Sentinel + Governance to avoid building two overlapping platforms. **Priority: MEDIUM**, but the *scoping decision* itself is a **HIGH-priority, low-effort task** that should happen before any RIST code is written.
5. **Verify functional depth of the existing Control Center handlers** (`command_palette.rs`, `decision_log.rs`, `knowledge_hub.rs`, `my_day.rs`, `work_inbox.rs`, `activity_timeline.rs`) — write acceptance tests, and complete whichever are partial. **Priority: MEDIUM-HIGH** (likely a cheap win relative to building from scratch). Dependency: none.

### [Data/Analytics]
1. **Knowledge Graph / Ontology / Taxonomy layer (KAG/CAG)** — currently scaffolding only; foundational for World Model and Company Memory. **Priority: HIGH.** Dependency: none technically, but sequence after World Model design (Phase 2 AI #2) to avoid rework.
2. **Company Memory** — organizational knowledge graph linking decisions, incidents, policy changes to people/systems/outcomes. **Priority: MEDIUM.** Dependency: Knowledge Graph (#1).
3. **Finance Data Lakehouse** as a distinct analytical product surface (event → normalized → historical → ML-ready → BI-ready → simulation-ready), extending the existing ClickHouse warehouse rather than rebuilding it. **Priority: MEDIUM.** Dependency: existing Data Platform.

### [Backend] — Control Center / Workspace layer
1. **Feature Flags system** — foundational for Workspace Composer and Sandbox; currently absent entirely. **Priority: MEDIUM.** Dependency: none.
2. **Workspace Composer** (declarative role+department+project+permission → assembled UI). **Priority: MEDIUM.** Dependency: existing RBAC (built) + Feature Flags (#1).
3. **Notification Center with AI-based alert grouping.** **Priority: LOW-MEDIUM.** Dependency: existing notification dispatcher.

### [Compliance]
1. **Governance Center** (policy/compliance/approvals/retention/legal holds/AI policies/access reviews) as its own module rather than scattered logic. **Priority: MEDIUM.** Dependency: existing `swarms/governance/` crate.

### [DevOps/Security]
1. **Full observability / request-replay tracing** (Planner→Agents→Response with cost/latency/failure visibility) via OpenTelemetry, currently entirely absent. **Priority: HIGH** — this becomes progressively more necessary as Planning/Automation engines above introduce longer-running, harder-to-debug executions. Dependency: existing Kafka event bus.

---

## Phase 3: Multi-Region Scalability & Localization

**Goal:** everything built for Kenya becomes a pattern, not a one-off, so expanding to Nigeria/Rwanda/Tanzania/Uganda/South Africa (and eventually further) is configuration, not new architecture.

### [Backend]
1. **Generalize `jurisdictions/`** (currently empty per-country folders for Ethiopia, Kenya, Nigeria, Rwanda, South Africa, Tanzania, Uganda) into real rule packs (tax tables, KYC document requirements, statutory deductions), using the already-built Chronos holiday/fiscal engine as the pattern to replicate. **Priority: HIGH.** Dependency: Chronos (built).
2. **Multi-currency ledger support** — FX conversion exists, but pricing and settlement engines do not. **Priority: HIGH.** Dependency: none additional beyond existing Finance Core.
3. **"Truth Platform" siblings to Chronos**: Identity Truth, Policy Truth, Geography Truth engines (countries/regions/ISO codes/phone codes/tax jurisdictions/locale data) as clean, reusable foundational services. **Priority: MEDIUM** — architecturally elegant and directly requested in thoughts.md; becomes the dependency for clean multi-region rollout. Dependency: none, but should be designed before jurisdiction-pack work (#1) scales past 2-3 more countries.

### [Data/Analytics]
1. **Multi-region data residency** (Africa/Europe/North America/Asia) with local storage + global control-plane coordination. **Priority: LOW** until a first non-Kenya/African customer is signed — but the storage-tiering and partitioning design should be decided now to avoid a costly migration later. Dependency: Data Platform formalization (Phase 2).

### [Compliance]
1. **Per-jurisdiction compliance packs** (versioned laws, e.g., future GDPR readiness for EU expansion). **Priority: MEDIUM.** Dependency: `jurisdictions/` buildout (#1 above).
2. **Additional African market connectors**: MTN MoMo, Airtel Money, and banking rails for Nigeria/Rwanda/Tanzania/Uganda/South Africa. **Priority: HIGH** for the stated pan-African goal. Dependency: Open Banking abstraction (Phase 1 Backend #4).

### [DevOps/Security]
1. **GKE autoscaling, Cloud Armor, CDN/DNS, and distributed tracing** for multi-region traffic (currently 0% per prior audit's Phase 11). **Priority: HIGH** once a second region is committed to. Dependency: **must follow, never precede,** Phase 1's PKI/secrets rotation — do not scale a compromised secrets posture across more regions.
2. **Multi-region PKI rollout** using the rotated CA hierarchy from Phase 1. **Priority: MEDIUM.** Dependency: Phase 1 DevOps #1.

### [AI/LLM Infrastructure]
1. **Localization of Shujaa/Sentinel outputs** — Swahili, French, Arabic, Portuguese language understanding for pan-African reach (currently ❌ not started entirely). **Priority: MEDIUM.** Dependency: none technically, but most valuable once Planning/Trust layers (Phase 2) are stable enough to localize against.

---

## 5. Track-by-Track Engineering Blueprint

*(This section indexes the same tasks from §4 by track for teams that plan sprint-by-sprint per discipline rather than per phase. Priorities and dependencies are unchanged from above; consult §4 for full context on each item.)*

### [Backend]
- P1: Kenya-critical tool/worker bindings (HIGH, needs security hardening first) → system prompts for that subset (HIGH, parallel) → M-Pesa hardening (HIGH, needs bindings) → second bank connector (MEDIUM) → SuperAdmin clone reconciliation (MEDIUM, needs DevOps pruning)
- P2: Response Composer/Artifact Engine (HIGH) → Senti UI Runtime (MEDIUM, needs Composer) → Sentinel platform build (HIGH) → RIST scoping decision (HIGH, cheap) then RIST build (MEDIUM) → verify existing Control Center handlers (MEDIUM-HIGH) → remaining agent tool bindings (MEDIUM) → Feature Flags (MEDIUM) → Workspace Composer (MEDIUM, needs Feature Flags) → Notification grouping (LOW-MEDIUM)
- P3: Jurisdiction rule packs (HIGH, needs Chronos) → multi-currency pricing/settlement (HIGH) → Truth Platform siblings (MEDIUM)

### [AI/LLM Infrastructure]
- P1: Minimal Shujaa Planner/Router (HIGH, needs tool bindings) → Ollama fallback handling (HIGH)
- P2: Planning & Execution Engine (HIGH, needs P1 Planner) → World Model (HIGH, needs Knowledge Graph) → Trust & Explainability Layer (HIGH, needs Citation/Hallucination engines) → Simulation Engine/Digital Twin (MEDIUM, needs World Model) → Automation/Workflow Engine (HIGH, needs tool-calling) → distributed swarm consensus (MEDIUM)
- P3: Multilingual Shujaa/Sentinel output (MEDIUM)

### [Data/Analytics]
- P1: RLS coverage audit across all 20 migrations (HIGH) → automated retention deletion jobs (MEDIUM)
- P2: Knowledge Graph/Ontology (HIGH) → Company Memory (MEDIUM, needs Knowledge Graph) → Finance Data Lakehouse (MEDIUM)
- P3: Multi-region data residency/partitioning design (LOW now, decide early)

### [DevOps/Security]
- P1: PKI rotation & git-history purge (HIGH, first) → secret rotation + fail-fast config (HIGH) → `.gitignore` fix (HIGH) → CI secret-scanning gate (HIGH) → docker-compose `validation_svc` fix (MEDIUM) → remove hardcoded compose passwords (HIGH) → delete duplicate SuperAdmin apps only, do not touch scaffold dirs (MEDIUM) → `unwrap`/`panic` lint pass (MEDIUM)
- P2: Full observability/request-replay tracing (HIGH)
- P3: GKE autoscaling/Cloud Armor/CDN/tracing for multi-region (HIGH, must follow P1 security work) → multi-region PKI rollout (MEDIUM)

### [Compliance]
- P1: CDD/EDD onboarding workflow (HIGH) → minimal case management (MEDIUM, needs CDD/EDD)
- P2: Governance Center module (MEDIUM)
- P3: Per-jurisdiction compliance packs (MEDIUM, needs jurisdiction rule packs) → additional African payment-rail connectors (HIGH)

---

## Appendix: Top-Line Risk Summary

The single biggest structural risk is that **Senti's breadth is real but its depth is not yet**: 404 agents, 15 packs, a full swarm/governance/memory control plane, and 659 financial formulas all exist as genuine engineering — but the layer that would let any of it *reason, plan, or call a tool* (Shujaa's cognitive core) is 100% empty scaffolding, and the layer that protects the money-moving parts of the system (secrets/PKI hygiene) has critical, immediately actionable failures. Phase 1 exists specifically to close both gaps before Phase 2's ambitious capability build (World Model, Planning Engine, Sentinel, Response Composer) is layered on top of it.
