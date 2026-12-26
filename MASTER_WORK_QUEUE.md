# Senti v2 — Master Work Queue

One file for all outstanding work. Replaces reading five separate docs to find out
what is left. **Last reconciled: 2026-09-21.** Status here was checked against the
code, not copied from the source docs (which had no status of their own).

**Status key:** `DONE` verified · `PARTIAL` some of it landed · `OPEN` not started ·
`DECISION` blocked on the owner, not on engineering · `UNVERIFIED` claimed, not yet checked

**How to add work:** append to the **INTAKE** section at the bottom (source + one line).
Triage moves it into a stream with an ID. Do not create new side files.

---

## Status refresh 2026-12-11

Rows W7, W10, W12, W18, W24, A-06, A-10, A-28, A-30, A-33, A-04c and P0-3 were updated from the merged work: PR #30 (the 7-task batch), #33 (SLSA provenance uses the registry digest), #34 (W7), #35 (orjson removed; per-service CI cache; Maven 429 retry), #36 (deploy.yml on main), #37 (W21 internal route + `access_denied` audit, migration 126). `main` is green.

## Decisions 2026-12-10 (owner)

- **L-1 model strategy: Senti builds its own LLM, `senti-shujaa`.** No hosted model and no off-the-shelf model as the product answer. Practical route: fine-tune an open-weight base into Shujaa (training from scratch is out of reach on the data and compute available). Order stays gated: L-2 real data (A-57: the current synthetic set must not be trained on as is) and L-3 eval harness before the L-4 SFT run. L-7 holds: Shujaa narrates FEE/reasoning-engine results and never invents numbers.
- **R-5 Agent Challenge Loop (`A`) contract: advisory, refuse on conflict.** Specialist agents run in parallel over the frozen Σ; claims are merged in fixed agent-name order (never completion order) and written to a versioned claim log before `M`/`V` read them, so a replay reuses recorded claims. Agents never change `D`'s number. A high-confidence claim that contradicts `D` turns the result into `Refused(reason, ρ)` instead of an answer.
- **W21:** the 207 internal agents get a separate internal-only route that needs a service identity; customers cannot reach it. To build.
- **W7:** M-Pesa integration agent re-bound to `payments.mpesa_stk_push` + `payments.mpesa_status` (approval-held); ghost key fixed. PR #34.
- **RLS in production:** staging first, then production. Blocked: there is no hosted environment (no cluster, no Argo CD, no secrets, `api.staging.senti.ai` does not resolve).
- **Hosting:** no staging or production environment for now (owner). Images are still published to ghcr.io on every merge to main.
- **deploy.yml:** follows `main` (it listened for `master`, which does not exist) and runs: each green push run on main commits a staging tag bump. PR #36.

## Decisions 2026-12-07 (owner)

- **L-1 model strategy:** decide later. No model is wired in; agent runs stay on the test worker meanwhile. **Superseded 2026-12-10, see below.**
- **A-31 VAT default:** VAT-EXCLUSIVE by default in both engines (1,000 -> 160 VAT); inclusive only via an explicit flag. Python default to be changed to match Rust.
- **Rust `gift_tax` / `inheritance_tax` / `carbon_tax_emission`:** keep registered (owner's call; the Python copies stay disabled).
- **CI:** leave for now (GitHub billing lock on ipswyworld/Senti-AI); keep verifying locally.
- **A-56c PAYE base:** deduct NSSF + SHIF + Affordable Housing Levy before PAYE bands in both engines; flag for confirmation against KRA's current PAYE guide.
- **A-56f/d WHT and ToT:** resident rent WHT 10%; ToT 3% only for turnover KES 1M-25M, both engines; flag for confirmation against the Finance Act.
- **O-10 pricing:** defer outcome fees; subscription pricing plus a quarterly outcome report; outcome fees later only for discrete auditable findings.
- **Order of work:** (1) 38 proxy route-permission gaps, (2) F-3 fee tests + A-30 engine merge + the tax fixes above, (3) A-45 screens, (4) W24/W10/W12, (5) A-06 vault, W18 prompts, A-28 runbook.

## Progress 2026-12-07 (after the owner decisions above)

- **Step 1, done (26ad5aff):** the 38 PROXY_NO_IDENTITY routes (fee calculators, currency, markets, sanitizer) now forward the verified caller only (`bind_caller`); 7 unrouted proxies removed. Route-auth baseline 61 -> 23.
- **PhD testbed, Phase A, done (7879a9d3, 51782223, 948275cb):** statutory rules versioned by date with sources and an `unverified` list per pack; Kenya 6 versions (ToT 3% -> 1.5% on 2024-03-19 per KRA; SHIF from 2024-10-01; SHIF + housing levy deductible from 2024-12-27; NSSF Years 2-4), Uganda 2, Tanzania 1; one source for Rust and Python; NO_RULE instead of falling back. Rust PAYE no longer taxes gross pay. **Corrections to the decisions above, from KRA's own documents:** ToT is 1.5% from 19 Mar 2024 (3% only 1 Jul 2023 - 18 Mar 2024); residential rent is 7.5% (MRI, from 1 Jan 2024), 10% is commercial rent. SMS channel adapter; docs/architecture/FORMULA_ENGINES.md.
- **PhD testbed, Phase B, done (6dadd8f4):** FHP E4 refusal codes + Clarify, E1 FactHandle, E5 validity binding (STALE_RULE / NO_RULE / OUT_OF_SCOPE), E6 EN/SW renderer under SMS 160 / USSD 182, E7 replay records. E2 and proofs out of scope.
- **Next in the agreed order:** F-3 fee tests + A-30 engine merge, then A-45 screens, W24/W10/W12, A-06, W18, A-28.

## P0 fixes from the system audit (2026-12-08; owner order D, C, B, A; A staged)

- **P0-D DONE (0a6427b0):** flaky fee integration test fixed (asserted the order of a shared global log); 8/8 runs pass.
- **P0-C DONE (e13a27ce):** POS stock, pharmacy stock and SACCO loan balances are single atomic, tenant-scoped UPDATEs (were read-then-write; the race test showed 37 of 40 concurrent deductions lost with the old pattern, 0 with the new). Credit limits: `available_credit` is never consumed today, so no double-spend path yet; add an atomic decrement when credit sales start using it.
- **P0-B DONE for the ledger (e7ace709):** `core/src/ledger.rs` and `core/src/fx.rs` use `rust_decimal`; double entry is exact to the cent; sub-cent, negative, two-sided lines refused. **Still open:** about 46 f64 amount/balance/price fields elsewhere in `core/api/src`, and the Python business engine sends floats to the ledger (exact for 2-dp values, but should send strings).
- **Open items finished (2026-12-08):**
  - **P0-3 DONE (ca2d88b9):** money tools refused outside an approved agent action (executor backstop + no money tools in agent chains); STK push needs the cashier role.
  - **P0-5 DONE (8dd0cf02):** oauth2 5, clickhouse 0.13, tonic 0.12 / OpenTelemetry 0.24, prometheus 0.14, rustls/webpki patch bumps; `cargo audit` 0 vulnerabilities (cached DB), 3 informational warnings.
  - **P0-B ledger widgets DONE (8085b9a8):** widget postings and the cash count exact; the GL engine sends decimal strings. The other f64 amount fields in core/api are display/analytics or stored without arithmetic (left as is).
  - **P0-A STAGE 2 DONE in code (1a26a6c2 + next):** per-request tenant stamping on the app_user pool (task-local + before_acquire/after_release), owner pool for background work, sign-in-independent middlewares and service-account lookup; migrations 123 (app_user LOGIN) and 124 (grants, permissive/restrictive pairs, tenant_members scope). All suites pass with `DB_ENFORCE_RLS=1`. **To switch production on (operations):** `ALTER ROLE app_user PASSWORD '...'`; set `DATABASE_URL_APP` and `DB_ENFORCE_RLS=1` for control_plane; run the e2e suites against staging first. FORCE ROW LEVEL SECURITY is not needed while requests use app_user (a non-owner). Not covered by the suites yet: Control Centre staff screens that read across tenants (they run with the staff token's tenant; give them the owner pool if any come back empty).
- **P0-A STAGE 1 DONE (d92fbc0a):** unsafe session-level RlsConnection removed; `db::rls::begin_tenant_tx` (transaction-scoped); `AppState::pg_app` (app_user when `DATABASE_URL_APP` is set, else unchanged); `GET /api/v2/tenant/users` on it; migration 122 closes `service_accounts` and `flag_evaluations` to app_user; `tests/security/rls_isolation.py` proves isolation as app_user. **Stage 2 (explicit decision, not started):** set `DATABASE_URL_APP` (app_user login + password), `FORCE ROW LEVEL SECURITY` on tenant tables, move the remaining tenant-scoped handlers to `begin_tenant_tx`, keep service-account key lookup on the owner pool, then run e2e as app_user.
- **Still open from the original P0 list:** P0-3 (M-Pesa STK push bound to banking.payment/transfer with no approval gate), P0-5 (6 Rust CVEs: sqlx/tonic/oauth2/prometheus upgrades).

## Sources folded into this queue

| Code | Source file | What it is |
|---|---|---|
| **AUD** | `SENTI_V2_MULTI_PERSONA_AUDIT_2026-08-06.md` | Product/engineering audit, 19 parts, prose findings |
| **NEW** | `docs/architecture/new_additions.md` | 14-phase feature build plan |
| **FLT** | `AGENT_FLEET_AUDIT_2026-09-14.md` + `AGENT_FLEET_BUILD_SPEC.md` | 24 findings → W1–W24 (detail lives in the spec; do not duplicate it here) |
| **FML** | `FINANCE_ALGORITHM_CATALOG.md`, `FORMULA_INVENTORY_AND_FIXES.md`, `FORMULA_REFERENCE.md`, `ALGORITHM_RECOMMENDATIONS.md` | Formula stubs + algorithm catalog |
| **SRE** | `SENTI_REASONING_ENGINE.md` | Reasoning-engine design (mostly unimplemented) |
| **CD** | this session | Argo CD / GitOps deploy pipeline |
| **ONT** | "Ideas discussion" chat (no file) | Financial ontology, outcome pricing, plug-in harness |
| **PLAN** | `~/.claude/plans/nested-swimming-milner.md` | Older capability-gap plan (Phases 0–7), not yet triaged against the above |

---

## Scoreboard

| Stream | Done | Partial | Open / blocked | Notes |
|---|---|---|---|---|
| P0 live risks | 0 | 1 | 8 | All 9 are also tracked in a stream below |
| FLT (agent fleet, W1–W24) | 1 | 1 | 22 | 3 are owner decisions |
| AUD (product/eng audit) | 12 | 1 | ~33 | 1 unverified |
| NEW (features, 14 phases) | 2 items | 0 | 12 phases + 3 items | |
| FML (formulas) | 1 (F-1c, uncommitted) | 0 | 9 | F-1 is P0 |
| SRE (reasoning engine) | 2 (R-1, R-2, uncommitted) | 1 (R-3) | 8 | |
| CD (Argo CD) | 0 committed | 1 | 5 | Built, never run on a cluster |
| ONT (ontology/harness) | 0 | 0 | 11 | Spot-checked, no code |

Nothing below is committed except where marked. The formula fixes and the SRE code (`reasoning_engine/`, `formula_chain_planner/`) were built by a separate chat session and are **uncommitted**. See **Uncommitted work** at the end.

---

## P0 — Live risks (do before anything else)

These are exploitable or silently wrong today. Ordered by blast radius.

| ID | Item | Status | Source |
|---|---|---|---|
| **P0-1** | **No authorization on agent invoke path.** Any personal-tier user can call `team.cfo`, `team.ciso`, `team.superadmin` (207 internal agents). `SecurityEngine` and `PermissionResolver` exist and are never called. | **Customer-facing hole CLOSED.** `agents/registry` gained `caller_may_invoke` (hierarchy personal < business < institutional; staff reaches all; `internal` is staff-only; unknown values fail closed), with a full truth-table test (49 registry tests pass). Wired into `invoke_agent` **and** `get_agent_definition`, and all six `agent_ops` handlers are now staff-only. **Two more holes found while wiring, beyond the audit:** any customer could read any agent's definition, and every `agent_ops` handler took `_claims: Claims` (validated, never checked), so a customer could suspend `team.cfo`. New `AppError::Forbidden` = real 403. Verified in an isolated axum 0.7.9 crate with the real rule: 11 HTTP cases pass (personal AND institutional get 403 on `team.cfo`; staff 200; personal reaches `tax.vat`; business reaches personal agents; no token 401). `scripts/ci/check_agent_tiers.py` fails CI on an unrecognised tier. **Still open under W21:** the scope gate, tenant-override narrowing, and durable audit rows (W6); denials are only logged. `backend` itself is not compile-checked (needs Postgres) | FLT W21 |
| **P0-2** | **`inference_stub` is the default.** With `USE_ML_WORKERS` unset, `main.rs:257` serves the literal string "Stub narration" to users. Local `.env` masks this; the code does not. | DONE (uncompiled: needs Postgres for sqlx; rustfmt syntax OK): non-dev now panics at boot if USE_ML_WORKERS is not true | AUD R3/A1 |
| **P0-3** | **M-Pesa STK-push money tool bound to banking agents with no approval gate.** 8 of 10 unbound. `banking.payment` and `banking.transfer` still hold it (intended). Re-binding it to `integrations.m_pesa` was denied pending owner call. | DONE (2026-12-10, PR #34): money tool only on `banking.payment`, `banking.transfer` and (owner OK) `integrations.m_pesa`, every call approval-held | FLT W7 |
| **P0-4** | **CORS fails open** (`routes.rs:1063` `allow_origin(Any)`). Design is bearer-token-only so exposure is lower than the audit implied, but the default is wrong. | DONE (uncompiled: needs Postgres for sqlx; rustfmt syntax OK): non-dev with no CORS_ALLOWED_ORIGINS now denies all origins; no test yet | AUD I5 |
| **P0-5** | **Rust CVEs:** `rsa 0.9.10` (Marvin, no fix), `rustls-webpki 0.101.7`, `sqlx 0.7.4`, `quinn-proto`, `protobuf`. Confirmed still pinned. | DONE (2026-12-23 check): sqlx 0.8.6, oauth2 5, clickhouse 0.13, tonic 0.12, prometheus 0.14 / protobuf 3, h2 0.4, rustls-webpki 0.103 are all locked; the gate's cargo audit reports 0. Ignored in `.cargo/audit.toml`, each verified absent from every build graph: `rsa` (no upstream fix), `rkyv`, `libsqlite3-sys` | AUD N2 |
| **P0-6** | **Python CVEs:** `Jinja2 3.1.4`, `python-dotenv 1.0.0`, `weasyprint 62.3` confirmed stale. starlette pin not found in requirements (check transitive). | DONE for everything but torch: pinned-file advisories **27 -> 20, all torch**. Jinja2 3.1.6, python-dotenv 1.2.2, weasyprint 70.0 (API checked against the wheel; cannot render on this Windows box), fastapi 0.142.1 + starlette 1.3.1 (fixes starlette 0.37.2's 7 advisories), pydantic 2.12.5, uvicorn 0.38.0. Service-boot suite identical before/after (20 passed, 1 skipped); full pin sets resolve with pip's resolver. torch held (see A-04b) | AUD N1 |
| **P0-7** | **CI security gate is a no-op for JS.** `ci.yml:45` runs `cd frontend && npm audit … \|\| true`; `frontend/` does not exist. | **DONE.** The old gate could never fail: it scanned nonexistent paths and treated a scan error as a pass. Replaced by `scripts/security/ssdf/dependency_scan.py` (root Cargo.lock, pinned requirements, npm workspace lock; fails if a scanner cannot run; fails on any advisory not in the time-boxed `advisory_baseline.json`, expiry 2026-12-29). 5 scenarios tested: baseline passes, new advisory fails, expired entry fails, stale entry warns, missing scanner fails | AUD F4 |
| **P0-8** | **Money-path races:** 0 uses of `FOR UPDATE` in `core/api/src`, no optimistic-lock `version` columns. Credit-limit checks, approval transitions, POS stock can double-spend under concurrency. | DONE for the known paths (2026-12-11, see A-54); optimistic-lock `version` columns (A-24) still open | AUD O3/O4 |
| **P0-9** | **8 fake formula stubs return hardcoded constants** (`black_scholes_call` → `10.5` always, `macd`, `bollinger`, `rsi`, `implied_vol`, `altman_z`, `real_estate_irr`). Silent wrong numbers in a "no guessed numbers" product. **Verified still hardcoded** (`black_scholes_call` → `10.5`, `black_scholes_put` → `5.2`, `macd`, `bollinger`, `implied_vol` → `0.25`, `altman_z` echoes input, `real_estate_irr` → `0.12`). The correct math is already written in `FORMULA_INVENTORY_AND_FIXES.md`; it was never applied to source. | **DONE** (verified by 52 known-value tests + old-vs-new check; see F-1) | FML F-1 |

---

## Stream 1 — Agent fleet (FLT)

**Do not re-derive.** Full spec: `AGENT_FLEET_BUILD_SPEC.md` (files, signatures, DDL,
acceptance criteria). This table is only the status ledger. Read §0 of the spec (dependency
graph) before touching anything.

**Hard blocks:** W5+W6 before W12 · W23 before W10 and W24 · W2 before W9 and W10 ·
W8 before W9 · W2 ships with W22.

| ID | Item | Status | Notes |
|---|---|---|---|
| W7 | Unbind money tool from 8 banking agents | DONE (PR #34, 2026-12-10): `integrations.m_pesa` bound to `payments.mpesa_stk_push` + `payments.mpesa_status` with `can_transact`; ghost key removed from its prompt; `w8_bindings.py` MONEY_AGENTS updated | 8 unbound, verified 2 left. Re-bind to `m_pesa` + ghost tool key `mpesa_stk_push_status`→`mpesa_status` awaiting owner OK |
| W3 | Enforce `is_active` on invoke | DONE* | `agent_invocation.rs:175`. *`cargo check -p backend` could not verify it: sqlx compile-time query checks need a live Postgres (127.0.0.1:54321, Docker Desktop not running) and there is no `.sqlx/` offline cache. No errors point at `agent_invocation.rs`. Unconfirmed; re-run with the DB up. No test written yet |
| W21 | Tier + scope gate on invoke | BUILT 2026-12-11; compiled and tested in CI only (owner: no local build, low disk). Override narrowing still open | = **P0-1**. Owner decision 2026-12-10: separate internal route. `POST /internal/v2/agents/:key/invoke` (behind mTLS like all `/internal/*`) takes a service-account key (`X-Service-Account-Key`) holding `agents:invoke_internal` + `agent_scope:<s>` per declared scope (`agent_scope:*` = all); internal agents only. Public invoke, missions and schedules refuse internal agents for everyone, staff included. Every refusal (tier, internal-on-public, service scope) writes an `access_denied` row to `agent_run_audit` (migration 126, with rollback). Provision accounts via the existing service-account admin API |
| W1 | Wire `ToolSequencer` to a route | DONE (ba60c4a2): the executor now runs `agent.*` chains through the sequencer (DB pool threaded through). `agent.tax_filing` really runs its 3 Rust fee steps, then stops cleanly at the first Python-worker step; every production chain ends in a worker step, so a full run needs workers | Engine exists, 0 callers, 8 `agent.*` chain tools hard-fail |
| W2 | Bounded ReAct loop | DONE (375431c3): bounded ReAct loop, default 5 tool calls, tool results folded back each step | Engine capped at 1 tool call/turn |
| W22 | Observability + token/cost budget | DONE core (375431c3, b3b7c61b): token budget checked BEFORE every model call, per-tenant/per-user daily cap (`agent_usage_daily`, 429 before any model call), steps/llm_calls/est_tokens/duration/run_id reported. **Alerts DONE (2026-12-18):** `senti_agent_*` Prometheus metrics (runs by outcome incl. budget refusals, steps, est. tokens, access denials by reason, governance write failures) and 6 rules in `infrastructure/prometheus/rules/senti_agent_alerts.yml` (audit writes failing pages). Dashboards not built. Token counts are chars/4 estimates, not a tokenizer | Ship with W2 |
| W5 | Enforce `requires_approval` | DONE (375431c3, b3b7c61b): per-tool gate. Money-moving tools are ALWAYS held (202 + approval request); agent-level `requires_approval` holds every tool; the approved action runs once via `POST /api/v2/agents/approvals/:id/execute` (atomic claim, requester-only, agent/binding/tier re-checked). Tenant-less callers cannot get an approval at all (fail closed) | Blocks W12 |
| W6 | Audit-log every invocation | DONE (b3b7c61b): `agent_run_audit` row per step, written BEFORE a tool runs; if the write fails the tool does not run. 12 tests against real Postgres | Blocks W12 |
| W8 | Per-agent binding matrix (404 agents) | DONE 2026-12-23: `scripts/agents/binding_matrix.py` + `agents/registry/binding_rules.toml`; review page `docs/agents/BINDING_MATRIX.md` (404 agents, 54 families, 28 would change, all additions; no money tool removed) | Owner (2026-12-05): bind by rule per domain (each agent family gets a fixed tool set; money tools always approval-held); I generate the matrix, owner reviews one page. Unblocks W9 |
| W9 | Rebind the fleet | READY: `binding_matrix.py --apply` once the owner has reviewed the matrix | After W2 + W8 |
| W23 | Real ports into swarm loaders | DONE 2026-12-23: team/platform swarms record definitions at boot and hydrate on first use (`get_or_hydrate`) | Owner (2026-12-05): stop booting the 207 resident no-op agents; hydrate a definition only when invoked or scheduled. Unblocks W24 and W10 |
| W24 | Mount mission-dispatch API | DONE (71271265, merged in #30): `/api/v2/missions` dispatch, status, cancel, list (migration 125) | After W23 |
| W10 | Wire existing orchestrators | DONE (71271265, merged in #30): missions run through `swarms/control_plane` coordinator + mission_dispatcher. Resume/crash recovery not built | Read `swarms/control_plane` first; do not rebuild |
| W11 | Wire agent memory | DONE (5236b8a7 + this commit): migration 117 `agent_memory`; the engine recalls facts into the system prompt as labelled notes and saves `REMEMBER:` lines (max 3 per run, hidden from the user); namespace and read/write scopes enforced by `MemoryBinding` (cross-namespace and undeclared-scope reads/writes denied by test); facts sanitised on write AND read so stored memory cannot inject a `TOOL_CALL:`; per-user/tenant store built per request; per-row retention from each agent's `retention_days` purged daily; capped at 200 facts per user+namespace; included in the data export and erased with the account. 10 engine + 8 Postgres tests. **Not exercised end to end over HTTP with a real model** (none exists); studio agents have no memory | |
| W12 | Action-tool tier | DONE (71271265, merged in #30): `core/src/tools/tiers.rs` read_only / calculation / action; action tools need `can_transact` and are always approval-held | **Blocked on W5 + W6** |
| W13 | Router | DONE (f5e7ee58 + this series): `POST /api/v2/agents/route` returns ranked, deterministic candidates the caller may invoke (hierarchical tier rule; internal agents never offered to customers), IDF-weighted so 'vat' beats 'tax'; on the real 404-agent catalog 'how much VAT do I owe' -> `tax.vat` first. **Tenant studio agents are now routable (keyword match) AND invocable** via `POST /api/v2/studio/agents/:id/invoke` through the same governed loop. Not exercised over HTTP end to end (compiled and unit-tested only); ranking quality is limited by boilerplate `purpose` text until W18 | |
| W14 | Scheduled agents | DONE (this commit): migration 118 `agent_schedules`; `POST/GET/DELETE /api/v2/agents/schedules`; a 60s loop runs due schedules through `run_platform_agent`, the SAME governed path as an interactive call (tier check, daily budget, bounded steps, approval gate, audit, memory). Unattended runs that reach an approval gate create the request and record `approval_pending`: they never approve themselves. Claim-first (one conditional UPDATE advances `next_run_at`): 30 racing pollers yield exactly one run, tested on Postgres. Max 20 active per user; shortest recurrence is daily. **Not built:** a notification when a run is held (it only waits in `approval_requests` and on the schedule row); missed occurrences are skipped, not replayed (at-most-once); no tenant-admin view of other users' schedules | |
| W15 | CI guards | PARTIAL: `binding_matrix.py --check` is ready to be a CI guard; adding CI steps needs the workflow scope | Parallel hygiene |
| W4 | Resolve/delete `skills` field | DONE 2026-12-23: `skills` removed (it repeated the agent key; the skills layer is empty); the skill index uses `department` | Parallel hygiene |
| W16 | Behavioral test harness | DONE (f1a3ac60): 22 data-driven scenarios in `agents/base/tests/behavior_cases/*.json` (chaining, governance, safety, budget), harness verified to fail on a wrong expectation. Add cases as JSON; no Rust needed | 0 behavioral tests exist today |
| W17 | Delete/differentiate 7 unused templates | DONE 2026-12-23: the 7 identical templates collapsed into Specialist; the enum is kept for compatibility | |
| W18 | Hand-author next ~60 prompts | DONE (29e281fa + 7baf539c, merged in #30): 60 more hand-authored prompts and their TOML purpose lines | |
| W19 | First `.override.toml` | DONE 2026-12-23: `agents/accounting/bookkeeping.override.toml` (tenant senti-demo), tested through the real loaders | |
| W20 | Decide fate of System B | DECIDED, IN PROGRESS | Owner (2026-12-05), after `docs/architecture/SYSTEM_B_SUMMARY.md`: retire most of it. Keep `swarms/missions` (planning uses it). DONE: `digital_workers/` removed. TODO (needs a compile): empty swarm folders, `_folded.rs` files, the `SentiAgentSystem` boot (= W23), the 12 unused staff routes in `agent_ops.rs`/`runtime_ops.rs`, unused `agents/runtime` surface; build W24/W10 on System A |

---

## Stream 2 — Product/engineering audit (AUD)

Findings the audit raised that are still open. Items the audit got **wrong** are listed
under Closed so they are not re-litigated.

### Security & platform
| ID | Item | Status |
|---|---|---|
| A-01 | Fence `inference_stub` for non-dev; never return "Stub narration" | DONE (uncompiled: needs Postgres for sqlx; rustfmt syntax OK) (= P0-2) |
| A-02 | CORS default → fail closed + hostile-origin test | DONE (uncompiled: needs Postgres for sqlx; rustfmt syntax OK) (= P0-4); hostile-origin test still to write |
| A-03 | Upgrade rustls-webpki, sqlx; decide on `rsa` (no fix) | DONE (= P0-5) |
| A-04 | Upgrade Jinja2 / python-dotenv / weasyprint; check starlette | DONE except torch (= P0-6) |
| A-03b | **PARTIAL: sqlx 0.7->0.8 and bigdecimal 0.4 DONE (ba0b7b26; RUSTSEC-2024-0363 cleared, workspace compiles against the real schema). Still open: oauth2, clickhouse, tonic, prometheus.** Original: Rust manifest upgrades, need a running Postgres to compile-check `backend`:** `sqlx` 0.7->0.8 (RUSTSEC-2024-0363); `oauth2` 4->5 (moves off reqwest 0.11 / rustls 0.21 / webpki 0.101); `clickhouse` 0.11->0.13+ and `tonic`/`tonic-build` 0.11->0.12 (drop hyper 0.14 / h2 0.3); `prometheus` 0.13->0.14 (protobuf 3). Docker Desktop did not start in this session; start it (or any Postgres with migrations) and run `cargo check -p backend` first | OPEN (blocked on a database) |
| A-04b | **torch 2.3.0 -> 2.11+ (20 advisories; 2.13.0 clears the last)** and re-test `sentence-transformers` and the GPU/CUDA image build together; also visually spot-check an invoice PDF from the docgen image on weasyprint 70 | OPEN (needs the ML/GPU image) |
| A-05 | Make `pip-audit` and `cargo-audit` blocking; add Dependabot | PARTIAL: the dependency gate now blocks on new advisories (see P0-7). **Dependabot added** (`.github/dependabot.yml`: actions, cargo, npm, three pip dirs; torch excluded until A-04b) |
| A-06 | Secrets: boot from vault, not `.env` (note: `.env` was never committed) | DONE (885d126c, merged in #30): `SECRETS_PROVIDER` = env / file / gcp / vault at boot (Rust and Python); redacting Debug on Config |
| A-07 | Triage 55 request-path `unwrap()`s | DONE (unwrap sweep 64910023; the workspace deny lint blocks new `unwrap()`) |
| A-08 | DAST (ZAP) against staging; permanent IDOR regression suite | PARTIAL: IDOR suite `tests/e2e/idor_regression.py` (6 record kinds, 25 cross-tenant attempts) and ZAP script/rules in `tests/dast/` written 2026-12-23; the CI job that runs them needs a token with the `workflow` scope |
| A-09 | Maker-checker / segregation-of-duties tests in code **2026-12-23:** `approval_refusal()` holds the three rules with unit tests; the approving UPDATE also requires `requested_by <> approver`. | DONE |

### CI/CD
| ID | Item | Status |
|---|---|---|
| A-10 | `deploy.yml` filled in | PARTIAL: `deploy.yml` follows `main` and bumps the staging overlay on every green push run (PR #36; first bump a7aed780). Nothing applies it: no cluster / Argo CD (C-2, C-3; owner 2026-12-10: no hosting for now) |
| A-11 | **DONE:** the 5 zero-byte workflow files (`backend-ci`, `frontend-ci`, `mobile-ci`, `docs`, `release`) were deleted; they implied CI coverage that did not exist. Real CI is `ci.yml`, `security-scan.yml`, `services-smoke.yml`, `deploy.yml`. `release.yml` returns with C-4 | DONE |
| A-12 | Fix JS scan path + remove `\|\| true` | DONE (= P0-7) |
| A-05b | **35 gated npm advisories in the baseline** (high/critical across vite, sharp, js-yaml, joi, postcss, nanoid, image-size, @xmldom/xmldom and others; 34 findings at the workspace root). Run `npm audit fix`, regression-test the 6 web apps and 2 mobile apps, then shrink the baseline | OPEN |
| A-04c | `orjson 3.10.3` and `datasets 2.19.0` in `models/senti_ml/training/requirements_training.txt` (never scanned before the new gate). Also `knowledge/ingestion/data_pipeline/requirements.txt` uses ranges, so it cannot be audited until pinned | PARTIAL: orjson removed (PR #35, PYSEC-2026-4403/4405 have no fixed release); `datasets==2.19.0` still to check |
| A-11b | `scripts/security/ssdf/security_gate.py`, run by the **production release job** in `ci.yml`, has stale paths: it builds `backend/Cargo.toml` (real crate: `core/api`) and type-checks `senti_ml/` (real: `models/senti_ml`). Its blocking `cargo build --release` with `-D warnings` cannot pass with 205 warnings, or without a database for sqlx. That job has probably never passed | DONE (641085f3: Rust compile step removed, mypy path fixed; the gate's secret and Rust dependency scans pass) |
| A-13 | **DONE:** all 23 `uses:` lines (12 distinct actions, incl. `trivy-action@master`, a moving branch inside the security gate) are pinned to commit SHAs with the ref kept as a comment. `dtolnay/rust-toolchain` reads its toolchain from its ref, so `toolchain: stable` was added explicitly. Diff verified to touch only `uses:` lines | DONE |
| A-14 | Backend coverage gate | PARTIAL: CI `coverage` job and ratchet written (e8c43c8b); **the floor is 0 until the first CI run records the real number. No coverage figure has been measured** |

### Frontend / mobile
| ID | Item | Status |
|---|---|---|
| A-15 | Frontend tests: 0 across all apps + Control Centre | PARTIAL: Vitest + Testing Library in all 7 web apps, **223 tests pass** (personal 66, business 28, institutional 29, developer_portal 21, marketplace 28, landing 8, control centre 43), every app builds, CI `frontend-tests` job (deploys depend on it). Fixed real bugs: business faked a session with a mock token on any login failure; marketplace sent no token for Personal users; control-centre wrong password reloaded the page; institutional sign-out did not revoke the session; developer_portal ignored server errors; landing EMI figure was wrong (23,779 vs 23,771). **Not covered:** most non-main screens (~55 lazy control-centre pages, chat/calculators/settings), no e2e |
| A-16 | Personal web tier: 29 `.jsx`, 0 TS → migrate to TypeScript | DONE pending CI (6885d009): 0 `.jsx` left, strict mode, 0 type errors. Written 2026-12-23, first compiled and tested by CI on its PR. |
| A-46 | **Found by the quality sweep, FIXED:** `models/senti_ml/tools/generators/excel_generator.py` (launched by `start_workers.py` as the "TIL Generator") started **seven fake services on every launch**, ports 8300 and 8302-8307 (8300 is the real fee engine's port), answering with fabricated results: `aml_status: "clear"`, `duplicates_detected: 0`, `stress_test_result: "compliant"`, `sasra_compliance: "satisfactory"`, an invented invoice extraction at `confidence: 0.99`, invented legal citations. Now OFF by default: they start only with `SENTI_ENABLE_MOCK_WORKERS=1` AND `APP_ENV` in development/testing, and every canned response carries `"_mock": true` (the one genuinely real calculator path stays unlabelled). Also fixed the mutable default argument. 26 tests; verified the old code launched all seven with no flag. **Dev impact:** anyone relying on those mocks must now set the env var. **Follow-up answered: yes, the backend routes real tools to them; see A-47** | DONE |
| A-47 | **Exposed by A-46: about 37 registered tools have no real backend.** `core/src/tools/registry.rs` sends the Document (`doc.*`, 3), Banking (`bank.*`, 13), Insurance, Sacco (`sacco.*`, 10) and Audit (`audit.*`, 11) tool packs to `worker_port` 8303-8307, but Docker Compose publishes a real service only at 8302 (knowledge). Ports 8303-8307 have nothing listening. Those tools only ever "worked" because the mock workers answered with fabricated data (`aml_status: clear`, `compliant`, `satisfactory`). With the mocks now off they fail with connection errors, which is the honest behaviour. **Decide per pack: build the real worker, or mark the tools unavailable in the registry so chat and agents stop offering them.** Feeds the fleet binding matrix (W8/W9): any agent bound to these tools is bound to nothing. Also: do not demo institutional banking/AML/SASRA capabilities until these exist (also `admin.rs:123` lists port 8306 as "search", while the registry says Sacco). **Ratchet added:** `scripts/ci/check_tool_backends.py` fails CI on any NEW tool port with no compose service, and when a known-unbacked port gains one (so the list only shrinks); real today: 8301 ml_worker, 8302 knowledge_worker, 8317 bank_import | OPEN (high; debt now capped)
| A-48 | **DECISION:** `integrations/storage.rs` scans uploads with ClamAV but **fails open when clamd is unreachable** (logs a warning, accepts the file unscanned). This is a documented tradeoff (an outage should not stop every upload), and a detected infection is still rejected. For regulated institutional tenants you may want fail-closed; suggest an env switch (`MALWARE_SCAN_FAIL_MODE=closed`) defaulting to open in dev and closed for institutional | DECISION |
| A-49 | **Systemic authorization gap, found while fixing W21: 44 handlers took a `Claims` argument and never used it**, so any logged-in customer could call them (everything under `/api/v2/admin/*` was already middleware-gated; these lived elsewhere). Included: set ANY tenant's runtime quota, start backup/pipeline jobs, run SIEM correlation, replay another request's data, decide a KYC onboarding, read other users' zero-result searches. **26 operator routes now gated to staff** (`core/api/src/middleware/staff_routes.rs`, method + exact pattern; chosen because the handler ignores its token AND no frontend calls it AND it is an operator action). Matcher compiled and tested on its own (5 tests, both directions incl. the customer-facing neighbours that must stay open: data-sharing consent, runtime dispatch, onboarding documents/assess); `scripts/ci/check_staff_routes.py` fails CI if any entry matches no real route (verified against a typo). **Still ignoring their token, need a tenant-role or ownership decision, not "staff":** `DELETE /studio/agents/:id`; `DELETE /business-units/:id` and `.../members/:user_hash`, `GET .../members`; `POST /onboarding/:id/documents` (customer action; needs an ownership check); `DELETE /mcp/connections/:id`, `POST .../discover`; `GET /plugins/:id/history`, `/plugins/marketplace`; `GET /goals/:id/checkpoints` (per-user data); `POST /decisions/rank`; reference lists `GET /governance/jurisdiction-rules`, `/data-governance/defaults`, `/geography/countries*`; `POST /compose/:bundle_name` (staff console uses it). `backend` not compile-checked (needs Postgres) **2026-12-18 (owner: owner/admin writes, members read):** business units and members, studio agents, MCP connections/discovery/permissions, plugins and workspace config need admin or owner (`workspace_roles.rs`); reads, history and invoking stay open to members. The 22 routes left in the route-auth baseline are reference lists and pure calculations. | DONE |
| A-50 | **fee_engine container crash-looped on start; host tests could not see it.** `derivatives_options.py` imported `scipy.stats.norm` (the only third-party import in the calculator package) but the image installs only `requirements-fee.txt`; `fee_engine/main.py`'s fallback import hid the real `ModuleNotFoundError` behind "No module named 'formulas'". Fixed: stdlib `norm` (erf/exp), proven equal to scipy over 2,916 values (worst diff 4e-14). **Verified in the rebuilt container:** `/health` ok with 357 calculators, PAYE 100,000 -> 22,383.35, on the new pins (fastapi 0.142.1 / starlette 1.3.1 / pydantic 2.12.5 / uvicorn 0.38.0), which is the DB-4 runtime evidence for the fee image. Guard: `scripts/ci/check_fee_image_imports.py` walks the import closure from the entry points (44 modules) and fails on anything not stdlib, sibling or pinned; confirmed it fails on the old scipy version. In CI and `verify_all`. | DONE |
| A-51 | **CI's `cargo clippy --workspace --all-features` step cannot pass today.** First real run (`-p backend`): 1,156 errors. **1,147 are `clippy::panic` reported on the argument expressions inside `sqlx::query!` calls** (`t.tenant_id`, `plugin_id, tenant_id`), i.e. sqlx 0.7.4 macro-generated code, not written panics; none are in files edited this session. **FIXED (commit 76f1bb04): 5 real defects plus 2 latent panics found while there (multi-byte text slice in the document preview, short `user_hash` slice). Was: 9 real:** `unwrap()` at `api/handlers/ledger_widgets.rs:229` and `:560`, `api/handlers/branches.rs:252`; `api/handlers/documents.rs:34` loop never loops; `config.rs:40` `panic!` (intentional fail-closed on a missing production secret, needs a scoped `#[allow(clippy::panic)]` with that reason); generated `senti.v1.rs` proto code. Remaining: only the generated proto `unwrap` and the macro noise. Decision needed: either (a) upgrade sqlx to 0.8 (A-03b) and re-measure, hoping the macro noise goes, or (b) allow `clippy::panic` crate-wide, which also disables the gate for real panics. Recommend (a) then fix the 9. | DONE: sqlx 0.8 (ba0b7b26) removed all 1,143 macro panics; generated proto scoped (7296ddd4); `cargo clippy --workspace --all-features` is clean |
| A-52 | **Frontend production dependencies:** the six web apps went from 4-6 advisories each (3 high: postcss, nanoid, browserslist, plus react-router moderate) to none of high via `npm audit fix` (semver-compatible only). Root `package-lock.json` (npm workspace) updated; all 6 web apps still build. **Still open, all in the mobile app's build tooling and needing a MAJOR bump:** `react-native-bootsplash` 7.3.4 (pulls `@xmldom/xmldom`, `sharp`, `image-size`), plus 21 moderate in the Expo chain (`xcode`->`uuid`). Bumping needs a device build to verify; owner/mobile-session decision. `apps/mobile/business` has no `node_modules` so it was not audited. | PARTIAL |
| A-53 | **Team/JIT privilege escalation, found while auditing money-path races (P0-8).** The 7 `/api/v2/team/*` handlers (invite member, assign/revoke staff role, list roles, request/approve JIT access) took **no `Claims` at all**, so any logged-in customer could assign Senti staff roles or request a privileged role and approve it themselves (`approved_by` came from the request body, defeating the self-approval check). My A-49 sweep missed them because it looked for handlers that took `Claims` and ignored it. **Fixed (b528ccb2 + next commit):** all 7 routes staff-only (`staff_routes.rs`, 33 entries now, CI check passes); `approve_jit` uses the token's identity and claims the request with one atomic `UPDATE ... requester_id <> approver` so concurrent approvals cannot create two assignments; `invited_by` / `granted_by` / `revoked_by` / `requester_id` come from the token, not the body. Only the staff Control Centre calls these routes. Compiled against the real schema; not yet exercised over HTTP. | DONE |
| A-54 | **P0-8 race fixes with reproducible proof (`tests/concurrency/`)**: (1) single-use approval tokens: 30 concurrent callers, OLD pattern let 19 through, NEW exactly 1 in 20 runs (`maker_checker.rs`); (2) `approve_request` now a conditional UPDATE + audit row in one transaction, 409 if already actioned; (3) stock adjustment lost update: 25 concurrent +1 ended at 1-2, NOW exactly 25 (`FOR UPDATE`). **Checked and safe:** credit-sale `balance_owed` is one `UPDATE ... + x` statement (Postgres serialises it); no in-Rust credit-limit check exists (limit is proxied to another service). **Still open under P0-8:** `settlement` reconcile and KYC/watchlist/change-request status transitions have no `AND status = ...` guard (re-actioning overwrites the audit fields); optimistic-lock `version` columns (A-24). **2026-12-11:** settlement reconcile was already guarded (`AND status <> 'reconciled'`, 409). Added: KYC risk assessment moves only from pending_documents/under_review, with the assessment row in the same transaction (a decided or EDD-escalated customer can no longer be re-assessed back to under_review); watchlist resolve only from an open state, records the reviewer, 409 if resolved; change requests are a state machine in the UPDATE (pending->approved|rejected, approved->executed, executed->rolled_back, 409 otherwise); **payroll approval double-posted the GL journal** under concurrent approvals (proof `tests/concurrency/payroll_approval_race.py`: OLD 20 of 20 posted, NEW exactly 1 in 10 runs), now row-locked for the whole approval. Checked safe: M-Pesa/MoMo callbacks (`AND status = 'pending'`), A-45 invoice issue/payment (`FOR UPDATE`), SACCO repayment (one atomic UPDATE), payment-link completion (`FOR UPDATE` + idempotency). | DONE for the known paths; A-24 version columns open |
| A-55 | **Deploy pipeline defects found while building C-4/C-6 (not fixed):** (1) `ci.yml` never runs on `master` but `deploy.yml` only triggers from CI runs on `master`, so **auto-deploy can never fire**; (2) `deploy.yml` tags images with the full SHA while CI pushes `sha-<7 chars>` to `ghcr.io/.../senti/<svc>`, and `deploy.yml` bumps `gcr.io/senti-prod/*` (registry and some service names differ); (3) the release workflow needs `gh` permissions and a tagged commit on the default branch. All three must be reconciled before C-2/C-3 | FIXED in code, unrun | (1) `ci.yml` now runs on pushes/PRs to `master`; (2) `deploy.yml` maps each manifest image (`gcr.io/senti-prod/<name>`) to the image CI pushes (`ghcr.io/<owner>/senti/<image>:sha-<full sha>`), loop dry-run verified; `mpesa-service` and `search-service` have manifests but no CI build, so they are not bumped; (3) `release.yml` already has `contents: write` and fires on a `v*.*.*` tag: needs someone to push one. Not run on GitHub yet |
| A-56 | **KRA/tax rule findings (F-2c agent; reasoning from memory, NOT verified against the Finance Act/Gazette, so each needs a human check):** (a) six generic `base * rate` formulas with invented default rates in both `formula_registry.py` copies (`gift_tax`, `inheritance_tax`, `property_tax`, `luxury_tax`, `carbon_tax`, `turnover_tax_incentive`): Kenya is believed to have no such standalone taxes; **DECIDED + DONE: disabled (not registered; `UNVERIFIED_FORMULAS` in both registry copies; their reasoning-engine concepts removed); re-enable only after a Finance Act check. Rust `fee/formulas/taxation` still has `gift_tax`, `inheritance_tax`, `carbon_tax_emission` entries: same question, not yet reviewed**; (b) NSSF limits: 7,000/36,000 is the Feb-2024 phase, later phases believed higher (A-35, you chose 36,000/2,160 for now); (c) PAYE base: NSSF/SHIF/housing levy may have become deductible before applying bands (Tax Laws Amendment Act 2024); neither engine deducts them; (d) ToT: exact KES 1M/25M boundaries and the 3% vs 1% period; Rust ToT has no 1M-25M window; (e) VAT registration threshold boundary; (f) withholding tax resident rent 12% looks wrong (believed 10%); (g) dead code in `tools/formulas/registry.py` (`vat_kenya(amount, vat_inclusive)` passes a bool as the rate; `tot_kenya_2024` does not exist). **A-31 decision needed:** Rust `vat_kenya` treats the amount as VAT-EXCLUSIVE (1,000 -> 160) but Python defaults VAT-INCLUSIVE (1,160 -> 160), so the same input gives 185.60 vs 160 (Python gained an explicit `vat_inclusive` flag, default unchanged) | DECISION |
| A-57 | **LLM training data is far weaker than its size suggests (audit, `ai_lab/evaluations/DATASET_AUDIT.md`):** 92,794 train rows collapse to ~23.5K prompt skeletons (2,086 with names also masked) and ~1,381 answer skeletons (~209 effective templates); ~97.9% of rows are MinHash near-duplicates (Jaccard 0.8); **25.6% of eval answers appear verbatim in train and 99.5% of eval rows share prompt and answer skeleton with train, so the eval set measures little**; `<think>` is boilerplate in 99.9% of rows; only 31 rows (0.03%) are refusals; 6 Swahili prompts, 0 Sheng; **numeric correctness: 116 FEE mismatches in 19,477 checks** (ToT charged 3% below KES 1M in 97 of 680 template rows; payroll trace uses old 6k/18k NSSF limits and PAYE matches neither convention; 0 SHIF prompts). Do not spend GPU time training on it as is. Feeds L-2 | OPEN |
| A-58 | **Ontology ingestion gaps (O-1/O-2 agent):** (1) only the postgres superuser can use `kg_entities`/`kg_relationships` in this DB: `app_user` has a restrictive RLS policy but no permissive one and `senti_rls_bypass` has no table grant, so **a migration is needed if the Rust services connect as `app_user`**; (2) `kg_relationships` has no unique index, so relationship idempotency lives in code under a per-tenant advisory lock; (3) customers/suppliers are not matched across sources (a QuickBooks customer and the same customer from `canonical_customers` become two entities); (4) not implemented: account parent/child hierarchy, credit notes (rejected), staleness when a source row is deleted; (5) `pos_transactions`, `treasury_transactions`, `payment_link_transactions` not projected; (6) `bank_statement_lines` has no RLS at all | OPEN |
| A-59 | **Rust follow-ups for the catalog migrations (112-115), none done:** `list_business_templates` must filter on `status` or read `business_template_browse`; `apply_template` must use `resolve_business_template` / `resolved_template_widgets` for inherited widgets; `template_context_prefix` should use resolved terminology and hints; nothing calls `apply_layout_preset` or `widget_allowed`; `compose_workspace` walks inheritance itself and can switch to `resolve_workspace_template`; `installed_widgets.widget_key` has no FK to `widget_catalog` on purpose (synthesizer/older data use free-text keys); staff `*_widget` components are not in `widget_catalog`; agent TOML enrichment (item 1.5) not started | OPEN |
| A-60 | **Route-auth audit (`scripts/ci/check_route_auth.py`, now a CI ratchet; inventory in `docs/security/route_auth_inventory.md`):** 646 routes parsed, 137 staff-gated, 324 clean, **185 baseline violations** (2 anonymous, 28 no identity, 135 `proxy_*` pass-throughs with no identity, 20 unused identity; 111 are state-changing). There is **no per-route auth layer**: the RLS middleware only demands any valid JWT of any tier, so a handler with no extractor is reachable by any logged-in customer. **Most serious, triage first:** **FIXED (this commit series): `POST /api/v2/admin/dispatch` and `GET /api/v2/admin/nodes` were genuinely anonymous** (exempt from the staff gate and on the RLS anonymous list; dispatch queues commands for nodes); now staff-only, exemption list empty, issuer logged from the token; **FIXED: `POST /api/v2/momo/transfer` and `POST /api/v2/payments/b2c` (payouts out of the platform's own account to any phone number) took no identity at all and relied on idempotency keys only; now operator-only (no app calls them). They still lack a second-person approval, and they are M-Pesa/MoMo payout code paths: decision for you whether to keep them as is (staff-only), gate behind maker-checker, or delete them;** business-unit delete/remove handlers ignore their Claims. **Forged identity from the request body (5 sure):** `admin::create_announcement`, `admin::add_changelog_entry`, `request_data_sharing`, `reverse_journal`, plus `approve_jit` (fixed in A-53). 19 public-router routes (passkey login, OIDC, WhatsApp/Slack webhooks, WebSocket upgrades, telegram auth, `/metrics`) are not on the RLS anonymous list, so anonymous callers get 401: needs a human look. Limits: only `core/api` analysed (not `agents/registry`, `connectors/ai/mcp/client`, `swarms/control_plane`); "uses claims" does not prove correct authorization **2026-12-11 (PR: A-60 part 1):** checker now 22 known (14 no-identity, 8 unused), all global reference lists or pure calculations. Fixed: `GET /workspace/compose` read any user's roles/team via `?user_id=` (now self, staff may preview; incident overlay staff-only); forged actor from the body on announcements, changelog, data-sharing requests (now the signed-in caller) and ledger reversals (now names the service account); **two account takeovers**: passkey registration attached a passkey to an EXISTING account by phone number and returned its token (now owner-only), and Telegram login/register issued a token for any telegram_id (now Telegram's login signature, fails closed); **WhatsApp message webhook** acted on any claimed sender (now Meta `X-Hub-Signature-256`), verify token no longer matches when unset; Slack webhook now checks Slack's v0 signature. RLS no-JWT list: sign-in ceremonies, webhooks, WebSockets (`?token=`), pricing, and the service-account routes `/internal/ledger/*` and `/internal/v2/agents/*` (both were unreachable for services). Still behind a JWT on purpose: `/metrics`, `/internal/features/*` (no own check), Teams webhook (Bot Framework token validation not built). **2026-12-11 (A-60 part 2, owner decision: maker-checker):** MoMo transfer and M-Pesa B2C now need an approval token from a SECOND staff member, bound to the exact phone number and amount (and currency for MoMo); payout requests must name them. The maker-checker gate itself was hardened for every protected route: a token is now bound to its operation type, the caller's scope and (on `/:id` routes) the subject, all checked in the consuming UPDATE (before, any approved token unlocked any protected route). Personal-tier users no longer share the staff `platform` approval scope (they could approve or reject staff requests, including jurisdiction rule changes); staff-only operations need staff to submit and to approve. Proven against Postgres in `tests/concurrency/approval_race.py`. **2026-12-11 (A-60 part 3): Teams webhook** now requires a Microsoft Bot Framework token (RS256, keys from login.botframework.com cached 24h, iss api.botframework.com, aud = `TEAMS_APP_ID`, 5-min skew, serviceUrl claim = Activity serviceUrl, key endorsed for `msteams`) and is on the RLS no-JWT list. It previously replied to any serviceUrl a request named, sending `TEAMS_BOT_TOKEN` with it (credential exfiltration); its Activity fields also never parsed (snake_case vs Bot Framework camelCase). **2026-12-18 (A-60 part 4):** `/metrics` takes `Bearer METRICS_SCRAPE_TOKEN` (constant-time, fails closed, on the RLS no-JWT list); `/internal/features/*` takes a service account with `features:read` (was staff-gated, locking out `markets/feature_store_client.py`). | DONE |
| A-61 | **Frontend test dependencies:** `vitest` carries GHSA-82fw-gwwq-j7x9 (fixed only in vitest >= 4.1.11, which needs vite 6+; the apps are on vite 5). Dev-only, but the dependency gate will flag it: baseline it with an expiry or upgrade vite. Also seen by the frontend agent: developer_portal hero copy says "M-Pesa integration" and "M-Pesa STK Push" webhook events (check the copy matches the payment rails senti_v2 actually supports); business `store/useStore.js` holds fake notifications/user and is unused; marketplace hardcodes `userTier='business'`; marketplace search input has no label **2026-12-18 DONE:** all 7 web apps on vite 6.4.6, @vitejs/plugin-react 4.7.0, vitest 4.1.12 (clears GHSA-82fw-gwwq-j7x9 and the critical vite dev-server RCE GHSA-p4f5-76q4-ffq7). 270 tests pass, all 7 apps build. Gated node advisories 41 -> 22. The per-app lockfiles were stale (missing the test dependencies) and are regenerated. | DONE |
| A-62 | **Data export / erasure coverage (A-45 part):** the right-of-access export read only 2 of the 52 logical `user_hash` tables (chat, transactions, profile). **Export FIXED:** a curated allowlist of 40 content tables is now included (each read independently, 5,000-row cap flagged `truncated`), 7 tables are excluded with written reasons (credentials, secrets, ephemeral), and a database-backed test fails when any new `user_hash` table is in neither list (verified by adding a probe table). **Erasure NOT changed, needs a LEGAL decision:** `delete_my_account` touches 11 tables and deliberately retains financial records; about 35 other tables with the user's data (e.g. `tasks`, `reminders`, `documents`, `user_profiles`, `search_query_log`, `decision_records`, `market_*`, `audit_log`) are neither deleted nor anonymised. Decide per table: erase, anonymise, or retain with a stated legal basis | PARTIAL |
| A-63 | **AI Studio privilege holes (found building W13):** (1) `create_agent`/`update_agent` accepted ANY registered tool name, including internal `team.*` / `platform.*` tools and Institutional-tier tools, and the tool executor does not check tiers, so a tenant-authored agent could be handed tools above its caller's tier. **FIXED:** `studio_tool_problem` refuses internal namespaces and above-tier tools at create, update, and again at invoke (withheld tools are listed in the response); (2) studio CRUD files tenant-less callers under the literal tenant string `"personal"`, so **all personal-tier users share one studio namespace** (they can see and edit each other's agents). **Not fixed in CRUD (route and invoke fail closed for tenant-less callers);** needs a per-user key like `personal:<id>` as in the agent governance tables; (3) existing studio rows created before the fix may already hold above-tier tools: they are withheld at invoke, but should be audited **2026-12-23:** (2) closed earlier (studio refuses tenant-less callers); (3) a startup sweep strips internal/action/unknown tools from rows saved before the rule, logging each removal. | DONE |
| A-64 | **Double-run race in the workflow scheduler (found building W14):** `workflows::poll_and_run_due_workflow_schedules` selected due rows and ran them with no claim step, so with two API instances each started the same workflow for one occurrence. **FIXED:** claim-first conditional UPDATE (at-most-once per occurrence). The same pattern should be checked in `scheduled_goals::run_scheduler_loop` (not yet inspected) and the retention loop (idempotent deletes, so low risk) **2026-12-18:** checked: `scheduled_goals` and `agent_scheduler` also claim first; the other loops (drift, retention, cell health) are idempotent. | DONE |
| A-65 | **End-to-end verification over real HTTP (first time):** `tests/e2e/api_smoke.py` (31 checks) and `tests/e2e/agent_flow.py` (22 checks) run against the REAL backend binary + Postgres, with a scripted stand-in for the model (`tests/e2e/fake_llm_worker.py`; no real model exists). **All 53 pass.** They prove over HTTP what was previously compiled/unit-tested only: unauthenticated and customer calls to the formerly open node dispatch/list, team, JIT and payout routes are 401/403; the router ranks `tax.vat` first and never offers a customer an internal agent; an exhausted daily budget is 429 before any model call; studio agents are tier-checked, routable and invocable; schedules are owner-scoped; a multi-step run executes the REAL `fee.vat` tool, writes the full audit sequence and usage; memory is saved, hidden from the user, recalled next run, and invisible to other users; a money tool is held (202), the requester cannot approve their own request, another person can, and it executes at most once; an unbound/internal tool the model asks for is refused. **Finding:** with no model worker running, an invocation returns 500 `Runtime`; a 503 'AI model unavailable' would be more honest for clients (needs a new `AppError` variant). To run: start the backend (dev), `python tests/e2e/fake_llm_worker.py`, then the two scripts (not wired into CI: needs a running server, Redis and Postgres) | DONE |
| A-17 | **DONE.** 3 orphaned web `mockData.js` files deleted (969 lines, web apps still build); 2 mobile `mockData.ts` renamed to `staticContent.ts` (they hold types, `formatKES` and static copy; tsc error counts identical before/after: 66 and 223); `scripts/ci/no_mock_data.py` now fails CI on any mock-named source file or mock import under the frontends (tested: passes clean, fails on a file, fails on an import, ignores a comment) | DONE |
| A-18 | Personal `API_URL` defaults to `localhost:8000` (wrong port) | CLOSED, not a bug: backend default port is 8000 and all three web apps default to 8000. The audit saw a mismatch only because an unrelated local process was squatting on 8000 |
| A-19 | Business/Institutional web = single-file JS apps; decide build-out vs re-scope | DECISION |
| A-20 | Mobile: 0 tests, offline data strategy, crash telemetry | PARTIAL: Jest + RNTL in both apps. Personal: expenses typed offline are queued and synced (`offlineSync.ts`; the gateway takes an `Idempotency-Key`, so a resend cannot double-record), saved reads with their date, sign-in kept while offline, tokens in the Keychain. Both apps report crashes to `POST /api/v2/client-errors`, shown on the Control Centre Releases page. Written 2026-12-23, first compiled and tested by CI on its PR. **Open:** no device or emulator run; the queue and saved reads are not encrypted at rest; the business app has no offline reads or sale entry. |
| A-21 | Accessibility (axe) + visual-regression gates | PARTIAL: `tests/ui` has Playwright flows and axe checks (contrast included) for Landing, Personal (desktop and phone) and Business against a faked API, and screenshot tests tagged `@visual`. **Never run yet. Open:** the CI job (needs the `workflow` scope; YAML in `tests/ui/README.md`), the Linux screenshot baselines, Institutional, Marketplace, Developer Portal and the Control Centre. |
| A-22 | Consumer design language + real user research | PARTIAL: `docs/design/DESIGN_LANGUAGE.md` for the customer apps; colour tokens raised to 4.5:1 with `scripts/ci/check_contrast.py` to hold them (not in CI yet: `workflow` scope); `docs/ux/RESEARCH_PLAN.md`. **Open:** the research itself needs people and a budget; Business is navy on the web and indigo on mobile (brand decision). |

### Data / concurrency
| ID | Item | Status |
|---|---|---|
| A-23 | `teams` is a free-text column, not an entity | OPEN |
| A-24 | Optimistic locking (`version` + 409) on structured records **2026-12-18:** stale writes now return 409 (`AppError::from_write`), not 500; `expected_version` on workspace config and compliance case assign/close; the config GET no longer bumps the version on every read; cases gained state guards (no reopening by assignment, no second close). | DONE |
| A-25 | `FOR UPDATE` / SERIALIZABLE on money check-then-write paths | DONE (= P0-8: FOR UPDATE / conditional updates on the known money paths; proven under load by `tests/load/money_paths_load.py`) |
| A-26 | `balance_owed` in JSONB duplicating `gl_journal_lines` **2026-12-23:** migration 127 adds `gl_journal_lines.counterparty_entity_id` and view `customer_receivables` (security_invoker); credit sales and debt payments record the customer; the debt metric reads AR account 1040. The JSONB value is now only a display cache. | DONE |
| A-27 | Kafka topic bootstrap unreliable (`kafka-init` exits 1) | OPEN |
| A-28 | Restore drill + migration rollback runbook | DONE (8ca7e934, merged in #30): `scripts/ops/restore_drill.sh`, `scripts/db/test_migration_rollbacks.sh`, down scripts 119-124 and 126 (125 has none yet); runbooks in `docs/runbooks/` |
| A-29 | Concurrency load test **2026-12-23:** `tests/load/money_paths_load.py` (replay storm, sale and payment bursts, stock version race, p50/p95, no 5xx), over real HTTP. | DONE |

### Money engines
| ID | Item | Status |
|---|---|---|
| A-30 | Two parallel fee engines: only NSSF aligned, not collapsed | DONE for Kenya (0288ee13, merged in #30): every Kenya rate both engines use reads the shared rule packs; `tests/regression/ke_shared_rates_cross_engine_check.py`; the Python fallback follows the Rust algorithms. Rates still unverified (A-56) |
| A-31 | Rust `fee/` VAT/SHIF/ToT parity vs already-fixed Python | DONE (`tests/regression/kra_cross_engine_check.py` proves PAYE, VAT incl. the inclusive path, and ToT agree between the engines for every Kenya rule version) |
| A-32 | "SHA" vs "SHIF" naming across engines/UI **2026-12-23:** user-facing labels say SHIF (the levy; SHA is the authority); internal ids unchanged. Found with it: the intent router matched substrings ("total" -> ToT, "private" -> VAT, "shares" -> SHA); now whole-word matching everywhere. | DONE |
| A-33 | Broaden cross-engine equivalence test beyond NSSF | DONE with A-30: shared-rate cross-engine check covers PAYE, NSSF, SHIF, levy, ToT, VAT, WHT, stamp duty, CGT, corporate tax, DST |
| A-34 | `FEE_ENGINE_URL` hardcoded in `proxy.rs:15` → env | DONE (uncompiled: needs Postgres for sqlx; rustfmt syntax OK): all 6 downstream URLs in proxy.rs now read env vars, defaults unchanged |
| A-35 | NSSF tiers: confirm 7,000/36,000 against current Gazette notice | DECISION |

### AI platform
| ID | Item | Status |
|---|---|---|
| A-36 | Eval harness (numeric accuracy, refusal, hallucination) | PARTIAL: harness built (d98c4f24): 57 golden cases, deterministic scorers, `python -m ai_lab.evaluations.run`; **never run against a real model (none exists)** |
| A-37 | Model versioning stamped on every answer | PARTIAL: eval results stamp model id, timestamp and dataset hash (269f5ce8); stamping every production answer is not built |
| A-38 | Prompt-injection red-team suite in `brain/safety` **2026-12-23:** shared corpus `tests/safety/prompt_injection_cases.json` (30 attacks, 12 benign); the Rust guard normalises and matches 11 patterns plus a letters-only form; the Python guard gained a PROMPT_INJECTION category. The Python test needs a CI line (workflow scope). | DONE |
| A-39 | Scraper extraction bug (#163) before next corpus regen **2026-12-23:** fixed in `knowledge/ingestion/data_pipeline/pipeline/cleaner.py`: inline tags no longer split sentences (and short words are no longer dropped), bracketed legal citations survive, and PDF text is cleaned (line wraps joined, paragraphs kept) via `to_clean_text`, used by all 13 scrapers; regression tests in `tests/test_cleaner.py` | DONE |
| A-40 | Stub-narration reachability recheck now that timeouts are fixed | UNVERIFIED |

### Ops hygiene
| ID | Item | Status |
|---|---|---|
| A-41 | **CLOSED, audit finding was stale.** `infra/` was never a second infrastructure root: git tracks 0 files in it, and it held only empty directories that Docker creates when a bind-mount source is missing (`init.sql/` and `prometheus.yml/` were directories); its content was moved to `data/warehouse/` earlier (MIGRATION_LOG.md). Removed the empty local tree. `configs/` is already split into development, local, production, staging, testing. Verified all 9 current compose bind mounts point at existing host paths | DONE |
| A-42 | **DONE, not run end to end (Docker is down).** A compose *profile* cannot express "minimal" (unprofiled services always start), and `control_plane` depends on kafka, clamav and jaeger, so the fast path is `scripts/dev/minimal_stack.sh up`: postgres + redis + fee_engine in containers (closure verified self-contained from the resolved compose config), backend run natively. **Found while doing it: compose publishes Postgres on 5432 and Redis on 6379, but `.env` says 54321 and 6380**, so a native backend will not find the compose database until they agree; the script warns about it | DONE (unrun) |
| A-43 | 205 compiler warnings; sqlx future-incompat | PARTIAL: deprecated prometheus getters and an unused import fixed (2026-12-18). Main CI shows 144 backend + ~50 library warnings, almost all dead code (68 functions, 22 structs, 19 constants...); removing it needs a local build |
| A-44 | Live-run Control Centre to confirm 57 pages show real data | OPEN |
| A-45 | Business features: invoicing, WhatsApp/SMS receipts, KRA export, owner RBAC, data export/delete | **DONE except screens (2026-12-07): compiled, 89 backend tests + 28 Python tests pass, e2e agent_flow 22/22 and api_smoke 31/31, live RBAC check 8/8 (cashier refused void/KRA/self-promotion with 403, owner promote/remove works, last owner protected 409, removed member refused at once). Migrations 119-121 applied twice cleanly.** **Invoicing:** `models/senti_ml/business/invoice_engine.py` + migration 121 (`sales_invoices`, lines, payments, per-workspace-per-year counter): draft, issue (gap-free `INV-<year>-<6 digits>` allocated in the issuing transaction; posts DR 1040 / CR 4010 / CR 2020; provisions the chart of accounts on first use), payments by cash/M-Pesa/bank/card (DR 1010/1020/1030, CR 1040; duplicate references refused; partial and full), void with ledger reversal while unpaid, list, AR aging. **Receipts:** `receipt_engine.py` renders POS-sale, invoice-payment and invoice receipts (SMS kept to 150 chars for the dispatcher's 160 cut), normalises Kenyan mobiles, publishes to `senti.notifications`, logs every send in `receipt_deliveries` (a broker failure is recorded, never fails the sale). **KRA export:** `kra_export.py` builds the VAT registers for a month (registered buyers, unregistered buyers + POS per day, purchases from approved supplier invoices) as CSV plus an output/input/net summary. Column layout follows the iTax VAT3 sheets as known; check against the current iTax template before filing (same caveat as A-56). POS taxable value counts zero-rated items in mixed baskets (VAT is exact). **Owner RBAC:** `middleware/workspace_roles.rs` (40 rules: owner > admin > accountant > manager > cashier/member > viewer; `org_admin` = owner) enforced by `require_workspace_role.rs` from `tenant_members` per request; invite capped at the inviter's role and no longer overwrites an existing member's role; new `PATCH /api/v2/tenant/users/:hash/role` and `DELETE /api/v2/tenant/users/:hash` with last-owner protection. `check_staff_routes.py` now also fails on a role rule that matches no route (it caught one). **Also fixed:** the GL engine never sent the `X-Service-Account-Key` the ledger requires, so every POS/payroll/treasury ledger post was refused (`LEDGER_SERVICE_ACCOUNT_KEY`); the gateway now sets `x-senti-user-id` so drafted/issued/paid-by cannot be spoofed. Tests: 28 Python (`models/senti_ml/tests/test_business_invoicing.py`), 6 Rust role-policy tests (run standalone). Data export/delete: see A-62. Erasure of `created_by`/`recorded_by`: done (ERASE_ANONYMISE_COLUMNS in me.rs, with a DB test that the columns exist). Still to do: frontend screens; set LEDGER_SERVICE_ACCOUNT_KEY; check the KRA CSV columns against the current iTax template. | CODED |

### Closed — do not redo
- **DONE:** 6 dead microservices boot; boot-smoke CI; calculator VAT/SHIF/ToT fixes; net-pay orchestrator; 13-test `test_ke_tax.py` suite; **NSSF chat-vs-calculator divergence** (`de28d79b`); NSSF cross-engine check script.
- **Audit claim was wrong:** "M-Pesa absent" (it is real in `payments.rs`); "committed `.env` secrets" (never committed); "`StubPolicyStore` reachable" (dead code, 0 construction sites); CORS "oversight" (deliberate design, still worth tightening).

---

## Stream 3 — New features (NEW)

Source: `docs/architecture/new_additions.md`. Phases are sequential by design.

| Phase | Item | Status |
|---|---|---|
| 1.1 | Industry vocabulary column | DONE (`f757cefc`) |
| 1.2 | AI context profile per template | DONE (`f757cefc`) |
| 1.3 | Institutional template catalog | DONE (migration 113): `institutional_template_catalog`, 17 rows (15 selectable, 2 abstract bases), regulators CHECKed to CBK/SASRA/IRA/RBA/CMA; SQL only, no Rust reads it yet (see A-59) |
| 1.4 | Widget catalog table | DONE (migration 114): `widget_catalog` 64 rows (17 available, 47 planned, **the 47 have no renderers**), `template_widgets` mappings, `widget_allowed()`; SQL only (see A-59) |
| 1.5 | Richer agent purpose/responsibilities text | OPEN (overlaps FLT W18) |
| 2 | Template inheritance, states, layout presets | PARTIAL (migrations 112, 115): template inheritance with cycle/depth guard, draft/published/deprecated states, `resolve_*_template()` functions, 4 layout presets + `apply_layout_preset()`; **nothing in Rust calls them yet** (see A-59) |
| 3 | Live-ops / incident / capacity widgets | OPEN |
| 4 | More templates, institutional modules, marketplace | OPEN |
| 5 | Financial Intelligence division | PARTIAL (migration 132, `platform_ops.rs`): Control Centre page over fraud, compliance, KYC, watchlist and books findings across workspaces. Written 2026-12-23, first compiled and tested by CI on its PR. **Open:** the division's own models and agents. |
| 6 | Integration Connector Framework | PARTIAL (migration 132): connector status and history on a Control Centre page. Written 2026-12-23, first compiled and tested by CI on its PR. **Open:** new connectors (Teams, Telegram, WhatsApp and Slack are paused by the owner). |
| 7 | Data & AI division | PARTIAL (migration 132): data-quality and AI-quality pages (workers, tools, drift). Written 2026-12-23, first compiled and tested by CI on its PR. **Open:** the rest of the division. |
| 8 | Remaining team dashboards | PARTIAL (migrations 132, 133): releases, roadmap and support pages. Written 2026-12-23, first compiled and tested by CI on its PR. **Open:** the other team dashboards. |
| 9 | Enterprise Command Center | PARTIAL (migration 133): command centre pages in one navigation group. Written 2026-12-23, first compiled and tested by CI on its PR. **Open:** a single live overview. |
| 10 | Architecture topology view | DONE pending CI: service map page from `scripts/docs/build_topology.py`. It shows the declared services, not live health. Written 2026-12-23, first compiled and tested by CI on its PR. |
| 11 | Countercheck Engine ("Senti Guardian") | PARTIAL (2026-12-23, `core/api/src/countercheck/`, migration 128): parts 1-3 built. **Checkers:** financial (unbalanced journals, supplier invoices and expense claims entered twice), fraud (runs Sentinel, queues its open high/critical hits), compliance (stalled cases, active employees with no KRA PIN), policy (paid without the approval the record required, self-approved claims), history (expense account at 3x+ its median month), document (approved bills of KES 100k+ with no source document), data quality (totals/VAT that do not add up, future-dated journals, due before issue). **Issues Found queue:** `countercheck_findings` deduplicated by fingerprint, auto-resolved when no longer seen, never re-raised once dismissed; two one-click fixes (cancel the unpaid, unposted copy of a duplicate bill; reject a duplicate claim still under review); business web page `/issues` and widget `COUNTERCHECK_ISSUES`. **Conversational:** `POST /countercheck/assess` for salary changes and supplier payments (needs_confirmation + reasons). **Audit Agent:** 6-hourly sweep (`COUNTERCHECK_SWEEP_SECS`; Sentinel in the sweep only with `COUNTERCHECK_SWEEP_SENTINEL=1`). **Open:** agents do not call `/assess` before acting yet (no agent tool changes salaries or pays suppliers today); Compliance, Risk and Monitoring agents of part 4; a Control Centre (staff) view across tenants. |
| 12 | Document & Records Management + Knowledge Vault | PARTIAL (migration 130, `core/api/src/records/`): versions, check-out, approval, retention and legal hold, with the Business Records page. Written 2026-12-23, first compiled and tested by CI on its PR. Search covers stored file text. **Open:** e-signatures. |
| 13 | Trust Score & abuse prevention | PARTIAL (migration 129, `core/api/src/trust/`): account trust score, sign-up screening (honeypot, optional Turnstile, device and rate signals), daily AI allowance. Shadow by default: it records and does not block. Written 2026-12-23, first compiled and tested by CI on its PR. **Open:** turning enforcement on after reviewing the shadow results. |
| 14 | Real multi-agent orchestrator | OPEN (= FLT W23/W24/W10; treat as one work item, not two) |

---

## Stream 4 — Formulas (FML)

| ID | Item | Status |
|---|---|---|
| F-1 | The 8 fake stubs (`black_scholes_call/put`, `macd_indicator`, `bollinger_bands`, `relative_strength_index`, `implied_volatility`, `altman_z_score_manufacturing`, `real_estate_internal_rate_of_return`) now call real implementations. **Most already existed and were being shadowed by the stub** (`derivatives_options`, `advanced_quant`, `accounting_deep`); written new: implied vol (bisection), IRR (bracketed bisection), and MACD signal/histogram (`calc_macd` only returned the MACD line). Bad input now raises instead of returning a number. Both registry copies updated. Tests: `models/senti_ml/tests/test_market_formulas.py` | DONE (uncommitted until this commit) (= P0-9) |
| F-1b | **21 of the audit's 22 fakes and 6 of its 7 logic bugs are now fixed** (all 11 Markets stubs earlier; this pass: `vat_input_deduction`, `regulatory_solvency2_capital_requirement`, `extra_payment_calculator`, `islamic_qard_al_hasan`, `micro_poverty_probability_index`, `micro_social_performance_index`, `personal_snowball/avalanche_debt_payoff`, `personal_house_affordability`, `personal_credit_card_payoff_time`, `personal_investment_goal_calculator`, `personal_mortgage_payment_piti`, `fx_option_premium_black`; GDPR `min`->`max` was already fixed). Real logic lives in `tools/formulas/_registry_impls.py`, reached through thin `_via()` forwarders in both registry copies. Tests: `test_registry_fake_fixes.py` (64), checked against independent simulations. **Two left untouched on purpose (business rule undefined, see decisions 11-12):** `prepayment_penalty`, `islamic_hibah_gift`. **Assumptions to confirm:** rates are annual decimals and a value like 29.99 is rejected; `personal_house_affordability` assumes income and debt service are in the same period (annual); `micro_social_performance_index` assumes 0-100 indicator scores; `vat_input_deduction` apportions by taxable-supply ratio (Kenya VAT partial exemption; confirm with a tax reviewer); the PPI needs a country scorecard supplied by the caller (none exists in the repo) | DONE except 2 decisions |
| F-1c | **Fixed, uncommitted (peer's work):** GDPR fine `min`→`max` in both `formula_registry.py` copies (verified in diff); PE/VC `gp_catch_up` overstating GP payment (verified: `fee/formulas/pe_vc/mod.rs` +55 lines, 2 new tests present; test run not re-confirmed by me) | DONE (uncommitted) |
| F-2 | Confirm true formula count. Audit says ~598 tracked (332 Py + 266 Rust), "~484 correct"; both are estimates, never reconciled. Also 283 fake `_ext_N` placeholders outside the count | DONE 2026-12-23: measured by `scripts/formulas/formula_census.py` (`docs/formulas/FORMULA_CENSUS.md`): 1,259 Rust formulas, 1,259 distinct ids, all registered, 0 `_ext_N` placeholders, 0 duplicate ids; 27 of 57 formula files tested; 391 Python formula functions
| F-2b | **944 placeholders REMOVED (verified: 53,002 lines deleted, the fee suite still passes 35+6, registry-size and category floors hold).** Was bigger than the audit said: 944 placeholder formulas are registered in the live FEE engine (43% of its 2,203 registrations)**, not 283. Every one has the identical body `result = round_2(factor_a * K / factor_b)`, an "Extended Metric N" explanation and a step trace, so anything resolving e.g. `accounting_ext_1` gets a meaningless number. Verified all 944 share one compute shape, so none is real. Only `engine.rs` (944 registration lines) consumes them. Still to do: the 74 real, unregistered Rust formulas (agriculture, banking_risk, behavioral_finance) | DONE (the 74 were registered since; the census finds 0 unregistered)
| F-2c | Verify the 6 flagged Kenyan tax formulas against real KRA rules | DONE (2e7b6104, ef35220b, 9263a0ea): PAYE / SHIF / housing levy / ToT / NSSF verified against hand-derived values (52 tests); drift check vs the Rust rules JSON added. **Several rules are unverified and need a human check: see A-56** |
| F-2d | **Audit false positive, no fix needed:** the 9 treasury ids (`treasury_dso`, `treasury_lcr`, ...) and `quant_information_ratio` are prefixed on purpose. The plain names are already real formulas in accounting / structured_finance / banking_risk / asset_management, and the FEE registry is one global map whose `register()` already panics on a duplicate id. Verified: 0 duplicate ids engine-wide. Still open from the audit's list: simulation formulas with hardcoded RNG seeds | PARTIAL (mismatches closed; RNG seeds open) |
| F-2e | **Importing the repo-root `formula_registry.py` executes `verify.py` and `verify_integration.py` as a side effect** (its loader imports every `.py` in the repo root; those two fire HTTP requests at `localhost`). Hit by the chain planner and by any test that loads it. **DONE:** the loader now skips script-named files (`verify*`, `test_*`, `check_*`, `run_*`). Verified: import with sockets blocked succeeds, and the registry goes 332 -> 330 formulas because two functions from the verify scripts were being registered as formulas. | DONE |
| F-3 | Known-value tests for the 131K-LOC `fee/` library beyond Kenyan tax (only 26/105 files have tests) | PARTIAL: the two defects it found (cash-on-cash, LTV output) are fixed with tests; the census lists the 30 untested formula files | `fee/tests/known_values.rs`: 16 formulas across corporate finance (NPV, IRR, payback, PI), fixed income (bond pricing), lending (amortization row, LTV), capital markets, accounting, insurance pinned to independently worked textbook values; 12 tests pass. **Defects found:** `real_estate::CashOnCashReturn` computes gross rental yield (rent / property value), not cash-on-cash; `lending::LoanToValueRatio` returns its value in an `APROutput { apr_pct }`. Remaining: the other ~75 untested files |
| F-4 | Pick algorithm additions to scope from the catalog (data needs + plan) | DECISION |
| F-6 | **Found by the fee suite, pre-existing money bug, FIXED:** `investments_engine.rs` reported `portfolio_return_pct` and `portfolio_std_dev_pct` 100x too small (rounded the fraction to 2 dp without converting to a percent: a 10.4% return showed as 0.1, a 4.04% std dev as 0.04). The test that would have caught it, `test_investments_calculations`, had been failing. Sharpe/Sortino (unitless) and `wacc_pct` were already right. No other code consumed the fields | DONE |
| F-5 | **DONE, verified by `cargo test -p fee` (35 unit + 6 integration pass).** Rust `sha.rs` and the inline copy in `paye.rs` now apply `max(gross * 2.75%, sha_minimum)`, with `sha_minimum = 300` in `kenya/rules_2025.json` (new optional `#[serde(default)]` field, so other jurisdictions are unchanged). 2 new Rust tests. The cross-engine drift script now also checks SHIF and housing levy (passes). Naming left alone: `SHA` is a tool key (`fee.sha`), an intent pattern and the `/sha` WhatsApp command, so a rename is wide for a cosmetic gain | DONE |

---

## Stream 5 — Reasoning engine (SRE)

Design doc says "Not yet implemented." Operator status per the doc:

| ID | Operator | Status |
|---|---|---|
| R-1 | `M` Financial State: versioned, immutable, period-aware, `as_of()` traces backward. Plain dates; Chronos wiring deferred | DONE (built + run by peer; **untracked, uncommitted**) |
| R-2 | `D` Formula Chain Planner: hypergraph search, cost = −log(confidence), 51 plannable formulas (Tax/Loan only; 2 of 33 categories tagged). Hard-gates `vat_input_deduction`, `extra_payment_calculator`, `prepayment_penalty` | DONE for Tax/Loan (**untracked**) |
| R-2b | Extend planner tagging beyond Tax/Loan (31 categories left) | PARTIAL 2026-12-23: any category can be tagged (`build_full_metas(categories=...)`, `tag_all_categories()`), audited formulas never displaced. A category goes live (PLANNED_CATEGORIES) once its concepts are authored in concepts.json (R-9); still only Tax/Loan live
| R-2c | Planner residual: `Plan.total_cost` double-count fixed, but the search's internal OR-choice comparison still uses the inflated recursive sum (documented in a `planner.py` comment) | OPEN (known) |
| R-3 | `V` validation: temporal decay only (180-day half-life). No source-quality or contradiction dimension | PARTIAL |
| R-8 | `R = Answer(value, γ) \| Refused(reason, ρ)` result type in code. Today `D` returns only `Plan`/unresolved | DONE (59db5d2c): `Answer | Refused` with a `decide()` adapter over the planner (planner unchanged) |
| R-9 | Concept Registry (gloss + synonyms + cue words per concept). Prereq for `L`; concepts are bare strings in `FormulaMeta` today | DONE (a042f96d): Concept Registry (gloss, synonyms, cue words) seeded from every planner concept |
| R-10 | `L` via embedding similarity, closed vocabulary, no LLM. Reuse `brain/shujaa/ml_workers/embedding_worker.py` (MiniLM). Open question: a user-stated number that matches no concept, lean discard + fall back to `M`, **undecided** | PARTIAL (049e4760): the deterministic closed-vocabulary lexical `L` is built (no LLM, no network); a user-stated number matching no concept is discarded and REPORTED, never guessed (decision recorded in code). **Embedding similarity not built** |
| R-11 | Full Evidence Graph, tenant policy layering, Chronos wiring, Bayesian confidence-learning loop | OPEN (design-only) |
| R-4 | `L` — "fully specified, zero code" | PARTIAL (= R-10, see there) |
| R-5 | `A` — "undefined, no contract drafted". Contract must include parallel fan-out, deterministic merge, and reproducible claim recording (SRE doc v3) | BUILT 2026-12-11: `reasoning_engine/agent_challenge.py`. Parallel fan-out over a frozen `ChallengeInput`, merge in agent-name order, content-hashed append-only claim log written before adjudication, replay reads the log, high-confidence DISPUTE -> `Refused(CHALLENGED)`, value never changed, failing/hung agents recorded as ERROR claims. 15 tests. WIRED 2026-12-11 (live): llm_worker `/narrate` runs `achallenge` over every FEE result through `brain/shujaa/ml_workers/challenge_bridge.py` (specialists per formula, using the registry system prompts, structured JSON claims through the model backend). `AGENT_CHALLENGE=shadow` (default) logs only; `enforce` refuses on a confident dispute and the gateway (`core/src/brain/pipeline.rs`) withholds the figures, table and memory write; caveats become Info warnings; agent text is figure-free. OPEN: run shadow on real traffic, measure the dispute rate on correct figures, then switch to enforce |
| R-6 | Fact schema `(value, concept, time, source, provenance, confidence, status)`: the highest-leverage next step, blocks `L` | DONE (1a9943fd): immutable `Fact(value, concept, time, source, provenance, confidence, status)`; Financial State emits/holds Facts |
| R-7 | RLCD alignment of the LLM layer. Unscheduled; builds on Track 4 SFT/DPO tooling and the existing `ai_lab/fine_tuning/` + `ai_lab/reinforcement_learning/` dirs (maturity not yet checked), not on R-1..R-6 | OPEN (deferred) |

---

## Stream 6 — Deploy pipeline (CD)

Model: CI bumps image tags in a Kustomize overlay; Argo CD reconciles. Details in
`infrastructure/argocd/README.md`.

| ID | Item | Status |
|---|---|---|
| C-1 | Argo CD `AppProject` + staging/production `Application`s, Kustomize overlays, `deploy.yml` | PARTIAL, built, both overlays render with `kubectl kustomize`; **uncommitted; never run against a cluster** |
| C-2 | Bootstrap Argo CD in the cluster, apply project + apps | OPEN (needs a cluster) |
| C-3 | Set `ARGOCD_SERVER` / `ARGOCD_AUTH_TOKEN` secrets and GitHub `production` Environment reviewers | OPEN (needs owner) |
| C-4 | `release.yml` (semver tagging + changelog) | DONE (d92fc562): `release.yml` on `v*.*.*` tags, checks the tag against package.json, changelog script with tests; creates the Release and never deploys. **Never run on GitHub** |
| C-5 | Canary / progressive delivery (Argo Rollouts) | OPEN |
| C-6 | Images still tagged `:latest` in base manifests until first deploy bumps them | DONE (c11d65ff, e8c43c8b): both overlays pin all 14 images with a placeholder tag, render with no `:latest`, `scripts/ci/check_no_latest_images.py` in CI. Also fixed overlay paths that pointed at a directory that does not exist. **Not run against a cluster** |

Side fix made here: `gke-ingress.yaml` and `services/control-plane.yaml` both defined
`Service/control-plane-svc`; merged into one so the Cloud Armor annotation is not
order-dependent.

---

## Stream 7 — Financial ontology, data ingestion, harness (ONT)

Source: "Ideas discussion" chat, 2026-09-21. Three ideas: (1) financial ontology,
(2) outcome-based pricing, (3) plug-in harness + data contract. Stated priority: 1 and 3
before demo/production; 2 is long-horizon. The peer's LOC figures were spot-checked and
hold (`world_model.rs` 299 lines, `sentinel/` 328, `finance/` 65, empty `connectors/{accounting,banking}`,
zero `PackRegistry`/`install_pack` in `core/`).

**Correction to the peer's headline.** It said there is "no path for a real company's
financial data to enter Senti." Overstated. Real ingestion code exists, just not where
the peer looked: ~1,550 LOC of bank/statement connectors in `connectors/ml_integrations/`
(`equity_jenga`, `kcb_buni`, `open_banking`, `bank_connector`, `bank_import_worker`) and 685 LOC of
M-Pesa/momo/reconciliation handlers in `core/api`. The **real gap** is narrower and more
useful to state precisely: those feed bank/payment tables, **not the ontology**
(`kg_entities`), and there is **no accounting-system import at all** (QuickBooks/Sage/Xero).

| ID | Item | Status |
|---|---|---|
| O-1 | Connector → `kg_entities`: map the existing bank/M-Pesa data into ontology entities | DONE (6abf1ac5): `connectors/ml_integrations/ontology_projection.py` projects stored payments / M-Pesa receipts / bank lines into `kg_entities`, read-only, idempotent, no PII copied (see A-58 for gaps) |
| O-2 | Accounting-export import (QuickBooks or Sage) → ontology. Genuinely absent | DONE (4d1fb6b7): `connectors/accounting/` imports QuickBooks/Sage-style CSV (accounts, customers, suppliers, invoices, bills, payments); bad rows rejected with reasons; idempotent incl. concurrent imports; 72 tests against Postgres (see A-58 for gaps) |
| O-3 | Extend `world_model.rs` from 4 entity types to ~20 (Invoice, Payment, Contract, Supplier, Customer, Budget, Asset, Liability) and ~25 relationships; add `supplies`; real `liability` type (today it stands in as `tax_obligation`) | DONE (aaa77e1d): 20 entity types and 30 relationship schemas incl. `supplies`; `tax_obligation` is now a real subtype of `liability` (with `loan`); 9 tests incl. that everything the importers write validates. **O-4 (FX impact loop) is now unblocked** |
| O-4 | One end-to-end FX impact loop: rate move → exposed entities → FEE computes shilling impact → one screen. The demo | DONE pending CI (8aaeb729, c3359717): `core/api/src/fx_impact.rs` route and the Business "Exchange-rate impact" page on top of the tested engine. Written 2026-12-23, first compiled and tested by CI on its PR. |
| O-5 | Harness = MCP. Declare plugin = MCP server; demote `packs/` to a manifest that compiles to MCP registration. `connectors/ai/mcp/` already has permissions, quotas, audit, registry, discovery, health, authentication, caching, versioning | PARTIAL (fe5b68f9): `packs/compile_to_mcp.py` compiles a manifest's `mcp` block to a registration with a data contract. **Open:** no manifest has an `mcp` block, so it compiles zero servers today. |
| O-6 | Data contract on top of MCP (dataset / purpose / allowed fields / retention / processing location / `model_training: DENIED`). The one thing MCP lacks | DONE pending CI (17810a02, migration 131): a contract per MCP connection, enforced on each call. Written 2026-12-23, first compiled and tested by CI on its PR. |
| O-7 | `packs/` has no Rust loader; decide: build it or delete the dead taxonomy | DECIDED | Owner (2026-12-05): leave `packs/` as is until something needs it |
| O-8 | Hollow directories `sentinel/` (328 LOC) and `finance/` (65 LOC): build out or remove | DONE | Owner chose delete; removed in 4bf3dcaa (nothing imported them; `brain/shujaa/sentinel` is a different module and stays) |
| O-9 | ~15 audit/roadmap markdown files at repo root (>600KB): consolidate. `MASTER_WORK_QUEUE.md` is the start; archive the rest once their content is folded in | OPEN |
| O-10 | Outcome-based pricing. Peer recommends deferring (attribution and conflict-of-interest problems); keep as quarterly *reporting* with subscription pricing; real outcome fees only for discrete auditable findings | DECISION (deferred) |
| O-11 | Third-party plugin sandboxing. Nothing in the repo sandboxes third-party code near customer financial data; keep harness first-party-only until this exists | OPEN (deferred) |

Overlaps to reconcile, not duplicate: O-3/O-4 feed SRE (Stream 5), whose Financial State
(`M`) and Fact schema (R-6) should sit on this ontology; O-5 overlaps FLT W10/W23
(orchestrator wiring) and the tool registry.

---

## Deploy blockers introduced by Phase 1 fixes

Do not deploy commit `6c2c9609` or later to staging/production until these are done:

| ID | Blocker | Needs |
|---|---|---|
| **DB-1** | P0-4 CORS now denies all origins outside development/testing when `CORS_ALLOWED_ORIGINS` is unset. `configs/staging/app.env` and `configs/production/app.env` do not set it, so browser frontends would be blocked after deploy. | **Owner:** the real frontend origins for staging and production (only `api.senti.ai` is known, and that is the API, not a frontend) |
| **DB-2** | P0-2 makes staging/production refuse to boot unless `USE_ML_WORKERS=true`. Both configs already set it (verified), but the LLM worker must actually be reachable at `LLM_WORKER_URL` or every chat answer fails instead of returning a stub. | Confirm the LLM worker is deployed in each environment |
| **DB-3** | The Phase 1A `backend` edits have not been compiled as part of the crate (sqlx needs Postgres). **Mitigated:** the three riskiest idioms (deref-coercing `LazyLock<String>` to `&str`, `Err(String.into())` from `main`, an empty `Vec<HeaderValue>` as a CORS allowlist) were compiled and run in an isolated crate on the project's exact axum 0.7.9 / tower-http 0.6.11; the stub check was also changed from `panic!` to a returned error because the workspace denies `clippy::panic`. | Still run `cargo check -p backend` with the DB up before deploying |
| **DB-4** | Python pins changed (fastapi 0.111->0.142.1, starlette 0.37->1.3.1, pydantic 2.7->2.12, uvicorn 0.29->0.38, weasyprint 62->70). Verified against the boot suite on this machine, not in the Docker images. | Rebuild the images, run `services-smoke`, and check one PDF renders |
| **DB-5** | **DONE: a fresh database now builds all 111 migrations (153 -> 441 tables), and `cargo check -p backend` passes.** Four migration-order bugs fixed (commit 2087c84b): 17 (`user_isolation` policy on `messages`, which has no `user_hash`; `user_roles` PK blocks a nullable `tenant_id`), 19 (index name clash), 22 (references `team_role_assignments`/`jit_access_requests` that 44 creates later), 25 (seed writes 3 columns `platform_roles` never had). First compile of `core/api` in this environment also found and fixed one real bug: `team.rs` `list_roles` read `nav_sections` off `platform_roles`. **This finally compile-checks every W21 / A-49 / staff-route / CORS / proxy Rust edit.** Caveat: 17/19/22/25 are edited in place; a database that already applied them with a checksummed tool (sqlx-cli) would report a checksum mismatch. Nothing in the repo does that today (initdb only), but confirm production's method. Reproduce: `docker run -d --name pgtest -e POSTGRES_PASSWORD=test -e POSTGRES_DB=senti -v "$PWD/migrations:/docker-entrypoint-initdb.d:ro" -p 5544:5432 postgres:16-alpine`, then `DATABASE_URL=postgres://postgres:test@localhost:5544/senti cargo check -p backend`. `.env` still points at a port that does not match compose. | DONE |

---

## Owner decisions needed (blocking, not engineering)

1. **W23:** stop booting 207 resident no-op agents, or keep them for a mission API?
2. **W21 (now narrower):** customers can no longer reach internal agents through the public endpoint, so the security hole is closed either way. The remaining question is whether staff should get a separate internal-only route, or keep using the public one with a staff token.
3. **W7 re-bind:** approve binding `payments.mpesa_stk_push` to `integrations.m_pesa`?
4. **W8:** per-agent job definitions across 404 agents; expect some retirements.
5. **A-35:** confirm NSSF tier limits against the current Gazette notice.
6. **A-19:** build out Business/Institutional web tiers or re-scope the README?
7. **F-4:** which algorithm additions to scope first?
8. **O-7 / O-8:** build or delete `packs/`, `sentinel/`, `finance/`?
9. **O-10:** confirm outcome-based pricing stays deferred.
10. **Sequencing conflict:** the ideas chat says ontology/harness before demo; the agent-fleet spec says close live security risks first. Suggest P0 items first (small), then O-1..O-4 as the demo path.
13. **RESOLVED (stale): Turnover Tax.** Both engines already read the same dated rule files (`fee/jurisdictions/kenya/rules_*.json`, commit 7879a9d3): KES 1M-25M window, 3% until 18 Mar 2024, 1.5% from 19 Mar 2024 (KRA "Unpacking Turnover Tax", revised Oct 2024). `tests/regression/kra_cross_engine_check.py` proves both engines agree for every rule version. The 1.5% source should still get a human check against the Income Tax Act s.12C text.
14. **RESOLVED 2026-12-18 (owner): VAT amounts are exclusive unless flagged.** Python already took `vat_inclusive` (A-31); Rust `vat_kenya` now takes `inclusive` (alias `vat_inclusive`), returns `net`, and the chat path sets it when the question says "VAT-inclusive", "including VAT", "incl. VAT", "VAT included" or "gross of VAT". Every VAT answer states which reading it used. The cross-engine check now also compares the inclusive path to the cent.
15. **A-47 (about 37 tools with no real backend):** for banking, sacco, audit, document and insurance, do you want real workers built, or the tools hidden until they exist? Until decided they return errors (correctly), not fake data.
16. **A-48 (malware scan fail-open):** keep fail-open everywhere, or fail-closed for institutional/production?
17. **A-49 (routes that ignore their token):** for business units, studio agents, MCP connections, plugins, goal checkpoints and onboarding documents: which tenant role may call each (owner? any member? staff only?), and should each check the record belongs to the caller's tenant/user?
11. **`prepayment_penalty`:** the audit says a flat 2% ignoring `months` is wrong, but what `months` means is undefined (months elapsed? months of interest? which rate?). What is the bank's real rule? The planner already hard-gates this formula.
12. **`islamic_hibah_gift`:** a gift has no computation in Islamic law (`gift_value = value` is definitional). Retire it, keep it as a documented identity, or give it a real job (e.g. the one-third limit on deathbed gifts)?

---

## Phased plan (batched by kind of work)

Items are grouped into **lanes**: each lane is one kind of work (all dependency bumps, all CI
files, all formula fixes, all database migrations) so it gets done in a single pass instead
of being re-learned per stream. Phases run in order; lanes inside a phase are independent
and can run in parallel. Each phase has an **exit test**. Items marked *(decision)* wait on the owner.

Hard blocks that override batching: W5+W6 before W12 · W23 before W10/W24 · W2 before W9/W10 ·
W8 before W9 · W2 ships with W22 · W1 → W2 → W5 → W6 stay in order.

### Phase 0 — Save and decide (half a day)
| Lane | Items |
|---|---|
| Commits (3 separate) | CD work · fleet W3/W7 + this queue · formula/SRE files (R-1, R-2, F-1c) |
| Verify | W3 compiles + add its test; F-1c `cargo test` re-run |
| Decisions | W21 route · W7 re-bind · A-35 NSSF limits · W23 · W8 approach · W20 · O-7 · O-8 · A-19 · F-4 · R-5 · R-10 open question · O-10 |

**Exit:** clean `git status`; decisions recorded in this file.

### Phase 1 — Quick fixes, batched (about 1 week; each item is hours)
| Lane | Items | One pass because |
|---|---|---|
| **1A Security config** | P0-1 / W21 · P0-2 / A-01 · P0-3 / W7 · P0-4 / A-02 · A-32 SHA→SHIF naming · A-18 Personal API_URL · A-34 `FEE_ENGINE_URL` env | Small edits to config and guards in `core/api` and frontends |
| **1B Dependencies** | P0-5 / A-03 · P0-6 / A-04 · A-43 sqlx future-incompat + warnings | One `cargo update` + one `pip` pass, one full rebuild |
| **1C CI files** | P0-7 / A-12 · A-11 (release, backend-ci, frontend-ci, mobile-ci, docs) · A-13 pin action SHAs · A-05 blocking scans + Dependabot · A-14 coverage gate · W15 CI guards | All edits under `.github/workflows/` |
| **1D Formula fixes** | P0-9 / F-1 · F-1b · F-5 SHA floor · A-31 Rust VAT/SHIF/ToT parity · F-2c KRA verification · F-2d id mismatches · F-2b delete `_ext_N` + register 74 Rust formulas · A-40 stub-narration recheck | All formula code; one known-value test file covers them |
| **1E Repo hygiene** | A-17 delete/rename 5 `mockData` files + anti-mock guard · A-41 merge `infra/` + `infrastructure/`, split `configs/` · A-42 compose minimal profile · O-9 archive folded docs · W4 `skills` field · W17 unused templates · C-6 `:latest` tags | Deletes, renames, moves |

**Exit:** personal caller gets 403 on `team.cfo`; hostile Origin gets no ACAO; no "Stub narration" with default env; `cargo audit` / `pip-audit` / `npm audit` run and fail on known CVEs; the 8 stubs return input-dependent values under known-value tests; no CI workflow file is empty.

### Phase 2 — Agent engine + database, batched (about 2–3 weeks)
| Lane | Items | One pass because |
|---|---|---|
| **2A Agent engine (sequential)** | W1 → W2 + W22 → W5 → W6 · W16 test harness | Same files (`agent_invocation.rs`, tool executor); order is a hard block |
| **2B All migrations** | A-23 `teams` entity · A-24 `version` columns + 409 · A-26 `balance_owed` typed column · A-27 Kafka topic bootstrap · W6/W22 tables · N1.3 institutional catalog · N1.4 widget catalog · N2 inheritance / states / layout presets | One migration series, one schema review, one deploy |
| **2C Money-path locking** | P0-8 / A-25 `FOR UPDATE` on credit limit, approvals, POS stock · A-29 concurrency load test | Same handlers; the load test proves them |

**Exit:** an agent chains more than one tool call; an over-budget tenant is rejected before any LLM call; every invocation writes an audit row; concurrent-approval and concurrent-spend tests pass; migrations apply and roll back cleanly.

### Phase 3 — Fleet content (about 2–3 weeks)
| Lane | Items | One pass because |
|---|---|---|
| **3A Bindings** | W8 → W9 rebind · W20 System B | Same 404 TOML files, one review method |
| **3B Orchestration** | W23 → W10 → W24 (= N14, one item not two) · W11 memory · W13 router · W14 scheduler | All wiring of existing swarm/registry code; read `swarms/control_plane` once |
| **3C Authored text** | W18 ~60 prompts · N1.5 richer agent text · W19 first override | All authored text in `registry/prompts` and TOMLs |

**Exit:** no agent boots holding `NoopLlm`; customer-facing agents have 4–6 apt tools; a mission dispatches end to end.

### Phase 4 — Data in, reasoning on top (about 4–6 weeks)
| Lane | Items | One pass because |
|---|---|---|
| **4A Ingestion** | O-1 connector → `kg_entities` · O-2 accounting import | Both write to the same ontology tables |
| **4B Ontology** | O-3 ~20 entity types / ~25 relationships · O-4 FX impact loop | Same `world_model.rs`; O-4 proves O-3 |
| **4C Reasoning engine** | R-6 fact schema → R-9 concept registry → R-10 `L` → R-8 `Answer\|Refused` · R-3 more `V` dimensions · R-2b tag remaining 31 categories · R-2c residual · R-11 | One Python package; sequential by design; sits on 4B |
| **4D Engine consolidation** | A-30 collapse the two fee engines · A-33 broaden equivalence tests · F-3 known-value tests for `fee/` · F-2 reconcile formula count | All formula-engine testing and parity |

**Exit:** a real bank or M-Pesa statement plus one accounting export produce entities; an FX rate move renders a causal chain with FEE-computed shilling impact; one fee engine is canonical.

### Phase 5 — Quality gates, batched (about 6–8 weeks, rolling)
| Lane | Items | One pass because |
|---|---|---|
| **5A Frontend + mobile** | A-15 tests · A-16 TypeScript for Personal · A-20 mobile tests / offline / telemetry · A-21 a11y + visual regression · A-22 design language + user research · A-44 live-run Control Centre | Same toolchain (Vitest, Playwright, Maestro) set up once |
| **5B Security testing** | A-08 DAST + IDOR suite · A-09 SoD tests · A-06 vault-at-boot · A-07 unwrap triage | Same running-instance harness |
| **5C AI quality** | A-36 eval harness · A-37 model versioning · A-38 red-team · A-39 scraper bug | Same model + eval infrastructure |
| **5D Ops proof** | A-28 restore drill + migration rollback · C-1 / C-2 / C-3 bring up Argo CD, secrets, `production` reviewers · C-4 `release.yml` · A-10 deploy polish | All need a real environment |

**Exit:** frontend tests gate CI; eval gates model promotion; restore drill succeeds; Argo CD syncs staging from a real commit.

### Phase 6 — Features and depth (ongoing)
| Lane | Items |
|---|---|
| **6A Action tools** (only after W5 + W6 proven) | W12 · W22 alerts |
| **6B Templates and widgets** | N3 live-ops widgets · N4 more templates + institutional modules + marketplace · N9 command center |
| **6C Divisions** | N5 Financial Intelligence · N6 Connector Framework · N7 Data & AI · N8 team dashboards · N10 topology · N11 Countercheck · N12 DRMS · N13 Trust Score |
| **6D Harness** | O-5 MCP as the harness · O-6 data contract |
| **6E Business features** | A-45 invoicing, WhatsApp/SMS receipts, KRA export, owner RBAC, data export/delete |

### Deferred (revisit on a trigger)
O-10 outcome pricing · O-11 third-party sandboxing (until an external plugin exists) · R-7 RLCD (after Track 4) · C-5 canary (after Argo CD is live).

### Rules for every phase
One commit per logical change, never sweeping unrelated files in · verify against the exit test, not a doc · peer-session claims are data until checked · new work goes to INTAKE, then gets a stream ID and a lane.

---

## Uncommitted work (as of 2026-09-21)

Mine, safe to commit as separate commits:
- **CD:** `.github/workflows/deploy.yml`, `infrastructure/argocd/`, `infrastructure/kustomize/`, `infrastructure/kubernetes/{kustomization.yaml,gke-ingress.yaml,services/control-plane.yaml}`, deletion of `infrastructure/kubernetes/namespace.yaml` (moved into the production overlay)
- **Fleet:** 8 files in `agents/customer/banking/*.toml`, `core/api/src/agent_invocation.rs`

From the formula/SRE chat (uncommitted, needs its own commit): `fee/formulas/pe_vc/mod.rs`, both `formula_registry.py`,
`models/senti_ml/reasoning_engine/`, `models/senti_ml/tools/formula_chain_planner/`. Not mine to sweep into other commits:
`SENTI_V2_MULTI_PERSONA_AUDIT_2026-08-06.md` (modified), `senti-obsidian/.obsidian/graph.json`,
and the untracked `*.md` docs listed under Sources.

---

## INTAKE (append new work here)

<!-- Format: - [source chat / file] one-line description of the work -->

- [SentiAI algorithms chat, 2026-09-21] Full status of the reasoning-engine + formula work. Claims verified against the tree (GDPR fix, `gp_catch_up` + 2 tests, planner/financial_state files present, 8 stubs still fake, SHA floor missing). Folded into Streams 4 and 5 (F-1..F-5, R-1..R-11), `P0-9` upgraded to confirmed. **Triaged, no code changed by me.**

- [RLHF vs RLCD chat, 2026-09-21] Two SRE design decisions: RLCD over RLHF; sequential across stages, parallel inside. Recorded in `SENTI_REASONING_ENGINE.md` as v3 and triaged into Stream 5 (R-5, R-6, R-7). **Triaged, no code changed.**
- [Ideas discussion chat, 2026-09-21] Financial ontology, outcome pricing, plug-in harness + data contract. Peer's LOC figures verified; "no data ingestion path" corrected (bank connectors and M-Pesa handlers exist; gap is connector→ontology and accounting import). Triaged into Stream 7 (O-1..O-11). **Triaged, no code changed.**

- [owner, 2026-09-30] **The LLM itself (`senti-shujaa`) is not built and had no stream.** Surveyed the tree: serving plumbing exists and is decent (`brain/shujaa/ml_workers/llm_worker.py` with retry, circuit breaker, degraded-narration fallback; `model_backends/` for Ollama and any OpenAI-compatible server; `brain/shujaa/ollama/Modelfile` + `build_model.py`), but `FROM` is a placeholder because **no trained checkpoint exists** (`brain/shujaa/checkpoints/` is empty; no weights anywhere in the repo). Training data exists but is **100% synthetic**: 98,717 chat examples (92,794 train / 5,923 eval), `from_scrape: 0`, ~5,200 per domain across 19 domains (looks templated, uniform counts), English 98,711 of 98,717. `ai_lab/{fine_tuning,evaluations,benchmarking,distillation,red_team}` are empty scaffolds (READMEs / `__init__.py`). No eval harness (A-36), no model versioning (A-37), no red-team suite (A-38), scraper bug (A-39). Triaged as Stream 8 (LLM):
  - L-1 **Model strategy** (DECIDED 2026-12-10): Senti builds its own LLM, `senti-shujaa`, by fine-tuning an open-weight base; gated on L-2 and L-3. (A hosted-Claude backend was built and then removed at the owner's request, 2026-12-05.)
  - L-2 Real training data: replace/augment the synthetic set with sourced, licensed, reviewed Kenyan finance text; dedupe; measure how templated the current set is before spending GPU on it (OPEN)
  - L-3 Eval harness FIRST (= A-36): numeric accuracy against FEE, refusal, hallucination, Swahili/Sheng; it is the gate for every later step (OPEN)
  - L-4 SFT run + checkpoint + `build_model.py` FROM real path (OPEN, needs GPU + L-1/L-2/L-3)
  - L-5 Preference tuning (DPO, then R-7 RLCD) (OPEN, deferred until L-4)
  - L-6 Model registry/versioning stamped on answers (= A-37) and red-team suite (= A-38) (OPEN)
  - L-7 Design constraint to keep: the LLM only narrates FEE/reasoning-engine results and never invents numbers, so its correctness bar is faithfulness, not arithmetic (documented in `llm_worker.py`).
