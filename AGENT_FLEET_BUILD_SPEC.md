# Senti Agent Fleet — Build Spec & Work Queue

**Date:** 2026-09-14
**Companion to:** `AGENT_FLEET_AUDIT_2026-09-14.md` (the diagnosis — read §3 first)
**This document:** what to build, in what order, with what acceptance criteria.

Every item below is scoped so one person can pick it up, build it, and prove it done without re-deriving the audit.

---

## 0. Read this first: the dependency graph

```
                      ┌─────────────────────────────────────┐
  W1 ToolSequencer ──▶│                                     │
  route              │  W5 approval gate  ──▶  W6 audit log │
  W2 ReAct loop  ────▶│         │                           │
                      └─────────┼───────────────────────────┘
                                │
        W3 is_active            ▼
        W4 skills field    W7 unbind money tool ──▶ W12 action tools
                                                        │
  W8 binding matrix ──▶ W9 rebind fleet ───┐
                                  │         ▼
  W21 tier/scope gate             │   W23 real ports into swarms
  W22 observability (ship w/ W2)  │         │
                                  │         ├──▶ W10 wire existing orchestrators
                                  │         └──▶ W24 mount mission API
                                  ▼
                           W11 memory      W13 router     W14 scheduler
```

**Hard blocks — violating these creates a worse state than doing nothing:**

| Edge | Why |
|---|---|
| **W5 → W12** | Adding state-changing tools before an approval gate exists is the single worst move available. Do not build W12 first. |
| **W6 → W12** | No unaudited money movement. Regulatory, non-negotiable. |
| **W7 before anything else touching banking** | 10 agents can currently initiate an M-Pesa debit with no gate. This is a live risk, not a design debt. |
| **W2 → W10** | Delegation is impossible in a 1-turn engine. Orchestrators built on W2-as-is will be fake. |
| **W2 → W9** | Rebinding agents to 4–6 apt tools is wasted while the engine can call only one per turn. |
| **W8 → W9** | Don't rebind without deciding the correct set first. |
| **W2 ⇄ W22** | Ship them together. A 6× LLM-call multiplier with no token budget or cost visibility is a billing incident waiting to happen. |
| **W23 → W10** | `swarms/control_plane` already contains supervisor/mission_planner/dispatcher/consensus (~1,240 LOC). Read them before writing orchestration code, or you will rebuild them. |
| **W23 → W24** | Mounting the mission API while swarms hold `NoopLlm` ships agents that reply `"noop response"` to users. |
| **W21 before any wider rollout** | Today any personal-tier caller can invoke all 207 `internal` agents (`team.cfo`, `team.ciso`, `team.superadmin`). This is a live privilege-escalation surface, not design debt. |

**Recommended sequence:** `W7 → W3 → W21` (close the live risks — roughly two days), then `W1 → W2+W22 → W5 → W6` (the engine + safety), then `W8 → W9` (the fleet), then `W10 → W11 → W13 → W14` (the depth), with `W4`, `W15`, `W16` as parallel hygiene.

---

## PHASE 1 — Safety & the acting engine

### W7. Unbind the money tool from 8 agents that shouldn't have it
**Audit ref:** §3.14 · **Effort:** 30 min · **Do this first**

All 10 `banking.*` agents bind `payments.mpesa_stk_push`. Remove the `[[tools]]` block for it from:

```
agents/customer/banking/account_management.toml   agents/customer/banking/banking.toml
agents/customer/banking/credit_card.toml          agents/customer/banking/fx.toml
agents/customer/banking/mortgage.toml             agents/customer/banking/personal_loan.toml
agents/customer/banking/reconciliation.toml       agents/customer/banking/treasury.toml
```

**Keep** on `banking.payment` and `banking.transfer` only.
**Add** to `agents/customer/integrations/m_pesa.toml` — its hand-authored prompt already instructs it to use this tool and it isn't bound (§3.14).

Also fix the ghost tool in that prompt: `registry/prompts/integrations_m_pesa.md` references `payments.mpesa_stk_push_status`, which does not exist. The real key is `payments.mpesa_status`.
And `registry/prompts/sacco_sasra_reporting.md` references `sacco.liquidity_ratio` — verify against the registry and correct or bind.

**Acceptance:**
- `grep -rl 'payments.mpesa_stk_push' agents --include=*.toml | wc -l` → **3** (`banking.payment`, `banking.transfer`, `integrations.m_pesa`)
- The prompt-coherence script (W16) reports **0** ghost tools across all 41 prompts.

---

### W3. Enforce `is_active` on the invoke path
**Audit ref:** §3.16 · **Effort:** 15 min

In `core/api/src/agent_invocation.rs::invoke_agent`, immediately after the `AGENT_REGISTRY.get` lookup:

```rust
if !def.is_active {
    return Err(AppError::Validation(
        format!("agent '{}' is not active", agent_key)
    ));
}
```

**Acceptance:** a test that flips `is_active = false` on a definition and asserts `invoke` returns 4xx without an LLM call. Today deactivation is cosmetic.

---

### W1. Wire `ToolSequencer` to a route
**Audit ref:** §3.4 · **Effort:** 1 day · **Highest value in the report**

`ToolSequencer::execute_agent` (`core/src/tools/sequencer.rs`) is a working dependency-ordered multi-step engine with context accumulation and an `AgentStatus::Paused // Awaiting approval` state. It has **zero callers**, so all 8 `agent.*` chain tools hard-fail.

**Build:**
1. New handler `core/api/src/agent_chains.rs`:
   ```rust
   pub async fn execute_chain(
       State(state): State<AppState>,
       claims: Claims,
       Path(chain_key): Path<String>,
       Json(payload): Json<ExecuteChainPayload>,   // { params: serde_json::Value }
   ) -> Result<Json<serde_json::Value>, AppError>
   ```
2. Validate `chain_key` resolves in `TOOL_REGISTRY` **and** that its executor is `ExecutorKind::Agent` — else `AppError::NotFound`.
3. Enforce `schema.requires_tier` against `claims` before executing. All 8 chains are `UserTierRequired::Business`; today nothing checks it.
4. Thread the caller through: `ToolSequencer::execute_agent` currently takes no caller/tenant. **Extend its signature** to accept `ToolCaller::Agent { agent_id, step }` and a `&PgPool`, matching what `ExecutorToolPort` already passes (`core/api/src/agent_bridge.rs`).
5. Map `CoreError` → `AppError` (`CapabilityNotFound` → 404, `Internal` → 500).
6. Register in `core/api/src/api/routes.rs`:
   ```
   .route("/api/v2/agents/chains/:chain_key/execute", post(agent_chains::execute_chain))
   .route("/api/v2/agents/chains",                    get(agent_chains::list_chains))
   ```

**Do NOT** change `ExecutorKind::Agent`'s arm in `executor.rs` to recurse — its error is correct; sequencing belongs one level up.

**Acceptance:**
- `POST /api/v2/agents/chains/agent.tax_filing/execute` returns an `AgentProgress` with `total_steps == 6` and `status: Complete`, having actually invoked all 6 sub-tools.
- All 8 chains execute. None returns `"should be coordinated by the sequencer"`.
- A chain containing a deliberately failing step returns `AgentStatus::Failed { step, reason }` — not a 500.
- A `personal`-tier caller is rejected on a `Business`-tier chain.

---

### W2. Give `run_agent_turn` a bounded ReAct loop
**Audit ref:** §3.3 · **Effort:** 2 days · **Blocks W9, W10**

Today: 1 LLM call → ≤1 tool → 1 LLM call, with the follow-up prompt saying `do not call another tool`. Real finance tasks are 6+ dependent steps.

**Build** in `agents/base/src/execution.rs`:

```rust
pub struct AgentTurnConfig {
    pub max_steps: u8,          // from TOML, default 6
    pub max_tool_errors: u8,    // default 2, then degrade
}

pub async fn run_agent_turn(
    system_prompt: &str,
    task: &AgentTask,
    bound_tools: &[String],
    cfg: &AgentTurnConfig,
    llm: &dyn LlmPort,
    tools: &dyn ToolPort,
) -> Result<AgentOutput, AgentError>
```

Loop: `llm.complete` → `parse_tool_call` → if none, return · if unbound, keep the existing honest `unresolved_tool_request` rejection · if bound, call it, append the result to a running transcript, decrement budget, repeat. On budget exhaustion return the last response with a new `budget_exhausted: bool` on `AgentOutput`.

**Preserve exactly:**
- The unbound-tool rejection (never invoke an unauthorized tool).
- `AgentOutput.tools_invoked` — now a full ordered trace, not 0–1 entries.
- All 5 existing tests in that file must still pass. `bound_tool_call_is_invoked_and_folded_into_a_second_response` asserts today's shape — extend it, don't delete it.

Add to the TOML schema + `AgentDefinition` + `AgentConfig`: `max_steps` (optional, default 6). Wire through `AgentHydrator`. Allow the override layer to *narrow* it only (never raise) — matching the existing narrowing-only invariant.

**Acceptance:**
- New test: a fake LLM emitting 4 sequential `TOOL_CALL` lines produces 4 entries in `tools_invoked`, in order.
- New test: budget of 2 against an LLM that always emits a tool call returns `budget_exhausted: true` and exactly 2 invocations.
- New test: an unbound tool at step 3 still yields `unresolved_tool_request` and stops.
- All 8 templates compile against the new signature.

---

### W5. Enforce `requires_approval`
**Audit ref:** §3.6 · **Effort:** 2–3 days · **BLOCKS W12 — do not skip**

The field is on all 404 agents, in the override schema, readable via `PermissionResolver::requires_approval` (which correctly fails closed for unknown keys) — and **never called on the invoke path**.

**Migration** `migrations/<ts>_agent_approvals.sql`:
```sql
CREATE TABLE IF NOT EXISTS agent_approvals (
    approval_id   UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    agent_key     TEXT        NOT NULL,
    tenant_id     TEXT,
    requested_by  TEXT        NOT NULL,
    input         TEXT        NOT NULL,
    status        TEXT        NOT NULL DEFAULT 'pending',   -- pending|approved|rejected|expired
    decided_by    TEXT,
    decided_at    TIMESTAMPTZ,
    reason        TEXT,
    expires_at    TIMESTAMPTZ NOT NULL DEFAULT NOW() + INTERVAL '24 hours',
    created_at    TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_agent_approvals_pending
  ON agent_approvals(tenant_id, status) WHERE status = 'pending';
```

**In `invoke_agent`:** resolve approval need from the definition **and** the tenant override. If required → insert a `pending` row and return `202 Accepted` with `{ approval_id, status: "pending_approval" }`. **Do not execute.**

**New routes:**
```
GET  /api/v2/agents/approvals                    -> pending for tenant
POST /api/v2/agents/approvals/:id/approve        -> execute now, return the result
POST /api/v2/agents/approvals/:id/reject         -> record reason
```

Approver must not be `requested_by` (four-eyes). Reject expired rows. Reuse `AgentStatus::Paused` for the chain-level equivalent in W1.

**Acceptance:**
- An agent with `requires_approval = true` returns 202 and writes no tool call. Verify via the W6 audit log that zero tools fired.
- Approving executes and returns the real result.
- Self-approval is rejected.
- An expired approval cannot be approved.
- A tenant override raising `requires_approval` false→true is honored; true→false is **rejected** by the narrowing-only invariant. *(Confirm the existing loader treats this as narrowing — if not, that's a bug to fix here.)*

---

### W6. Audit-log every invocation
**Audit ref:** §3.11 · **Effort:** 1 day · **Regulatory blocker (CBK / SASRA / ODPC)**

```sql
CREATE TABLE IF NOT EXISTS agent_invocations (
    invocation_id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    agent_key     TEXT        NOT NULL,
    tenant_id     TEXT,
    user_id       TEXT        NOT NULL,
    input         TEXT        NOT NULL,
    response      TEXT,
    tools_invoked JSONB       NOT NULL DEFAULT '[]',
    steps_used    INT,
    approval_id   UUID REFERENCES agent_approvals(approval_id),
    outcome       TEXT        NOT NULL,   -- completed|failed|budget_exhausted|awaiting_approval
    error         TEXT,
    latency_ms    INT,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_agent_inv_tenant_time ON agent_invocations(tenant_id, created_at DESC);
CREATE INDEX idx_agent_inv_key         ON agent_invocations(agent_key, created_at DESC);
```

Write from `invoke_agent` **and** from W1's chain handler. Log on the failure path too — a failed invocation is the one you most need a record of. Never log tool *results* verbatim (they carry balances and PII); log tool keys, success flags, and latency.

**Acceptance:** one row per invocation including failures and 202s; `tools_invoked` matches `AgentOutput.tools_invoked`; a load test of 50 concurrent invocations yields exactly 50 rows.

---

### W21. Enforce `tier_required` and permission `scopes` on the invoke path
**Audit ref:** §3.19 · **Effort:** 1–2 days · **Do in Phase 1, alongside W3/W7 — this is a live privilege-escalation surface**

`invoke_agent` contains none of `tier_required`, `scopes`, `authorize`, `PermissionResolver`, or `agent_security`. It authenticates and executes. **Any authenticated personal-tier user can invoke all 404 agents**, including the 207 `internal` (team/platform) and 12 `institutional` ones — `team.ciso`, `team.cfo`, `team.superadmin`, `team.secrets_management`.

Both enforcement systems are already built and wired into `AppState`:
- `agents/security::SecurityEngine::authorize_call(agent_id, credential, required_scope)` — live `core/api` dependency, constructed at `core/api/src/main.rs:343`, held at `:145`, **never called**.
- `agents/registry::PermissionResolver` — also uncalled.

**Build** in `invoke_agent`, after the W3 `is_active` check and *before* hydration:
1. **Tier gate.** Map `Claims` → caller tier, compare against `def.permissions.tier_required` with an explicit ordering (`personal < business < institutional`; `internal` requires a Senti-staff claim, **not** a customer tier at any level). Reject with 403.
2. **Scope gate.** Check the caller's granted scopes against `def.permissions.scopes` via `PermissionResolver`. Reject with 403.
3. Apply the tenant override's `narrow_permission_scopes` — the override layer already models this and nothing consumes it.
4. Log every rejection to W6's `agent_invocations` with `outcome = 'denied'`. A denied privileged-agent attempt is exactly the event a SOC needs.

**Decide explicitly and write it down:** whether `internal`-tier agents should be reachable via this public endpoint *at all*, or only via an internal-only route. Given 207 of them describe Senti's own org, a separate route is the safer answer.

**Acceptance:**
- A personal-tier caller gets 403 on `team.cfo`, `team.ciso`, and every `platform.*` agent — **before** any LLM call (assert via the W6 log that zero tools fired).
- A personal-tier caller still succeeds on `tax.vat`.
- An institutional agent rejects a business-tier caller.
- A tenant override narrowing scopes causes a previously-allowed call to be denied.
- A test enumerating all 404 asserts every one is reachable *only* at or above its declared tier. This is the test that would have caught §3.19.

---

### W22. Agent observability and cost control
**Audit ref:** §3.20 · **Effort:** 2–3 days · **Pair with W2 — do not ship the ReAct loop without it**

107 lines of metrics/telemetry stubs across `agents/base` and `agents/registry`; **zero agent metrics emitted from `core/api`.**

W2 multiplies LLM calls per invocation by up to 6×, across 404 agents, with no token budget, no rate limit, and no cost visibility.

**Build:**
1. Emit per invocation: count, latency histogram, outcome (`completed`/`failed`/`denied`/`budget_exhausted`), steps used, tool-failure rate — labelled by `agent_key` and `tenant_id`. Reuse the platform's existing metrics stack rather than the stub crates.
2. **Token accounting.** `InferenceLlmPort::complete` must return usage, not just text — extend the `LlmPort` return type (or add a sibling method) so prompt/completion tokens reach `agent_invocations` (add `tokens_in`, `tokens_out`, `est_cost` columns to W6's table).
3. **Per-tenant rate limit and token budget** on agent invocation, enforced before the first LLM call. A runaway ReAct loop across 404 agents is a billing incident.
4. Alert on: tool-failure rate spike, `budget_exhausted` rate, and `denied` rate (the last is a security signal, per W21).

**Acceptance:** a dashboard query answers "which agent cost the most this week, and what was its failure rate"; a tenant exceeding its token budget is rejected before the LLM call, logged with `outcome = 'budget_denied'`.

---

## PHASE 2 — Make the 404 agents do their actual jobs

### W8. Build the binding matrix (the decision pass)
**Audit ref:** §3.12 · **Effort:** 3–5 days · **Blocks W9**

§3.12's finding: **404 agents share 52 tool sets; every customer department has exactly one.** All 22 `markets.*` agents bind the same 2 tools, so `markets.trade_execution` has no execution tool and `markets.options` has no pricing tool. `agents/CHARTER.md` confirms this was a *known, tracked* gap: Track 1 bound the Kenya-critical agents (the 41 with prompts); "Track 2 #10 — bind the remaining ~390" never ran. **This is that task.**

Produce `AGENT_BINDING_MATRIX.md`, one row per agent:

| agent_key | job (one sentence) | tools it needs | currently bound | verdict | action |
|---|---|---|---|---|---|
| markets.options | Price and explain option contracts | *(needs an options-pricing tool — none exists)* | know.regulation_lookup, analytics.scenario_planner | **tool gap** | build `markets.option_price` |
| markets.trade_execution | Place and track orders | *(needs an order tool — none exists)* | same 2 | **tool gap** | build or descope agent |
| insurance.claims | Assess and process claims | ins.claims_triangle, ins.loss_ratio, doc.ocr | ins.premium_calc, ins.loss_ratio, fee.par, analytics.kpi_calculator | **rebind** | +claims_triangle, +doc.ocr, −fee.par |
| accounting.payroll | Compute Kenyan payroll | fee.paye, **fee.nssf**, **fee.sha**, **fee.housing_levy**, gen.pdf_payslip | fee.paye, fee.vat, … | **rebind** | add the 3 statutory deductions |

Each row lands in one of four verdicts:
- **ok** — bindings are apt, leave alone
- **rebind** — the right tools exist, wire them (cheap; this is most of the fleet)
- **tool gap** — no tool in the 140 can do this job → new tool needed, or descope the agent
- **retire** — the agent has no distinct job (expect a real number here; 52 toolsets across 404 agents means many are duplicates in substance as well as bindings)

**Scope order — do not attempt all 404 at once:**
1. The 41 prompt-authored agents (tax, banking, compliance, integrations, sacco) — highest traffic, and their prompts already declare intended tools, so the "needs" column is mostly written for you.
2. The remaining 156 customer agents — revenue-facing.
3. The 207 team/platform agents — **defer.** These serve Senti internally; there is no evidence they are invoked at all.

**Acceptance:** every one of the 197 customer agents has a verdict; a tally of ok/rebind/tool-gap/retire; and the resolution for all 59 orphaned tools (which agent owns each, or an explicit "delete this tool").

---

### W9. Rebind the fleet
**Audit ref:** §3.12 · **Effort:** 1–2 weeks · **Requires W2 and W8**

Execute the matrix. Mechanical TOML edits once W8 has decided. Also populate `collaborators` here — W10 needs a delegation graph and today it is empty on all 404.

**Acceptance:**
- Distinct tool-set fingerprints rise from **52** toward one-per-agent-role. Concretely: no department may have exactly 1 toolset unless it has 1 agent.
- Orphaned tools drop from **59** toward 0 (or the tool is deleted).
- CI guard W15 passes.

---

### W23. Inject real ports into the swarm loaders
**Audit ref:** §3.21, §3.23 · **Effort:** 2–3 days · **Requires W2 · Do before W10**

`SentiAgentSystem::boot()` runs at every startup (`core/api/src/main.rs:336`) and hydrates **207 agents** (122 Team + 85 Platform) that hold `NoopLlm` (returns `"noop response"`) and `NoopTools` (returns `Value::Null`), resident for process lifetime. Customer swarms do the same per mission. They also call `PromptResolver::synthesize()` directly, **bypassing all 41 hand-authored prompts**.

Root cause is a dependency direction problem (§3.23), not laziness: `core/api` depends on `swarms/control_plane`, so the loaders cannot reach into `core/api` for the real ports without a cycle.

**Fix — dependency injection, no new crate:**
1. Change signatures to accept the ports rather than hardcode them:
   ```rust
   TeamSwarm::boot(registry, llm: Arc<dyn LlmPort>, tools: Arc<dyn ToolPort>)
   PlatformSwarm::boot(registry, llm, tools)
   CustomerSwarmBuilder::spawn_for_mission(..., llm, tools)
   SentiAgentSystem::boot(agents_dir, llm, tools)
   ```
2. `main.rs` supplies `InferenceLlmPort` + `ExecutorToolPort` — it already constructs both for the live invoke path.
3. Replace `PromptResolver::synthesize(&def)` with `resolve(&def)` in all three loaders, using the same multi-dir resolver `agent_invocation.rs` builds (`registry/` then `agents/`). This alone makes the 41 hand-authored prompts reachable from the swarm path.
4. Delete `NoopLlm`/`NoopTools` from `agents/base`'s **public** exports (`lib.rs:63`) — keep them `#[cfg(test)]`. They exist to be accidentally used; `TeamSwarm::get()` is a public accessor handing out convincing no-op agents (§3.21).

**Decide first (cheaper option, pick deliberately):** booting 207 resident agents that nothing invokes costs memory and 207 mutexes per process. If the mission API (W24) is not going to be mounted soon, the honest move is to **not boot Team/Platform swarms at all** and hydrate on demand. Choose one; do not leave 207 no-op agents resident.

**Acceptance:**
- `grep -rn "NoopLlm\|NoopTools" swarms/` returns **0** outside `#[cfg(test)]`.
- A Team agent fetched via `TeamSwarm::get()` and executed returns a real LLM response, not `"noop response"`.
- A swarm-path agent with a hand-authored prompt gets that file's content, not synthesis — assert on a known phrase from `registry/prompts/tax_vat.md`.
- Startup logs show the same 404/122/85 counts as before (no regression in what boots).

---

### W24. Mount the mission-dispatch API — carefully
**Audit ref:** §3.21 · **Effort:** 2–3 days · **Requires W23, W21, W6**

`swarms/control_plane/src/routes_agents.rs` defines a working 7-route `Router` (`/api/v2/missions/dispatch`, `/api/v2/swarms/status`, …) that is **never mounted**. `spawn_customer_mission` is reachable only from inside the unmounted crate.

**Two of its paths collide with routes `core/api` already serves** — `/api/v2/agents` and `/api/v2/agents/:key`. Mounting it naively would shadow the one real working invocation path.

**Build:**
1. Mount **only** the mission/swarm routes under a non-colliding prefix (`/api/v2/swarms/...`). Drop `routes_agents.rs`'s duplicate agent-listing routes — `core/api` already owns those.
2. Apply W21's tier/scope gate and W5's approval gate to `missions/dispatch`. A mission spawns a whole swarm; it must not be a weaker gate than a single invoke.
3. Log dispatch/complete to W6's `agent_invocations` with the `mission_id` that `AgentTask` already carries and never populates.

**Acceptance:** a dispatched mission spawns a customer swarm, executes with real ports, and writes one audit row per agent invocation; `/api/v2/agents/:key` still resolves to `agent_invocation::get_agent_definition`, not the swarm crate's version.

---

### W10. Wire the existing orchestrators (do not rebuild them)
**Audit ref:** §3.1, §3.2, §3.17, §3.22 · **Effort:** 1 week · **Requires W2, W23**

> **Corrected after §3.22.** The original version of this item said "build 5–8 real orchestrators." That would have rebuilt ~1,240 lines that already exist in `swarms/control_plane/src/`: `consensus.rs` (495), `supervisor.rs` (159), `mission_dispatcher.rs` (159), `swarm_registry.rs` (131), `swarm_builder.rs` (125), `scheduler.rs` (102), `mission_planner.rs` (59). Read those **before** writing any orchestration code.

The genuine gaps are narrower than they looked:
- `swarms/control_plane/src/coordinator.rs` is **10 lines** — a real stub, and the one place new code is clearly needed.
- The 8 `agents/base/src/templates/*.rs` are still behaviorally identical, and all 404 TOMLs are still `template = "Specialist"` with empty `collaborators`.
- `agents/executive/` is empty — but per §3.22 its intended function lives in `swarms/`, so **decide whether `agents/executive/` should exist at all** rather than populating it by reflex.

**Build:**
1. Read `supervisor.rs` and `mission_planner.rs` first; make `supervisor_agent.rs` / `planner_agent.rs` delegate to them rather than reimplement.
2. Fill in `coordinator.rs`.
3. Populate `collaborators` in the TOMLs (W9 does the bulk of this) so `mission_dispatcher` has a real delegation graph.
4. Enforce a delegation depth cap (suggest 3) and cycle detection — check whether `mission_dispatcher.rs` already has these before adding them.

`agents/CHARTER.md` planned `executive/{chief_of_staff, coordinator, planner, reviewer}/`. The directory exists with **0 definitions**. All 404 agents are `template = "Specialist"`; 7 of 8 Rust templates are instantiated by nothing, and all 8 bodies are the same `run_agent_turn` call.

**Build:**
1. Give `supervisor_agent.rs`, `planner_agent.rs`, `coordinator_agent.rs`, `reviewer_agent.rs` genuinely different `execute` bodies. Supervisor: decompose → delegate to `collaborators` → aggregate → review. Planner: decompose into an `AgentPlan` (reuse `core/src/tools/agents.rs` — it already models steps and `depends_on`).
2. Add an `AgentPort` to `agents/base` — a third port alongside `LlmPort`/`ToolPort`, letting one agent invoke another. Implement it in `core/api/src/agent_bridge.rs` over the same hydrate path. **Preserve the ports pattern: `agents/base` must stay free of network/DB deps.**
3. Author definitions under `agents/executive/` with real `collaborators` lists.
4. Enforce a delegation depth cap (suggest 3) and cycle detection. An orchestrator that can delegate to itself is a bill, not a feature.

**Acceptance:**
- A Supervisor invocation shows sub-agent calls in its `tools_invoked`/delegation trace.
- Cycle detection: A→B→A is rejected, not recursed.
- Depth cap enforced.
- Each of the 4 templates has a behavioral test proving it does something the others don't. If you cannot write that test, collapse the template (see W17).

---

## PHASE 3 — Depth

### W11. Wire agent memory
**Audit ref:** §3.5 · **Effort:** 3–4 days

All 404 declare `can_store_memory` and carry a `[memory]` block (`namespace`, `read_scopes`, `write_scopes`, `retention_days`). `AgentHydrator` copies `memory_namespace` into `AgentConfig`. **Nothing reads or writes it.** `personal_agent_memory` exists in `migrations/20250101000020_senti_control_center.sql` with zero Rust references.

Add a `MemoryPort` to `agents/base` (same ports pattern). Read-on-hydrate (inject a `[What I remember about you]` prompt block), write-on-completion. Enforce `read_scopes`/`write_scopes` — an agent must not read another department's namespace. Honor `retention_days` via a sweep (`compliance::trigger_retention_sweep` already exists — extend it).

**Acceptance:** a preference stated in invocation 1 is present in invocation 2's system prompt; a cross-namespace read is denied by test; the retention sweep deletes expired rows.

### W12. Build the action-tool tier
**Audit ref:** §3.8 · **Effort:** ongoing · **REQUIRES W5 + W6**

**Of 140 tools, exactly one changes external state** (`payments.mpesa_stk_push`). Everything else is `ReadOnly` / `CreatesFile` / `WritesMemory`. There is no file-a-return, post-a-journal, pay-a-bill, send-an-invoice. **This is what "acts" actually means, and it is the one item in this document that is genuinely unbuilt rather than merely unwired.**

Add capabilities `can_act` / `can_transact` / `can_approve` — the current vocabulary (`can_reason`, `can_use_tools`, `can_store_memory`, identical on all 404) has no notion of action. Then build `SideEffect::External` tools in priority order: KRA iTax filing · journal posting · invoice dispatch · SASRA submission · bill payment.

**Every one must:** be gated by W5, logged by W6, require an explicit tier above `Any`, and be bound to the *minimum* set of agents (see W7 for what happens otherwise).

### W13. Build the router
**Audit ref:** §3.10 · **Effort:** 3–4 days

`RegistryRouter` and `CapabilityMatcher` are exported from `agents/registry/src/lib.rs` and called by nothing. Today a caller must already know which of 404 keys is right. `studio_agents.trigger_keywords` is stored, previewed by `test_agent`, and **consumed by no router — so every tenant-created studio agent is unreachable.**

`POST /api/v2/agents/route` → `{ input }` → ranked candidates. Include studio agents for the calling tenant.

**Acceptance:** "how much VAT do I owe" routes to `tax.vat` above 10 other tax agents; a studio agent whose keyword matches is reachable end-to-end.

### W14. Let agents run on a schedule
**Audit ref:** §3.9 · **Effort:** 3–4 days · **Requires W5, W6**

No scheduler, cron, event, or webhook path invokes an agent — `scheduled_goals`, `workflows/schedules`, and `admin/scheduled-jobs` all exist and none reference `AGENT_REGISTRY` or `AgentHydrator`. An agent cannot wake on the VAT deadline or notice a PAR breach.

Extend the existing `workflows/schedules` Recurrence loop to target an agent key or chain key. Scheduled runs are unattended — so a scheduled agent that hits W5's approval gate must queue, notify, and **never auto-approve**.

---

## PHASE 4 — Hygiene (parallelizable)

### W15. CI guards
**Effort:** 1 day. Add `scripts/validate_agents.py`, fail the build on:
1. A `tool_key` not in `TOOL_REGISTRY` *(currently clean at 404/404 — lock it in)*
2. A `skills` entry with no registry *(currently failing on all 404 — see W4)*
3. A `system_prompt_ref` whose file doesn't exist *(currently 363/404)* — warn, don't fail, until W18
4. A prompt referencing a tool the agent doesn't bind *(currently 2 — fixed by W7)*
5. A `collaborators`/`supervisor` entry naming an unknown agent key
6. **Two agents in the same department sharing an identical tool set** — the guard that would have caught §3.12 on day one
7. A tool registered but bound by no agent *(currently 59)* — warn

### W4. Resolve or delete the `skills` field
**Audit ref:** §3.15 · **Effort:** 1 day (delete) or 1 week (build)

All 404 declare `skills = [...]`; `definition.rs:81` documents it as `// keys into shared/skills registry`; **no skill registry exists anywhere in Rust.** `agents/skills/` is 18 `_folded.py`/`_gap.py` files.

**Recommendation: delete the field.** Skills are indistinguishable from tools in the current design (every agent's `skills` entry is just `<department>.<name>`), so a registry would duplicate `TOOL_REGISTRY`. Deleting removes a dangling reference on all 404 agents. If you'd rather build it, it needs a real distinction from tools first — and that's a design decision, not a coding task.

### W16. Behavioral test harness
**Audit ref:** §3.13 · **Effort:** 1 week

Today: 5 tests in `agents/base`, 43 in `agents/registry`, **0 end-to-end, 0 behavioral.** All 48 cover mechanism, not behavior. Nothing could tell you whether `tax.vat` computes Kenyan VAT correctly.

Build `tests/agents/` with per-agent golden cases: `{ input, expected_tools_called, must_refuse, assertions }` against a recorded/stubbed LLM. Start with the 41 prompt-authored agents. Include the refusal cases their prompts already promise (e.g. `banking_account_management` must decline KYC-evasion requests) — **that is the only existing written statement of what these agents must not do.**

### W17. Delete or differentiate the 7 unused templates
**Audit ref:** §3.1 · After W10. Any template W10 didn't give distinct behavior to gets collapsed into `SpecialistAgentTemplate`. Stop shipping a hierarchy that doesn't exist.

### W18. Hand-author the next ~60 prompts
**Audit ref:** §3.12. 363 of 404 run on synthesized prompts. The 41 existing ones prove the pattern (Kenya regulatory facts, per-tool guidance, scope boundaries, refusal rules). Biggest un-prompted clusters: `markets` (22), `erp` (13), `personal_finance` (12).

### W19. Author the first `.override.toml`
**Audit ref:** §3.18. `OVERRIDE_LAYER_DESIGN.md`, `OverrideLoader`, narrowing-only validation, and 43 tests all exist. **Zero override files authored.** Write one real per-tenant override end-to-end to prove the path works before a customer needs it.

### W20. Decide the fate of System B
**Audit ref:** §2, §3.17. `agents/runtime` (36 exempted `unwrap()`s, zero `core/api` dependency), `swarms/` (all `_folded.rs`), `digital_workers/`, and the charter-scaffolded-but-empty `academy/`, `hiring/`, `retirement/`, `shared/`, `work_agents/` (0 definitions each). **Connect, replace, or delete — but stop carrying three parallel agent systems.** Note that `academy/` + `hiring/` are the charter's "agents that hire, train, and certify other agents" — i.e. the intended home for W16. Decide whether W16 lives there or in `tests/`.

---

## Summary table

| # | Item | Phase | Effort | Blocks | Audit ref |
|---|---|---|---|---|---|
| W7 | Unbind money tool from 8 agents | 1 | 30 min | — | §3.14 |
| W3 | Enforce `is_active` | 1 | 15 min | — | §3.16 |
| W21 | Enforce `tier_required` + `scopes` | 1 | 1–2 d | — | §3.19 |
| W1 | Wire `ToolSequencer` to a route | 1 | 1 d | — | §3.4 |
| W2 | Bounded ReAct loop | 1 | 2 d | W9, W10 | §3.3 |
| W22 | Observability + cost control | 1 | 2–3 d | ship with W2 | §3.20 |
| W5 | Enforce `requires_approval` | 1 | 2–3 d | **W12** | §3.6 |
| W6 | Audit-log invocations | 1 | 1 d | **W12** | §3.11 |
| W8 | Binding matrix (decision) | 2 | 3–5 d | W9 | §3.12 |
| W9 | Rebind the fleet | 2 | 1–2 wk | W10 | §3.12 |
| W23 | Inject real ports into swarm loaders | 2 | 2–3 d | W10 | §3.21/3.23 |
| W24 | Mount mission-dispatch API | 2 | 2–3 d | — | §3.21 |
| W10 | **Wire** existing orchestrators | 2 | 1 wk | W17 | §3.1/3.2/3.17/3.22 |
| W11 | Wire agent memory | 3 | 3–4 d | — | §3.5 |
| W12 | Action-tool tier | 3 | ongoing | — | §3.8 |
| W13 | Router | 3 | 3–4 d | — | §3.10 |
| W14 | Scheduled agents | 3 | 3–4 d | — | §3.9 |
| W15 | CI guards | 4 | 1 d | — | §3.12 |
| W4 | Resolve/delete `skills` | 4 | 1 d | — | §3.15 |
| W16 | Behavioral test harness | 4 | 1 wk | — | §3.13 |
| W17 | Collapse unused templates | 4 | 1 d | — | §3.1 |
| W18 | ~60 hand-authored prompts | 4 | 2 wk | — | §3.12 |
| W19 | First `.override.toml` | 4 | 1 d | — | §3.18 |
| W20 | Decide System B's fate | 4 | — | — | §3.17 |

**Phase 1 is ~1.5 weeks and is where "acts" starts.** (Phase 2 grew: W23/W24 were added after the swarm audit — see §3.21–§3.24.)

 W7 + W3 are under an hour combined; W21 takes it to ~2 days and closes the privilege-escalation surface. Start there.

---

## Coverage map — every audit finding to a work item

Verified one-to-one. If a finding has no W-item, the spec is incomplete; there are none.

| Audit finding | Work item(s) |
|---|---|
| §3.1 All 404 `Specialist`; 7 templates dead | W10, W17 |
| §3.2 Zero collaborators / supervisors | W9, W10 |
| §3.3 One-tool-call cap | W2 |
| §3.4 `ToolSequencer` unreachable | W1 |
| §3.5 Memory declared, never read/written | W11 |
| §3.6 `requires_approval` never enforced | W5 |
| §3.7 59 orphaned tools | W8, W9 |
| §3.8 Only 1 of 140 tools acts | W12 |
| §3.9 No scheduled/autonomous invocation | W14 |
| §3.10 No router; studio agents unreachable | W13 |
| §3.11 No audit trail | W6 |
| §3.12 Per-department bindings (52 toolsets / 404) | W8, W9, W15 (guard 6), W18 |
| §3.13 Zero behavioral tests | W16 |
| §3.14 Ten agents can move money | **W7** |
| §3.15 `skills` dangling on all 404 | W4 |
| §3.16 `is_active` never enforced | **W3** |
| §3.17 Charter layer scaffolded, never written | W10, W20 |
| §3.18 Override layer built, unused | W19 |
| §3.19 No authorization on the invoke path | **W21** |
| §3.20 No observability or cost control | **W22** |
| §3.21 Swarms boot 207 no-op agents; API unmounted | **W23**, **W24** |
| §3.22 Orchestrators already exist in `swarms/` | **W10** (rewritten) |
| §3.23 Dependency direction forces the no-ops | **W23** |
| §3.24 Four parallel agent systems | W20, W23, W24 |

**The recurring pattern, for the record.** Eight subsystems in this repo are built well and connected to nothing. That is the fleet's actual disease, and most of Phase 1 is treating it:

| Built | Callers | Fixed by |
|---|---|---|
| `ToolSequencer` — multi-step engine | 0 | W1 |
| `SecurityEngine::authorize_call` — in `AppState` | 0 | W21 |
| `PermissionResolver` — fail-closed, tested | 0 | W5, W21 |
| Override layer — design doc, loader, 43 tests | 0 files | W19 |
| `personal_agent_memory` table | 0 | W11 |
| `RegistryRouter` / `CapabilityMatcher` | 0 | W13 |
| `studio_agents.trigger_keywords` | 0 | W13 |
| `agents/executive`, `academy`, `hiring` — charter-planned | 0 defs | W10, W20 |
| **`swarms/` — 10,420 LOC, 9 crates, boots every startup** | **log line only** | **W23, W24** |
| `routes_agents.rs` — 7-route mission API | not mounted | W24 |

**One relief worth noting:** no frontend hardcodes agent keys or invoke calls (checked across `apps/`, `ui/`, `senti_control_centre/`). W9's rebinding cannot break a UI.

---

## What this spec deliberately does not contain

- **Per-agent rows for all 404.** W8 *is* that work, and it requires domain judgment per agent (what should `markets.position_sizing` actually do?) that shouldn't be guessed in a spec. W8 defines the method, the four verdicts, the priority order, and the acceptance bar.
- **Team/platform agent specs (207 agents).** Deferred by W8's scope order — no evidence they are invoked at all. Resolve with W20 first.
- **New tool implementations.** W12 lists priorities; each external-effect tool needs its own integration spec (KRA iTax, SASRA submission APIs) with the provider's contract in hand.
