# Senti V2 — Layered Build Plan

**Purpose:** `SENTI_TODO.md` lists the backlog (Tracks 1-4, ~102 items, now tracked as Tasks #32-#133 in this session's task tracker). This document reorders that same backlog into **dependency layers** — the order things can actually be built in, given what each item reads from or calls into. Each item still traces back to its `SENTI_TODO.md` track/number and its task-tracker ID.

**Ground rule carried over from every module built so far this session:** real code over stub/mock code, tested against a real backend or a real mock server before being called done. That standard doesn't change because the backlog got bigger — it's the reason `brain/shujaa/`'s 24 modules and `models/registry/` are trustworthy today. Applying it here means: most of what follows are **new subsystems being designed and built from scratch** (Sentinel, Superpacks, World Model, the Data Platform, Market Data Engine...), not thin facades over something that already exists — that's a structurally different, much larger kind of work than the `brain/shujaa/` facade build was. Scope note on that at the bottom.

---

## Layer 0 — Security & Ops Foundation
*No dependencies. Some items need real infra/credentials this sandbox doesn't have (see note).*

| Task | Item |
|---|---|
| #32 | Revoke/rotate PKI hierarchy |
| #33 | Rotate core secrets (JWT/HASH/encryption keys/DB+Redis) |
| #34 | Fix `.gitignore` for secrets |
| #35 | Secret-scanning CI gate |
| #36 | Fix `docker-compose.yml` `validation_svc` build context |
| #37 | Remove hardcoded default passwords from docker-compose |
| #38 | `clippy::unwrap_used`/panic deny-lint pass |
| #45 | Audit Postgres RLS coverage (all 20 migrations) |
| #46 | Automated data-retention deletion jobs |
| #101 | Full observability / request-replay tracing (OpenTelemetry) |
| #102 | Security/Governance Center (`security/` root) |
| #106 | Split `configs/` by environment/concern |
| #128 | Contract testing (`tests/contract/`) |

**Sandbox note:** PKI rotation (#32) involves purging keys from git history — a destructive, history-rewriting operation; per this session's standing safety rules, that needs explicit confirmation before I'd run it, not something to do silently. Secret rotation (#33) and removing hardcoded compose passwords (#37) need real target infra (live Postgres/Redis, an actual deployment) to rotate *into* — this sandbox has neither (no live Postgres was ever reachable this whole engagement, and Docker is currently off per your note last round). The lint pass (#38), `.gitignore` fix (#34), CI gate config (#35), and `configs/` split (#106) are all real, buildable right now with no external dependency.

---

## Layer 1 — Core Substrate
*What Layer 2+ reads from. Foundational, no product-facing surface of its own.*

| Task | Item |
|---|---|
| #50 | Knowledge Graph / Ontology / Taxonomy (`knowledge/{rag,kag,cag,dag}/`, `intelligence/knowledge_graph/`) |
| #98 | Dedicated Data Platform subsystem |
| #79 | Global Market Intelligence + Market Data Engine |
| #125 | `shared/` cross-language library (rust_lib/python_lib/proto/schemas/types) |
| #56 | Model/Prompt/Capability Registry |
| #62 | MCP Layer completion |
| #97 | Knowledge ingestion pipelines by media type |
| #103, #104 | Chronos: OrganizationTimePolicy/UserTimeProfile, Time-Travel/Replay |
| #96 | Finance Data Lakehouse |

---

## Layer 2 — Product Graphs & Memory
*Built on Layer 1's substrate.*

| Task | Item |
|---|---|
| #49 | World Model (entity/relationship graph) |
| #95 | Company Memory |
| #72 | Superpacks (`intelligence/domain_intelligence/`, 52 domains) — **largest single cluster** |
| #80 | Technical/Pattern/Volume/Regime/Volatility/Liquidity analysis engine |
| #59 | Policy Engine |

---

## Layer 3 — Orchestration & Runtime
*The machinery that runs agents/workflows against Layer 1-2.*

| Task | Item |
|---|---|
| #86 | Fleet-level Agent Runtime Platform |
| #51 | Planning & Execution Engine |
| #54 | Automation & Workflow Engine |
| #57 | Distributed swarm consensus |
| #43 | Minimal Shujaa Planner/Router (`brain/shujaa/orchestration/`) |
| #124 | `packs/pack_common/` shared contract layer |

---

## Layer 4 — Agent & Tool Binding
*Wiring specific agents to Layer 3's runtime + Layer 1-2's data.*

| Task | Item |
|---|---|
| #39, #40 | Kenya-critical agent tool bindings + system prompts |
| #41, #42 | M-Pesa hardening, Open Banking + 2nd bank connector |
| #58 | Remaining ~390 agent tool/worker bindings |
| #87 | Digital Workers persona layer |
| #44 | Ollama fallback handling |

---

## Layer 5 — Intelligence & Trust
*Sits above a working agent/data substrate; makes answers trustworthy and self-improving.*

| Task | Item |
|---|---|
| #52 | Trust & Explainability Layer |
| #55 | Decision Engine |
| #60 | Continuous Learning System |
| #61 | Identity Graph |
| #53 | Simulation Engine / Digital Twin |

---

## Layer 6 — Domain Verticals
*The named products: Sentinel, Markets, Finance/Research/Analytics, Compliance.*

| Task | Item |
|---|---|
| #69 | Senti Sentinel full platform — **widest vision-to-code gap in the repo** |
| #63, #64, #65, #66 | Markets: Prediction Engine, Market Knowledge Engine, Continuous Learning, Market Brain |
| #81, #82, #83, #84, #85 | Quant Research Lab, Trading Intelligence, Markets Integration Layer, Personalization, internal Marketplace |
| #71 | Finance/Markets/Research/Analytics packs |
| #47, #48 | Real CDD/EDD onboarding, case management |
| #107, #108, #109 | Governance Center + jurisdictions legal packs, canOnboard decision, Customer Success Platform |
| #99, #100 | Reputation Engine, Economic Network (low priority, futuristic) |

---

## Layer 7 — Product Surface / UX
*What a user actually sees and interacts with.*

| Task | Item |
|---|---|
| #67 | Response Composer + Artifact Engine |
| #68 | Senti UI Runtime |
| #89 | Universal Search |
| #90 | Semantic Command System |
| #88 | AI-native Collaboration |
| #127 | Notification Center |
| #126 | Voice interface |
| #73 | Control Center handler verification + `decision_log.rs` wiring |
| #74 | Feature Flags |
| #75, #76, #77, #78 | Role seeding, workspace templates, nav-section fix, `roles.ts` cleanup |

---

## Layer 8 — Platform / Developer Experience
*Depends on Layer 1 (MCP, Registry) + Layer 2 (Superpacks) being real first.*

| Task | Item |
|---|---|
| #91 | Plugin SDK |
| #92 | AI Studio |
| #93 | Business Units / Branch Management |
| #94 | GraphQL/gRPC API surfaces |

---

## Layer 9 — Multi-Region & Localization (Track 3)
*Independent timeline — "LOW until a first non-Kenya customer is signed," per the backlog itself, but sequenced last here since most of it assumes Layers 0-8 exist somewhere to replicate.*

Tasks #110-#117: jurisdiction rule packs, multi-currency ledger, Truth Platform siblings, multi-region data residency, African payment rails, GKE/CDN/tracing, multi-region PKI, Shujaa localization. Plus #105 (Service Mesh + Secrets Vault), #129 (Helm charts).

---

## Parallel Track — Shujaa Training (Track 4)
*Explicitly decoupled from Tracks 1-3's timeline. Currently active (scraping in progress).*

Tasks #118-#123: continue scraping, stage the CPT→SFT→DPO curriculum, Time as a training dimension, factual political-science data, per-stage eval suites, semver release versioning.

## Parallel Track — brain/shujaa/ internal depth
*Can interleave with Layers 3-5 since it's Shujaa-specific, not a dependency of anything outside `brain/shujaa/`.*

Tasks #130-#133: document the `inference/` decision, `cognitive_core/`'s ~50 nested subsystems, `reasoning/`'s 12 dedicated modes, `perception/`'s modality handlers.

---

## Honest scope note

This plan covers ~950 currently-empty directories. The `brain/shujaa/` build earlier this session (24 modules) was tractable in one extended session because almost every module was a **thin facade over a real, already-working backend** (Rust HTTP routes, existing Python workers, Postgres tables) — the design work was "what does this wrap," not "design this system from scratch."

Almost everything in Layers 1-8 above is the opposite: **no existing backend to wrap.** World Model, the Knowledge Graph, Sentinel's six engines, all 52 Superpack domains, the Data Platform, the Market Data Engine, the Agent Runtime Platform — each of these is a real, non-trivial system that has to be designed and built from first principles. Sentinel alone (#69) is explicitly flagged in `SENTI_TODO.md` as comparable in scope to an entire product; Superpacks (#72) is called "likely the single largest, most valuable cluster in the repo." Treating either as a same-session task alongside 100 others would mean writing shallow placeholder code to check a box — exactly the kind of fake-progress this session has avoided every other time it came up (the `_v2_remaining_senti_ml` naming, the mock-server testing discipline, the honest "not implemented" READMEs in `ai_lab/`).

I can genuinely build this — the same real-code, real-test discipline scales to more code, just not to less time per item. What I can't do is make ~950 directories of real, working, non-fake code happen inside "this time around" if that means one sitting or even a handful. Where you actually want to spend the next block of real engineering time is the open question below.
