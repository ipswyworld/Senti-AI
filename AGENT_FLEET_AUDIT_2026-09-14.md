# Senti Agent Fleet — Audit & Recommendations

**Date:** 2026-09-14
**Branch:** `audit/service-remediation-2026-08-06`
**Question asked:** How many agents do we have? Are they well built? Can we add others? What should we do?
**Goal being audited against:** *a finance AI that **acts***

---

## 1. The count

| Layer | Count | What it is |
|---|---|---|
| **Agent definitions (TOML)** | **404** | The real fleet. 410 `.toml` files under `agents/`, of which 6 are crate config (`base`, `registry`, `runtime`, `security`, `monitoring`, `lifecycle`) |
| — Customer | 197 | End-user finance agents (tax, banking, markets, sacco, property…) |
| — Team | 122 | Internal org agents (engineering, finance, exec, legal, HR…) |
| — Platform | 85 | Infra agents (memory_fabric, mission, governance, cognitive…) |
| **Hand-authored system prompts** | **41** (10%) | `registry/prompts/*.md` — tax (10), banking (10), compliance (8), integrations (7), sacco (6) |
| **Synthesized prompts** | 363 (90%) | Deterministically generated from TOML fields at hydration |
| **Rust execution templates** | 8 | `agents/base/src/templates/*.rs` |
| **Tools in registry** | 140 | `core/src/tools/registry.rs` |
| — bound by ≥1 agent | 81 | |
| — **bound by zero agents** | **59 (42%)** | Dead capability |
| **Parallel agent system #2** | `studio_agents` | Tenant-authored, DB-backed, CRUD-only — never executed |
| **Parallel agent system #3** | `swarms/` + `agents/runtime` | Dormant. `core/api` has zero dependency on `agents/runtime` |

**Headline:** 404 agents on paper. **One** execution shape. **Zero** orchestration.

---

## 2. What is genuinely well built

Credit where it's due — the spine is sound, and unusually honest in its own comments.

- **The invocation path is real and reachable end-to-end.**
  `POST /api/v2/agents/:key/invoke` → `AGENT_REGISTRY.get` → `PromptResolver.resolve` → tenant template-context prefix → `AgentHydrator::hydrate` → `run_agent_turn` → `InferenceLlmPort` / `ExecutorToolPort` → response. This is not a stub. (`core/api/src/agent_invocation.rs`)

- **Ports-and-adapters is clean.** `agents/base` declares `LlmPort`/`ToolPort` and carries *zero* network or DB dependencies; the real implementations live in `core/api/src/agent_bridge.rs`. This is the right boundary and it was held.

- **Tool bindings are 100% valid.** Cross-checking all 404 TOMLs against the registry: **zero dangling `tool_key` references.** Every bound tool exists. That is rare and worth protecting with a CI check.

- **Fail-closed permissions.** `PermissionResolver::requires_approval` returns `true` for an unknown agent key (`agents/registry/src/permissions.rs:37`). Correct default.

- **Override layer with narrowing-only validation.** Tenants can restrict an agent but not widen it (`override_loader.rs`). Right shape for multi-tenant finance.

- **Honest tool-call degradation.** If the model requests a tool the agent isn't bound to, `run_agent_turn` returns `unresolved_tool_request` rather than silently invoking it. Security-correct.

- **Per-tenant terminology injection.** `template_context_prefix()` joins `tenant_workspace_config` → `business_template_catalog` to teach one generic `tax.vat` agent to say "members" to a SACCO and "tenants" to a landlord. Genuinely smart — avoids an agent-per-industry explosion.

- **The 41 hand-authored prompts are high quality.** Kenya-specific regulatory facts (CBK, SASRA, KRA), per-tool usage guidance, explicit scope boundaries with handoff instructions, and refusal guidance for KYC evasion. These are the model for the other 363.

---

## 3. Where they are NOT well built

### 3.1 All 404 agents are the same agent

```
template distribution across all 404:
  404  template = "Specialist"
```

**7 of the 8 Rust templates are instantiated by nothing.** There is not a single Supervisor, Coordinator, Planner, Reviewer, Customer, Platform, or Team agent in the fleet. And it wouldn't matter if there were:

```
wc -l agents/base/src/templates/*.rs
  39 coordinator_agent.rs   39 planner_agent.rs     39 reviewer_agent.rs
  39 supervisor_agent.rs    39 specialist_agent.rs  ...
```

All eight bodies are the same call: `run_agent_turn(...)`. The Supervisor supervises nothing; the Planner plans nothing. The files' own comments admit this ("real supervisory behavior … is genuine additional depth beyond this first pass").

### 3.2 There is no fleet — only 404 isolated leaves

```
collaborators = []        → 404 / 404
supervisor field set      →   0 / 404
capabilities              → 404 / 404 identical: ["can_reason","can_use_tools","can_store_memory"]
```

No agent can hand off to, delegate to, or escalate to another. The `banking_account_management` prompt *instructs* the agent to "hand those off rather than answering outside scope" — **there is no mechanism to hand off.** The instruction is unfulfillable.

### 3.3 The execution loop is hard-capped at one tool call

`run_agent_turn` is: 1 LLM call → *at most one* tool → 1 LLM call → return. The follow-up prompt literally says `do not call another tool`.

A real finance task — "file my VAT return" — is: pull transactions → classify → compute VAT → check filing calendar → generate the return → submit → confirm. That is 6+ dependent steps. **The engine cannot express it.** No ReAct loop, no step budget, no re-planning.

### 3.4 The multi-step engine exists, works, and is unreachable

`core/src/tools/agents.rs` (`AgentPlan`, `AgentStep`, `depends_on`, `AgentStatus::Paused // Awaiting approval`) and `core/src/tools/sequencer.rs` (`ToolSequencer::execute_agent` — real dependency-ordered loop with context accumulation) are **already written**.

```
ToolSequencer callers:  (none)
```

Consequence: all 8 `agent.*` chain tools — `agent.tax_filing`, `agent.loan_originate`, `agent.sasra_return`, `agent.board_pack`, `agent.alco`, `agent.monthly_report`, `agent.par_remediate`, `agent.audit_basic` — are registered, described as *"runs N tools autonomously"*, and **hard-fail at execution**:

```rust
ExecutorKind::Agent { steps: _ } =>
    Err(CoreError::Internal("Agent execution should be coordinated by the sequencer"))
```

The sequencer that would coordinate them was never wired. **This is the single highest-value fix in the whole report** — the acting engine is already built and one route away from working.

### 3.5 The agents are amnesiac

All 404 declare `can_store_memory`. All 404 have a `[memory]` block with `namespace`, `read_scopes`, `write_scopes`, `retention_days`. `AgentHydrator` copies `memory_namespace` into `AgentConfig`.

**Nothing ever reads or writes it.** `personal_agent_memory` exists in migrations (`20250101000020`) with zero Rust references. Every invocation starts from nothing — no user preferences, no learned corrections, no prior context.

### 3.6 Approval is declared but never enforced

`requires_approval` is in the TOML, in `AgentDefinition`, in the override schema, and readable via `PermissionResolver`. The invoke path **never calls it.** A `tier_required = "institutional"` agent with `requires_approval = true` executes immediately.

And `AgentStatus::Paused // Awaiting approval` — the state that would model this — is in the unreachable sequencer.

### 3.7 42% of the tool surface is unreachable

59 of 140 tools are bound by no agent, including entire capability packs:

| Orphaned group | Count | Notes |
|---|---|---|
| Insurance pack (`ins.*`) | 9 | solvency_margin, claims_triangle, life_valuation, ira_return — **no insurance agent exists at all** |
| SACCO reporting (`sacco.*`) | 6 | member_statement, delinquency_report, sasra_return, capital_ratio |
| Agent chains (`agent.*`) | 8 | dead per §3.4 |
| Document generators (`gen.*`) | 10 | pdf_payslip, word_audit_report, pptx_board_pack, excel_loan_schedule |
| Banking regulatory (`bank.*`) | 8 | ifrs9_ecl, basel3, cbk_report, npl_ratio, nsfr, nim |
| Forensic audit (`audit.*`) | 4 | benfords_law, unexplained_wealth, sampling_plan, timeline_recon |
| **Kenya statutory deductions** | 3 | **`fee.nssf`, `fee.sha`, `fee.housing_levy`** |

That last row matters: commit `de28d79b` just fixed an NSSF cross-engine divergence between Rust and Python — and **no agent can call `fee.nssf`.** The payroll agent binds `fee.paye` and `fee.vat` only. Kenyan payroll without NSSF, SHA, and Housing Levy is wrong.

### 3.8 The system cannot act on the world

Of 140 tools, **exactly one** changes external state: `payments.mpesa_stk_push` (`SideEffect::External`). Everything else is `ReadOnly`, `CreatesFile`, or `WritesMemory`.

There is no: pay a bill, file a return with KRA, submit a SASRA return, post a journal entry, send an invoice, place an order, set a reminder, initiate a transfer.

**This is an advisory system with one payment button, not a finance AI that acts.** And that one button is `requires_tier: Any` with no approval gate — the single riskiest configuration in the fleet.

### 3.9 No autonomy: agents only run when POSTed

No scheduler, cron, event, or webhook path invokes an agent. `scheduled_goals`, `workflows/schedules`, and `admin/scheduled-jobs` all exist — and none of them reference `AGENT_REGISTRY` or `AgentHydrator`. An agent cannot wake up on the VAT deadline, notice a PAR breach, or run a month-end close.

### 3.10 No router — the caller must already know the answer

`POST /api/v2/agents/:key/invoke` requires the exact key. To use the right one of 404, the caller must already know which of 404 is right. `RegistryRouter` and `CapabilityMatcher` are exported from `agents/registry/src/lib.rs` and called by nothing.

`studio_agents` has `trigger_keywords`, and `test_agent` says *"Actual response generation still runs through the normal LLM pipeline at request time"* — but no code consumes `trigger_keywords` for routing. **Every studio agent a tenant creates is unreachable.**

### 3.12 Tool bindings were assigned per *department*, not per *agent* — so most agents cannot do their job

> Added after the first pass, in response to "are they doing the correct job given to them?" The first pass only verified bindings **resolve**. It never checked they are **apt**. They are not.

**404 agents share only 52 distinct tool sets. Every customer department has exactly one** (except `sacco`, which has two):

| Department | Agents | Distinct tool sets |
|---|---|---|
| markets | 22 | **1** |
| erp | 13 | **1** |
| personal_finance | 12 | **1** |
| accounting, banking, property, tax | 10 each | **1** each |
| business_advisory, compliance | 8 each | **1** each |
| insurance, investments, legal | 6 each | **1** each |
| …every other customer department | — | **1** |

Within a department, the agents are functionally identical: same synthesized prompt template, same tools, same one-turn engine. **Only `display_name` and the `purpose` string differ.**

Concretely:

- **All 22 `markets.*` agents** bind the identical two tools: `know.regulation_lookup` + `analytics.scenario_planner`.
  - `markets.trade_execution` has **no execution tool**.
  - `markets.options` has **no options-pricing tool**.
  - `markets.backtesting` has **no backtest engine**.
  - `markets.position_sizing`, `markets.portfolio_analytics`, `markets.forex`, `markets.crypto` — all the same two tools.
- **All 6 `insurance.*` agents** bind the identical four: `ins.premium_calc`, `ins.loss_ratio`, `fee.par`, `analytics.kpi_calculator`. `insurance.claims` does **not** bind `ins.claims_triangle`. `insurance.underwriting_assistant` does not bind `ins.mortality_table` or `ins.life_valuation`.
- **All 14 team engineering agents** bind `team.code_review_checklist` + `team.release_notes_draft`.
- **All 13 `erp.*` agents** bind `doc.ocr` + `gen.csv_export`.
- `healthcare_finance.medical_billing` and `property.landlord` bind the **same three tools**.

**This is the real answer to "are they doing the correct job?"** — structurally valid, semantically wrong for most of the fleet. A correct fix is a **per-agent binding review across all 404**, which §5's R10 badly under-scopes.

**Correction to §3.7 / R11:** the first pass said "no insurance agent exists at all." Wrong — 6 exist. They bind 2 of the 9 `ins.*` tools; the other 7 (`solvency_margin`, `claims_triangle`, `life_valuation`, `ira_return`, `mortality_table`, `reinsurance`, `combined_ratio`, `expense_ratio`) are orphaned. **Insurance does not need new agents; it needs correct bindings.**

### 3.13 Nothing verifies agent behavior

| Test surface | Count |
|---|---|
| `agents/base` unit tests | 5 |
| `agents/registry` unit tests | 43 |
| `agents/runtime` unit tests | 0 |
| **End-to-end tests invoking a real agent key** | **0** |
| **Behavioral tests per agent ("does it do its job")** | **0** |

The 48 existing tests cover *mechanism* (does `parse_tool_call` parse, does the override layer narrow). Nothing covers *behavior*. There is no harness that could tell you whether `tax.vat` computes Kenyan VAT correctly, or whether `markets.options` can price an option at all. **"Ensure they are all working and doing the correct job" currently has zero infrastructure behind it.**

### 3.14 Ten agents can move money; two should

All 10 `banking.*` agents bind `payments.mpesa_stk_push` — the **only** tool in the system that moves money:

```
banking.account_management   banking.banking      banking.credit_card
banking.fx                   banking.mortgage     banking.payment
banking.personal_loan        banking.reconciliation
banking.transfer             banking.treasury
```

`banking.reconciliation` has no business initiating a payment. Neither does `banking.credit_card`, `banking.mortgage`, or `banking.fx`. This is §3.12's per-department binding bug landing on the money tool — and it compounds with §3.6 (approval never enforced) and `requires_tier: Any`.

**This is the sharpest risk in the fleet: 10 agents can initiate an M-Pesa debit, with no approval gate, at any tier.**

Meanwhile — **`integrations.m_pesa`, the actual M-Pesa agent, cannot call M-Pesa.** Its hand-authored prompt instructs it to use `payments.mpesa_stk_push`; it binds only `banking.open_banking_balance`, `banking.open_banking_transactions`, `doc.ocr`.

### 3.15 The `skills` field on all 404 agents resolves to nothing

Every agent declares `skills = ["<department>.<name>"]`. `AgentDefinition` documents it as `// keys into shared/skills registry` (`agents/registry/src/definition.rs:81`).

**There is no skill registry anywhere in the Rust codebase** — no `SkillRegistry`, no `skill_key`, no resolver. `agents/skills/` contains 18 `_folded.py` / `_gap.py` placeholder files and zero definitions.

**Correction to §2:** the first pass reported "zero dangling references" — that was true only for `tool_key`. **A second binding dimension, `skills`, is dangling on all 404 agents.**

### 3.16 `is_active` is never enforced

`GET /api/v2/agents/:key` returns `is_active`. `invoke_agent` never checks it. **Deactivating an agent does not stop it from executing.**

### 3.17 The orchestration layer was designed, scaffolded, and never written

`agents/CHARTER.md` explicitly planned `executive/{chief_of_staff, coordinator, planner, reviewer}/` — the orchestrators. The directory exists. It contains **0 agent definitions**.

Same for the entire meta-layer the charter describes as *"agents that hire, train, and certify other agents"* — which is precisely the machinery for "ensure they are doing the correct job":

| Charter-planned | Exists? | Agent definitions |
|---|---|---|
| `executive/` (coordinator, planner, reviewer, chief_of_staff) | yes | **0** |
| `academy/` (onboarding, evaluations, certifications, graduation) | yes | **0** — all `_REAL_GAP.md` |
| `hiring/` (design, training, testing, validation, certification, deployment) | yes | **0** |
| `retirement/` (archive, deprecated, read_only, shadow_mode) | yes | **0** |
| `skills/`, `shared/` | yes | **0** |
| `work_agents/` | yes | **0** |

So §3.1's "zero orchestrators" is not an oversight — **it was designed, scaffolded, and skipped.** The charter also names the intended sequencing: *"Track 1 #1-2 (tool/worker bindings for Kenya-critical agents first: `tax.*`, `banking.*`, `sacco.*`, `compliance.aml`, `compliance.kyc`), Track 2 #10 (bind the remaining ~390 agents)."* **Track 1 was done — those are the 41 prompts. Track 2 never happened.** That is exactly the §3.12 finding, and it was a known, tracked backlog item all along.

### 3.18 The override layer is fully built and completely unused

`agents/OVERRIDE_LAYER_DESIGN.md` exists, `OverrideLoader` works with narrowing-only validation, `OVERRIDE_REGISTRY` loads at startup, and 43 registry tests cover it.

**Zero `.override.toml` files have been authored.** Load-bearing infrastructure for multi-tenant finance, exercised by nothing.

### 3.19 There is no authorization on the invoke path at all

`invoke_agent` contains **none** of: `tier_required`, `scopes`, `authorize`, `PermissionResolver`, `agent_security`. It authenticates (`Claims`) and reads `tenant_id` — then executes.

Every agent declares both gates, and neither is enforced:

```
[permissions]
scopes        = ["customer_accounting"]     ← never checked
tier_required = "internal"                  ← never checked
```

| `tier_required` | Agents |
|---|---|
| `internal` | **207** — Senti's own team + platform agents |
| `personal` | 164 |
| `business` | 21 |
| `institutional` | **12** |

**Any authenticated personal-tier user can invoke any of the 404**, including `team.ciso`, `team.cfo`, `team.superadmin`, `team.secrets_management`, and every `platform.*` agent. That is a privilege-escalation surface, not a missing feature.

And the enforcement machinery is already built: `agents/security`'s `SecurityEngine` — with `authorize_call(agent_id, credential, required_scope)` and `authorize_all` — is a **live `core/api` dependency**, constructed into `AppState` (`core/api/src/main.rs:145`, `:343`), and **never called**. So does `agents/registry`'s `PermissionResolver`.

**Two complete permission systems, both unwired.** This is the seventh instance of the built-but-not-connected pattern and the most security-relevant one.

### 3.20 No agent observability

`agents/base/src/metrics.rs` (23 lines), `agents/registry/src/telemetry.rs` (28), `agents/registry/src/metrics.rs` (56) — 107 lines of stubs. **Zero agent metrics are emitted from `core/api`**: no invocation count, latency, error rate, tool-failure rate, or token cost.

This compounds with §3.3's fix: a ReAct loop multiplies LLM calls per invocation by up to 6×, across 404 agents, with **no token budget, no rate limit, and no cost visibility.** For an LLM-backed finance product that is an operational and billing risk, not a nice-to-have dashboard.

### 3.21 The swarm layer — 10,420 lines, booted every startup, serving a log line

> **Correction.** Earlier passes called `swarms/` "dormant, all `_folded.rs`." **That was wrong.** It is 10,420 lines of real Rust across 9 workspace-member crates, and `senti-swarm-control` is a live dependency of **both** `core` and `core/api`.

**It boots for real.** `core/api/src/main.rs:336` calls `SentiAgentSystem::boot(&agents_dir)` at every startup, which:
1. loads all 404 definitions into an `AgentRegistry`,
2. boots `TeamSwarm` — hydrating all **122** Team agents, resident for process lifetime,
3. boots `PlatformSwarm` — hydrating all **85** Platform agents, resident,
4. holds `active_customer_swarms` for per-mission customer swarms via `spawn_customer_mission`.

**And here is what those 207 resident agents are made of** (`swarms/team_swarm/src/loader.rs:26-29`, identical in `platform_swarm/src/loader.rs:24-26` and `customer_swarm/src/builder.rs:63-65`):

```rust
let system_prompt = PromptResolver::synthesize(&def);   // bypasses all 41 hand-authored prompts
let llm   = Arc::new(NoopLlm);                          // returns "noop response"
let tools = Arc::new(NoopTools);                        // returns Value::Null
```

**Every startup boots 207 agents that are structurally incapable of doing anything.** `NoopLlm::complete` returns the literal string `"noop response"`; `NoopTools::call` returns `Value::Null`. Each sits behind its own `tokio::sync::Mutex` in a `DashMap`, resident for the life of the process.

Note the third line too: these loaders call `PromptResolver::synthesize()` **directly**, not `resolve()` — so the swarm path bypasses the 41 hand-authored prompts that §2 praised. `registry/prompts/` is invisible to every swarm agent.

**The only consumer of all of this is a log line** (`main.rs:338-339`):
```rust
"SentiAgentSystem booted: {} registry definitions, {} team_swarm agents, {} platform_swarm agents"
```
Beyond that, `swarm_system` is touched only for `.registry.all()` (to seed fleet pools) and `.registry.len()`. **`team_swarm` and `platform_swarm` are never read again.**

**This is worse than dead code — it is a booby trap.** `TeamSwarm::get(key)` is a public accessor returning a hydrated, executable-looking agent. Anyone who wires it into a route gets an agent that confidently returns `"noop response"`. To the codebase's credit, `core/api/src/agent_ops.rs:19-30` documents this honestly — but that warning is buried in one file, and the accessor is public.

**The mission-dispatch API exists and is not mounted.** `swarms/control_plane/src/routes_agents.rs` defines a full `Router`:
```
GET  /api/v2/agents            GET  /api/v2/agents/:key       GET /api/v2/swarms/status
GET  /api/v2/missions          POST /api/v2/missions/dispatch
POST /api/v2/missions/:id/complete
```
It is never mounted in `core/api`. And two of its paths (`/api/v2/agents`, `/api/v2/agents/:key`) **collide with routes `core/api` already serves** — so mounting it naively would shadow the one real, working invocation path. `spawn_customer_mission` is likewise called only from `swarms/control_plane/src/api/agents_api.rs`, inside the unmounted crate.

### 3.22 The orchestration layer §3.1 said was missing is already written — in `swarms/`

This materially changes the recommendation. `swarms/control_plane/src/` contains, as real code:

| File | Lines | What §5 proposed building |
|---|---|---|
| `consensus.rs` | 495 | shared blackboard, leader election, quorum |
| `supervisor.rs` | 159 | R9/W10's supervisory behavior |
| `mission_dispatcher.rs` | 159 | delegation |
| `swarm_registry.rs` | 131 | — |
| `swarm_builder.rs` | 125 | — |
| `scheduler.rs` | 102 | R14/W14's scheduled invocation |
| `mission_planner.rs` | 59 | R9/W10's task decomposition |
| `coordinator.rs` | **10** | (a stub — the one genuine hole) |

**W10 as originally written would have rebuilt ~1,240 lines that already exist.** The real task is not "build orchestrators" — it is **"re-hydrate the swarms with `agent_bridge.rs`'s real ports and mount the mission API."**

`agents/CHARTER.md`'s planned-but-empty `agents/executive/` (§3.17) is therefore *also* misleading: the executive functions weren't skipped, they were built one directory over, under `swarms/`.

### 3.23 The real reason the swarms are no-ops: a dependency direction problem

This is not laziness — it is an architectural constraint worth stating, because it determines the fix.

`agents/base` deliberately has zero network/DB dependencies (§2, and the design is correct). The real ports live in `core/api/src/agent_bridge.rs`. But `core/api` **depends on** `swarms/control_plane`, so the swarm loaders cannot reach back into `core/api` for `InferenceLlmPort`/`ExecutorToolPort` — that would be a dependency cycle. `NoopLlm`/`NoopTools` were the only things in scope at that layer.

**The fix is dependency injection, not a new crate:** `TeamSwarm::boot` / `PlatformSwarm::boot` / `CustomerSwarmBuilder::spawn_for_mission` must take `Arc<dyn LlmPort>` and `Arc<dyn ToolPort>` as **parameters**, supplied by `main.rs` — which already has both. The ports pattern already supports this; the loaders simply hardcode the no-op implementations instead of accepting them.

### 3.24 Four parallel agent systems, not three

Revising §1. The repo carries:

| # | System | Status |
|---|---|---|
| 1 | `agents/` + `core/api/agent_invocation.rs` | **live and real** — the only path with real LLM + real tools |
| 2 | `swarms/` (10,420 LOC, 9 crates) | **boots every startup**, 207 resident no-op agents, API unmounted |
| 3 | `studio_agents` (Postgres, tenant-authored) | CRUD only, never invoked (§3.10) |
| 4 | `agents/runtime` + `runtime/` (fleet) | partially wired via `runtime_ops`; `agents/runtime` has 0 `core/api` dependents |

Systems 1 and 2 **both** load all 404 definitions, **both** hydrate agents, and disagree on prompts (`resolve()` vs `synthesize()`) and ports (real vs no-op). They do not share state. `AGENT_REGISTRY` (system 1) and `swarm_system.registry` (system 2) are **two independent in-memory copies of the same 404 TOML files**.

### 3.11 No audit trail on invocation

`invoke_agent` writes no row. No record of which agent ran, for which tenant, what it was asked, what it answered, which tools fired. For a regulated finance product in Kenya (CBK/SASRA/ODPC), this is a compliance blocker, not a nice-to-have.

---

## 4. Should we add more agents?

**No. Not one.** 363 of the existing 404 are boilerplate with synthesized prompts, no memory, no collaborators, and one hard-capped turn. Adding agent #405 adds a row, not a capability.

The fleet is **~5–8x oversized relative to its engine.** The correct move is to *deepen* what exists.

### The three real coverage gaps (fill by binding, not by adding)

1. **Insurance** — 9 `ins.*` tools, zero agents. This is the only genuine domain hole. 3–4 agents (underwriting, claims, solvency/IRA reporting, actuarial valuation) unlock a whole pack.
2. **Orchestrators** — 0 of 404 are Supervisor/Planner/Coordinator. Need ~5–8 real ones (one per major department) to make the other 404 composable.
3. **Statutory payroll completeness** — bind `fee.nssf`, `fee.sha`, `fee.housing_levy` to `accounting.payroll`. Not a new agent; a 3-line TOML fix.

---

## 5. Recommendations — ordered by (value to "acts") ÷ (effort)

### Tier 1 — Makes it act. Do these first.

**R1. Wire `ToolSequencer` to a route.** *Highest value in the report.*
The multi-step engine with dependency ordering, context accumulation, and an `Awaiting approval` state is already written and has zero callers. Add `POST /api/v2/agents/chains/:chain_key/execute` → `ToolSequencer::execute_agent`. This alone turns 8 declared-dead multi-step chains (`agent.tax_filing`, `agent.loan_originate`, `agent.sasra_return`…) into working autonomous sequences.
→ `core/src/tools/sequencer.rs`, `core/api/src/api/routes.rs`

**R2. Give `run_agent_turn` a real bounded ReAct loop.**
Replace `1 call → 1 tool → 1 call` with `loop { llm → tool } until done or step_budget exhausted`, budget from the TOML. Keep the unbound-tool rejection. Without this, no agent can complete a real finance task.
→ `agents/base/src/execution.rs`

**R3. Enforce `requires_approval` on the invoke path.**
The field is declared on all 404, readable via `PermissionResolver`, and never checked. Return `202 + approval_id` instead of executing; resume on approval. Reuse `AgentStatus::Paused`. **Prerequisite for ever adding a second state-changing tool.**
→ `core/api/src/agent_invocation.rs`

**R4. Audit-log every invocation.**
New `agent_invocations` table: agent_key, tenant_id, user, input, response, tools_invoked, approval_id, latency. Non-negotiable for CBK/SASRA/ODPC.

**R5. Gate `payments.mpesa_stk_push`.**
It is the only tool that moves money, and it is `requires_tier: Any` with no approval. Raise the tier and force it through R3 before R6 adds more like it.

### Tier 2 — Makes it useful.

**R6. Add a real action-tool tier + a `can_act` capability.**
The capability vocabulary has no notion of acting. Add `can_act` / `can_transact` / `can_approve`, and build out `SideEffect::External` tools behind R3's gate: KRA iTax filing, SASRA submission, journal posting, invoice dispatch, bill payment. **This is what "acts" actually means** — and every one must be approval-gated.

**R7. Wire agent memory.**
`personal_agent_memory` table + `[memory]` blocks + `can_store_memory` all exist and connect to nothing. Implement read-on-hydrate / write-on-completion scoped by `namespace` and `read_scopes`, honoring `retention_days`.

**R8. Build the router.** `RegistryRouter`/`CapabilityMatcher` are exported and uncalled. `POST /api/v2/agents/route` → intent → best agent. Fold in `studio_agents.trigger_keywords` so tenant-created agents become reachable at all.

**R9. Instantiate 5–8 real orchestrators.**
Pick a Supervisor per major department and give `supervisor_agent.rs` genuinely different behavior (decompose → delegate to collaborators → aggregate → review). Populate `collaborators` for the ~40 prompt-authored agents first. This is what makes the other 404 composable instead of 404 dead ends.

**R10. Bind the 59 orphaned tools — starting with `fee.nssf` / `fee.sha` / `fee.housing_levy` on `accounting.payroll`.** A 3-line TOML fix that corrects Kenyan payroll. Then the `sacco.*` reports to the 6 SACCO agents, `gen.*` to their domain owners, `bank.*` regulatory to `banking_institutions`.

**R11. Add 3–4 insurance agents.** The only true domain hole; 9 built tools waiting.

### Tier 3 — Hygiene.

**R12. CI: fail the build on a dangling `tool_key`.** Currently 404/404 clean — lock that in before it rots. Extend to `collaborators` and `supervisor` once populated.

**R13. Replace synthesized prompts for the top ~60 agents.** The 41 hand-authored ones prove the pattern works; markets (22 agents) and personal_finance (12) are the biggest un-prompted clusters.

**R14. Decide the fate of System B.** `agents/runtime` (36 exempted `unwrap()`s), `swarms/` (all `_folded.rs`), and `digital_workers/` are dormant with zero `core/api` dependency. Connect, replace, or delete — but stop carrying three parallel agent systems.

**R15. Differentiate or delete 7 templates.** Either give Coordinator/Planner/Reviewer/etc. real distinct behavior (with R9) or collapse to one `SpecialistAgentTemplate` and stop implying a hierarchy that doesn't exist.

---

## 6. Bottom line

You have **404 well-catalogued, correctly-wired, single-turn advisors** and **one payment button**.

The gap between that and "a finance AI that acts" is **not more agents** — it's four things, three of which are already written and merely unwired:

| What's missing | Status |
|---|---|
| A multi-step engine | written (`ToolSequencer`) — **0 callers** |
| An approval gate | declared on all 404 — **never enforced** |
| Memory | table + config exist — **never read/written** |
| Tools that change the world | **1 of 140** — this one must actually be built |

**Do R1 through R5 and the system starts acting.** Everything after that is breadth.

---

## 7. What this document is NOT

This is a **diagnosis**, not a build spec. It establishes *what is broken, why it matters, and in what order to care*. It is roughly **40% of what you need to actually build and verify the fleet**, and it is deliberately honest about the remaining 60%:

| Missing | Why it blocks building |
|---|---|
| **Per-fix implementation detail** | R1 says "wire `ToolSequencer` to a route" — not the handler signature, how `chain_key` params are validated, how tenant/auth threads through `ToolCaller::Agent`, or how `CoreError` maps to `AppError`. Every one of R1–R15 is a headline, not a diff. |
| **Acceptance criteria per item** | Nothing states "done means *this* passes." Without it, every item is arguable-complete. |
| **Hard dependency order** | The tiers imply order but don't state blocks. Real edges: **R2 changes the signature R1 consumes** · **R3 must land before R6** (action tools without an approval gate is the worst possible state) · **R4 should precede R6** (no unaudited money movement) · **R9 requires R2** (delegation needs >1 turn). |
| **Per-agent behavioral spec (the big one)** | §3.12 proves bindings are per-department, so **all 404 need a per-agent review**: what is this agent's job, which of the 140 tools does that job actually require, what must it refuse, what does it hand off. That is 404 specs. R10 under-scopes this to "bind the 59 orphans." |
| **Orphan → owner mapping** | 59 orphaned tools; §5 names owners for 4 groups. The other ~35 have no assigned home. |
| **A verification harness** | Per §3.13 there are **0** behavioral tests. Needs: a golden-case fixture set per agent (input → expected tool calls → expected refusals), plus structural CI guards (dangling `tool_key`, agents sharing a toolset with a sibling, `system_prompt_ref` with no file). |
| **Migration DDL** | R4's `agent_invocations` and R3's approval table have no schema written. |

**That companion build spec now exists: `AGENT_FLEET_BUILD_SPEC.md`** — W1–W20, each with exact files, signatures, migration DDL, acceptance criteria, and a dependency graph. §5's R1–R15 are the *reasoning*; the build spec's W-items are the *work queue*. Where they disagree, the build spec wins (it was written after §3.12–§3.18 and re-ranks accordingly — notably W7, unbinding the money tool, which §5 did not contain at all).

The one thing the build spec still defers by design: **per-agent rows for all 404.** That is W8, and it needs domain judgment per agent rather than a guess in a spec. W8 defines the method, the four verdicts (ok / rebind / tool gap / retire), the priority order, and the acceptance bar.
