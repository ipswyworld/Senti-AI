# New Additions — Templates, Widgets, Data/AI Division & Enterprise Command Center

Build order for the Business/Institutional template+widget system and the
Control Centre's expansion into a full operational cockpit. Sequenced so
each phase either rides on schema/pages that already exist or unlocks the
next phase — cheapest and most-connected first, biggest and most
speculative last.

Source: brainstorm session 2026-08-03, distilled and re-sequenced against
the real current schema (`tenant_workspace_config`, `installed_widgets`,
`business_entities`, `business_template_catalog` from migrations 67/68;
existing Control Centre pages in `senti_control_centre/src/App.tsx`).

---

## Phase 1 — Extend what's already built (hours each, no new subsystems)

1. **Industry vocabulary column** — add `terminology JSONB` to
   `business_template_catalog` (e.g. `{"customer":"Member"}` for
   chama_sacco) and a parallel table for institutional templates. Shujaa's
   prompt-assembly reads it when a tenant's template is known.
2. **AI context profile per template** — add `ai_domain_hints TEXT[]` to
   the same catalog row (e.g. bank → "treasury, Basel, liquidity"). Feeds
   into the existing prompt registry (41 Kenya-critical prompts) as a
   per-template prefix.
3. **Institutional template catalog** — `business_template_catalog` only
   covers Business. Institutional has none yet. Same table shape, seeded
   with Bank/SACCO/Insurance/Microfinance/etc. and their module lists
   (Treasury/Risk/Compliance/AML for a bank, Claims/Underwriting/Actuarial
   for insurance).
4. **Widget catalog table** — `installed_widgets.widget_key` is currently
   free-text with no central registry of what widgets exist, their
   min/max size, or permission requirements. Add
   `widget_catalog(widget_key PK, category, min_size, max_size,
   resizable, required_permission, required_module)`. Everything after
   Phase 2 depends on this.
5. **Richer `purpose`/`responsibilities`/`skills` text on agent TOMLs** —
   confirmed these three fields are genuinely load-bearing: they're
   injected verbatim into the agent's own system prompt at hydration time
   (`agents/registry/src/prompt_resolver.rs`: "Your purpose: X", "Your
   responsibilities:\n...", "Your skills: X, Y"). Writing richer text
   here is a real, immediate quality improvement, not decoration —
   unlike `collaborators` (parses fine, zero real consumers anywhere in
   the codebase today) or speculative new fields like `priority`/
   `max_concurrent_tasks`/`supported_outputs` (don't exist on
   `AgentDefinition` at all — would be silently dropped by serde until
   the struct is extended and something real consumes them). Scope this
   to the agents that actually get a live LLM call today (the
   customer-facing ones reachable via `POST /api/v2/agents/:key/invoke`)
   — the 187 Team/Platform swarm agents are hydrated with `NoopLlm` and
   never see their own prompt, so enriching their text would currently
   be inert too.

## Phase 2 — Template mechanics (needs Phase 1's catalog tables)

5. **Template inheritance** — add `parent_template_key` to
   `business_template_catalog`/institutional catalog. `mini_market` and
   `supermarket` both extend a `retail` base; resolve widget/COA sets by
   walking up, reusing the same depth-6 inheritance code
   `compose_workspace` already uses for `workspace_templates` — don't
   write new traversal logic.
6. **Template states** (draft/published/deprecated) — one `status` column
   on the catalog tables + a filter in the "browse templates" query.
7. **Layout presets** — a small `layout_presets` table (executive/analyst/
   minimal/three-column) that's a named default `layout_config` blob a
   tenant can apply to `installed_widgets` in bulk. Not a new engine, just
   a preset-picker over the config shape that already exists.

## Phase 3 — Live operational widgets (infra already exists, just needs a UI face)

8. **Concurrency/live-ops widget** — active sessions, WS connections,
   active AI conversations. The WS hub and observability middleware
   already emit this; wire one new widget + one read endpoint.
9. **Incident timeline widget** — `Incidents` page already exists in
   Control Centre; surface it as an installable widget on the
   role-adaptive dashboard rather than only its own page.
10. **Capacity/on-call widget** — existing `observability/capacity.rs`
    snapshot endpoint, new widget wrapper.

## Phase 4 — Template growth (moderate effort, real new data)

11. **Expand business template count past 12** — repeat the exact pattern
    of migration 68 (COA extension rows + catalog row + default widgets)
    for the next tier: electronics shop, pharmacy, wholesale, fuel
    station, gym, etc. Mechanical, one migration per batch of ~10.
12. **Institutional module scaffolds** — Bank/SACCO/Insurance each need
    their real modules (Treasury, Claims, Underwriting) — genuine new
    backend work, not config; budget real time per module.
13. **Template marketplace read surface** — "browse templates" UI +
    clone-a-template action, built once catalog/versioning/inheritance
    from Phase 2 exists to clone from.

## Phase 5 — Financial Intelligence division (the actual differentiator)

14. Markets/economic-indicators/AML/KYC/fraud dashboards as a dedicated
    Control Centre division, consuming engines already built (Sentinel,
    Markets, compliance case management) rather than building new ones —
    mostly UI assembly over real existing backends, faster than it looks.
    Subsections: Markets, Economic Indicators, Central Banks, Exchange
    Rates, Inflation, Tax Engines, Regulatory Packs, FEE Engine, AML, KYC,
    Fraud Detection, Credit Risk, Financial Forecasting, Portfolio
    Intelligence, Business Health, Cash Flow Analytics, Country Packs.

## Phase 6 — Integration Connector Framework (new, foundational)

Build once, reuse everywhere — this is what makes both Phase 7 and
Phase 9 cheap instead of N separate builds. Generic schema:
`connectors(connector_key, category, auth_status, last_sync_at,
health_status)` + `connector_metrics` + a standard pattern: native widget
wraps an external metric/API, with an "Open in Tool" link out for deep
investigation. Build this before touching any individual tool — every one
of them becomes "add one row + one widget" afterward instead of a bespoke
integration.

## Phase 7 — Data & AI Division

Already real, just needs surfacing as native Connector-Framework widgets
instead of new pages: **Data Engineering** (Kafka console + workflow
engine already exist), **MLOps** (ModelRegistry/TrainingJobs/Evaluation/
ABTesting pages already exist, drift detection already built), **AI
Cost/Observability** (AI Cost Tracker and AI audit trail already exist —
this phase is mostly turning those into dashboard widgets, not building
tracking from scratch).

Genuine new work, ordered by cost:
- (a) **Data Quality dashboard** (failed validations, schema drift) —
  cheapest, one table + one widget over existing ingestion pipelines.
- (b) **Data Catalog/Lineage** — real new subsystem, moderate effort.
- (c) **True LLM observability** (Langfuse-style prompt/retrieval/
  hallucination tracking) — worth doing, Shujaa-specific, defensible.
- (d) **Third-party tool embeds** (Airflow/Superset/Grafana/dbt UIs) —
  lowest priority, build only when a specific internal need justifies the
  specific tool, using the Phase 6 framework so it's cheap when you do.

Full original tool inventory for reference (each becomes a Phase 6
connector when actually needed, not built upfront):

- **Data Engineering**: Airflow, Prefect OSS, Dagster, Kafka UI, Soda
  Core, Great Expectations, OpenMetadata, DataHub, OpenLineage.
- **Data Science**: MLflow, Weights & Biases, DVC, JupyterHub, Neptune
  AI, Comet ML.
- **MLOps**: MLflow Model Registry, Evidently AI, Arize Phoenix,
  BentoML, KServe, Seldon Core.
- **AI/LLM Observability**: Langfuse, Helicone, OpenLIT, Arize Phoenix.
- **BI**: Apache Superset, Metabase, Grafana, Redash.
- **Data Warehouses**: ClickHouse, PostgreSQL, DuckDB, Apache Doris,
  Trino.
- **Data Lake**: Apache Iceberg, Delta Lake, Apache Hudi, MinIO.
- **Data Catalog**: OpenMetadata, DataHub, Apache Atlas.
- **Data Quality**: Great Expectations, Soda Core, Deequ.
- **Analytics Engineering**: dbt Core, SQLMesh.
- **Data Governance**: OpenMetadata, Apache Atlas.
- **Vector Database**: Qdrant, Weaviate, Milvus.
- **Spark/Big Data**: Apache Spark UI, Spark History Server.
- **Notebook Management**: JupyterHub, VS Code Server.

## Phase 8 — Remaining team/discipline dashboards (audit-then-build)

Already covered by existing pages, no new work needed: DevOps/SRE,
Security, Compliance, Data Engineering, MLOps, BI, Audit, Feature Flags
(`platform/flags` already exists).

Genuinely missing, in build order:
1. **Release Management** — canary deploy infra already exists, just
   needs a UI timeline. Cheap.
2. **QA/Testing dashboard** — coverage/failed-tests. Cheap if a test
   suite is already running in CI, just surface the results.
3. **Product Management** — roadmap/feedback/adoption. Small new schema,
   high value.
4. **Documentation freshness** — missing-docs/broken-links/staleness.
   Moderate, needs a docs-scanning job.
5. **Customer Success/Support** — real new subsystem, higher effort.

Full discipline reference list (✅ = relevant now, "Later" = not yet):

| Team / Discipline | Status |
|---|---|
| Executive Management | ✅ |
| Operations (Platform Ops) | ✅ |
| DevOps / SRE | ✅ (exists) |
| Software Engineering | ✅ |
| QA / Testing | ✅ (Phase 8) |
| Security (SOC) | ✅ (exists) |
| Compliance | ✅ (exists) |
| Risk Management | ✅ (exists) |
| Data Engineering | ✅ (exists) |
| Data Science | ✅ (exists) |
| Data Analytics | ✅ |
| Analytics Engineering | ✅ (Phase 7) |
| Business Intelligence | ✅ (exists) |
| AI / ML Engineering | ✅ (exists) |
| MLOps | ✅ (exists) |
| Database Administration | ✅ |
| Networking | ✅ |
| Cloud Operations | ✅ |
| Kubernetes Administration | ✅ |
| API Management | ✅ |
| Customer Success | ✅ (Phase 8) |
| Customer Support | ✅ (Phase 8) |
| Sales | Later |
| Marketing | Later |
| Public Relations | Later |
| Product Management | ✅ (Phase 8) |
| UX/UI | Optional |
| Documentation | ✅ (Phase 8) |
| Legal | Later |
| HR | Later |
| Finance | Later |
| Procurement | Later |
| Asset Management | Later |
| Training / Learning | Later |
| Research & Development | ✅ |
| Partnerships | Later |
| Audit | ✅ (exists) |

## Phase 9 — Enterprise Command Center (biggest, most speculative — last)

- **Integration Hub SaaS connectors** (GitHub, Slack, WhatsApp, Notion,
  etc.) ride on the Phase 6 framework — each one is "add a connector,"
  not "build integration infra." Cheap per-connector once Phase 6 exists,
  but there are dozens; add on demand, not all upfront.
- **Concurrency/live-ops** — already Phase 3, done earlier.
- **Communication Centre** (org-wide announcements/incident broadcasts) —
  small, reuses the existing notification system.
- **Workforce/WFH/leave/on-call rotations** — genuinely new HR-shaped
  domain, weakest connection to anything that exists. Build last, and
  only if the team is large enough that ad-hoc tracking actually breaks
  down.

Full integration inventory for reference (Phase 6 connectors, added on
demand):

- **Development**: GitHub, GitLab, Bitbucket, Jira, Linear, Trello,
  Asana, Confluence, GitHub Actions, Jenkins, ArgoCD, Kubernetes.
- **Communication**: Slack, Microsoft Teams, Discord, WhatsApp Business,
  Telegram, Zoom, Google Meet.
- **Productivity**: Notion, Google Workspace, Microsoft 365, Dropbox,
  Google Drive, OneDrive, Box.
- **Cloud**: AWS, Azure, Google Cloud, Cloudflare.
- **Finance/CRM**: Stripe, PayPal, SAP, Oracle, Salesforce, HubSpot.
- **Comms infra**: Twilio, SendGrid.

## Phase 10 — Architecture & Platform topology view

Service dependency graph, Kafka event flows, DB relationships, deployment
map, overall platform health. Genuinely useful at scale, but it's a
visualization layer over infra that already exists everywhere else — do
it once the platform is big enough that "what talks to what" stops being
obvious from memory.

## Phase 11 — Countercheck Engine ("Senti Guardian")

Source: brainstorm session 2026-08-03. Not new user-facing agents — a
shared validation layer every existing agent calls before returning a
result, sitting alongside the FEE (FEE says what's mathematically/
financially correct; the Countercheck Engine asks whether it makes sense
in *this organization's* context).

Grounded against what's real today: the FEE, digital_workers persona
layer, Sentinel (real anomaly/fraud/risk correlation from #167),
compliance case management (#345), and the policy engine all already
exist and already do pieces of this. The gap is an orchestration layer
that calls into them consistently and surfaces results as a queue, not
building detection from zero.

1. **Countercheck orchestration layer** — a `checkers` module every
   agent invokes before finalizing a response. Wraps existing engines
   rather than duplicating them:
   - Financial/Consistency checks → new, thin (ledger balance, debit/
     credit, duplicate expense detection).
   - Fraud/Anomaly checks → already real via Sentinel; wire as a caller,
     don't rebuild.
   - Compliance checks → already real via compliance/case_management.rs
     and jurisdiction rule packs; wire as a caller.
   - Policy checks → already real via the Policy Engine; wire as a
     caller.
   - Historical Pattern, Document, Data Quality checkers → genuinely new,
     each a small module.
2. **Issues Found queue** — `countercheck_findings(tenant_id, severity,
   confidence, reason, recommended_fix, one_click_fix_available,
   escalation_path, status)` + a Control Centre widget (reuses the
   Phase 6 widget pattern). Avoids interrupting users on every flag while
   keeping problems visible and auditable.
3. **Conversational counterchecking** — before an agent executes a
   high-impact instruction ("increase John's salary to 500,000"), compare
   against recent related actions/values and ask for confirmation on a
   mismatch. Small, sits on top of #1.
4. **Dedicated background agents** (the only new *agents* in this phase,
   because they have independent continuous responsibilities rather than
   just responding to requests):
   - **Audit Agent** — scheduled/on-demand cross-org audits.
   - **Compliance Agent** — continuous regulatory-change + org-compliance
     monitoring. Overlaps with existing Governance Center; extend rather
     than duplicate.
   - **Risk Agent** — overlaps heavily with Sentinel's existing risk
     scoring (#167); confirm scope before building anything new here.
   - **Monitoring Agent** — 24/7 anomaly/failed-job/usage/security
     watcher. Overlaps with existing observability middleware and
     Sentinel; likely an orchestration wrapper, not new detection logic.

## Phase 12 — Document & Records Management System (DRMS) + Financial Knowledge Vault

Source: brainstorm session 2026-08-03. Grounded against what's real
today: a basic `documents` table (chat attachments, migration
20250100000003) and `ocr_documents` (migration 20250100000020) already
exist, plus real malware scanning on uploads (#317) and real semantic
search via Qdrant (#302). What's missing is everything that turns "file
storage" into a real enterprise DRMS: hierarchy, lifecycle, retention,
legal hold, versioning.

1. **Folder hierarchy + metadata** — extend the existing `documents`
   table with `folder_path`, `document_type` (enum: Invoice, Receipt,
   Purchase Order, Bank Statement, Payroll, Tax Return, Contract, etc.),
   owner/department/financial-year metadata. Cheapest item in this phase
   — it's columns on a table that already exists.
2. **Lifecycle + retention** — `status` (Draft/Review/Approved/Archived),
   `retention_policy`, `legal_hold BOOLEAN`. The retention/deletion job
   pattern already exists for consent/PII data (#46); reuse the same
   scheduled-job mechanism for document retention.
3. **Version history + check-in/check-out** — new, moderate effort:
   `document_versions` table, lock state on the parent row.
4. **AI Filing Engine** — auto-classify + extract entities (supplier, tax
   PIN, invoice number, amounts) + auto-place in the right folder + link
   related documents (invoice ↔ receipt ↔ PO ↔ bank statement). This
   rides directly on OCR (already real) + entity extraction (world model/
   knowledge graph already real) + the Countercheck Engine's Document
   Checker from Phase 11 — mostly composition of existing pieces, not a
   new subsystem.
5. **Financial Knowledge Vault** — separate from operational documents:
   policies, SOPs, tax guidance, board resolutions, institutional
   knowledge, retrievable via RAG. `knowledge_hub_articles` (#332) and
   the existing Qdrant vector store (#302) already cover the retrieval
   half; this phase is mostly about seeding the content model and
   distinguishing it from the operational-document store in Phase 12.1-4.
6. **Approval workflows, digital signatures, watermarking, ABAC** — real
   new work, lowest priority in this phase; build only once the base
   filing system (1-4) is in use and a real approval-workflow need shows
   up.

## Phase 13 — Trust Score & Abuse Prevention

Source: brainstorm session 2026-08-03, reacting to
[clearout.io's SaaS free-trial abuse piece](https://clearout.io/blog/saas-free-trial-abuse-prevention/).
Grounded against what's real today: login/register velocity limiting by
identifier+IP is already real (#359, `auth/velocity.rs`), IP blocking
exists (`ip_block.rs` + `blocked_ips` migration), malware scanning on
uploads is real (#317), and device fingerprinting exists — but **only
for staff auth** (`auth/staff.rs`), not customer signup. The real gap is
customer-facing trust scoring, not abuse-prevention infrastructure from
zero.

1. **Extend device fingerprinting to customer signup** — the staff-auth
   pattern already exists; apply the same mechanism to personal/business/
   institutional registration. Cheapest item here since it's replicating
   an existing pattern to a new call site.
2. **Disposable-email detection + role-based-email scoring** — new, small:
   a lookup against a disposable-domain list at registration.
3. **Trust score table + decision engine** — `account_trust_score(tenant_id
   /user_id, score, last_updated)` + an event-driven scoring function
   (valid business email +10, disposable email -50, new VPN IP -20, same
   device × 5 accounts -60, KYC completed +40, months of good behavior
   gradual increase). Actions gate on score ranges (allow / CAPTCHA / MFA
   / reduced quotas / manual review / suspend) rather than hardcoded
   rules — replaces what would otherwise become an unmaintainable rule
   pile as the user base grows.
4. **AI compute abuse controls** — token/GPU/prompt/conversation quotas
   at API-key, workspace, and org level. Per-API-key rate limiting
   already exists (#324); this extends the same quota mechanism to
   AI-specific resources (tokens/GPU-time) rather than just request
   count.
5. **Bot detection (CAPTCHA/Turnstile) + honeypot fields** — new, small,
   standard signup-form hardening, gated by trust score so it only shows
   for low-trust signups rather than everyone.
6. **Impossible-travel / geographic anomaly detection** — new, moderate:
   compare session IP geolocation against the account's recent session
   history; feeds into the trust score from #3 rather than being a
   separate gate.
7. **Shadow banning** — for confirmed abusers, degrade silently instead
   of hard-erroring. Lowest priority, build once the trust score in #3
   is live and reliable enough to trust its "confirmed abuser" signal.

## Phase 14 — Real multi-agent orchestrator (currently half-built, not fully scaffolded)

Source: 2026-08-04 investigation, triggered by "why don't we have a real
orchestrator, or is it scaffolded?" The honest answer: neither extreme.
There's real, compiling, non-trivial multi-agent spawning code — it's
just disconnected from the live app in two concrete ways, both traced to
exact files.

**What's real:** `CustomerSwarmBuilder::spawn_for_mission`
(`swarms/customer_swarm/src/builder.rs`) takes a list of agent keys, tier
-gates each one against the caller's tenant tier, hydrates every eligible
agent, and holds them as a mission-scoped resident group
(`CustomerSwarmInstance`) until `teardown()`. This is real orchestration
plumbing, not a stub — it compiles, tier-gates correctly, and manages a
real `DashMap` of live agent instances per mission.

**Gap 1 — the route is dead.** `swarms/control_plane/src/api/
agents_api.rs::dispatch_mission` (`POST /api/v2/missions/dispatch`) is
the only caller of `spawn_customer_mission`, and it is **never mounted**
in `core/api/src/api/routes.rs` — confirmed by grep, zero matches. No
HTTP client anywhere in this codebase can currently reach it.

**Gap 2 — no decision-making brain.** `dispatch_mission` requires the
caller to already supply `required_keys: Vec<String>` (e.g.
`["tax.vat", "accounting.bookkeeping"]`). Grepped the entire codebase for
what actually *produces* that list from a user's natural-language
request — nothing does. There is no planner/decomposition step anywhere
that looks at "help me file my VAT and reconcile last month's books" and
decides which agent keys a mission needs. A caller has to already know.

**Gap 3 — even a dispatched mission can't answer for real.** Mission-
spawned agents are hydrated with `NoopLlm`/`NoopTools`
(`builder.rs:64-65`), the same pattern as the Team/Platform swarm — so
even if Gap 1 and 2 were fixed, a mission's agents still couldn't
produce real completions or run real tools. Only the single-agent
`POST /api/v2/agents/:key/invoke` path (`agent_invocation.rs`) wires the
real `InferenceLlmPort`/`ExecutorToolPort` pair.

Real build order to close this, cheapest first:
1. **Mount `/api/v2/missions/dispatch`** in `routes.rs`. Trivial — the
   handler already exists and compiles.
2. **Wire real ports into `CustomerSwarmBuilder`** — same
   `InferenceLlmPort`/`ExecutorToolPort` construction `agent_invocation.rs`
   already does per-request; pass them into `spawn_for_mission` instead
   of `NoopLlm`/`NoopTools`. Mechanical, reuses existing code.
3. **Build the real decomposition step** — the actual missing brain. A
   single LLM call (or the already-defined `Coordinator`/`Planner` agent
   templates in `agents/base/src/templates/`) that takes a free-text
   request and returns a `required_keys` list, replacing the manual
   list the route currently demands. This is the one genuinely new piece
   of logic in this phase — everything else is wiring already-real code
   together.
4. **Result-aggregation step** — once multiple agents in a mission
   produce results, something needs to compose them into one coherent
   answer back to the user (the `Coordinator` template's evident intent).
   Currently no code does this either; scope alongside #3.

---

## Sequencing summary

**Phase 1 → 2 → 3 → 4 → 5 (Financial Intelligence) → 6 (Connector
Framework) → 7 (Data/AI Division) → 8 (remaining team dashboards) →
9 (Command Center/integrations/workforce) → 10 (Architecture topology) →
11 (Countercheck Engine) → 12 (DRMS/Knowledge Vault) → 13 (Trust Score/
Abuse Prevention) → 14 (Real multi-agent orchestrator)**

Note on placement: Phases 11, 13, and 14 are more connected to existing
infrastructure than their position at the end suggests (Countercheck
wraps engines that already exist; Trust Score extends abuse-prevention
infra that already exists; the orchestrator's spawning plumbing already
exists and Phase 14 items 1-2 are mechanical wiring, not new
subsystems) — they could reasonably move earlier, interleaved around
Phase 5-6, if agent reliability, signup abuse, or genuine multi-agent
task handling becomes an active need before Phases 6-10 are done. Phase 12 (DRMS)
is more self-contained and fine to leave in sequence.
