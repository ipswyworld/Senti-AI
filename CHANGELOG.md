# Changelog

Format loosely follows [Keep a Changelog](https://keepachangelog.com/). Entries are grounded in
real commit history (`git log`) plus the project's tracked task list — not aspirational, and not
a re-list of every commit. Dates are commit dates, oldest work first within each date.

## [Unreleased]

Real, currently-open items — see the task tracker for the authoritative list:

- **#206** Range-partitioning of remaining time-series tables (`audit_log`,
  `personal_transactions`, `messages`, `pack_events`, `decision_records`) — migration exists,
  live-partition + maintenance-job verification still pending.
- **#106** Split `configs/` by environment/concern.
- **#118–122** Track 4 (LLM training): continue corpus scraping/curation, run the full CPT→SFT→DPO
  curriculum end-to-end (SFT/DPO training actively in progress on Kaggle as of 2026-07-26), and
  build a real per-stage evaluation suite.
- **#123** Version model releases like software, with a changelog (the model's own, not this
  repo's).
- **#130** Document the `brain/shujaa/inference/` design decision.
- **#163** Two known Track 4 dataset bugs: fragmented text extraction (raw scraper), and
  degenerate DPO pairs (the diversity-gate fix already resolved this for the current 20k DPO
  set — verified 100% substantive-difference rate — but the underlying extraction issue in the
  scraper itself is still open).
- README "Preview" section screenshots not yet captured.

## 2026-07-24 — MSME/Institutional platform + real mobile scaffolding

- Real native Android/iOS scaffolding for `apps/mobile/business` (and the equivalent for
  `apps/mobile/personal`, discovered mid-session to have never actually been committed) —
  generated via `react-native init`, Gradle/Xcode paths fixed for the hoisted npm-workspaces
  `node_modules`, verified via successful `npx react-native bundle` runs on both apps.
- Metro bundler monorepo-resolution fix (`watchFolders`/`nodeModulesPaths`) applied to both
  mobile apps after discovering neither had ever actually been bundle-tested.
- New `GET /api/v2/workspace/ledger/summary` endpoint (real double-entry P&L/Balance Sheet
  computed from `gl_accounts`/`gl_journal_lines`), replacing fabricated report data in
  `apps/mobile/business`'s Reports screen.
- `approvals.rs` now returns `operation_data` in `list_approvals` (previously captured but never
  surfaced), closing a real gap for the mobile Approvals screen.
- Fixed fabricated/mock data across `apps/web/business`, `apps/web/institutional`, and mobile
  Approvals/Dashboard/Settings screens — replaced with real backend-wired data throughout.

## 2026-07-22 — In-chat structured content + Control Centre backlog #211–225

- Chat response `blocks` field (table/chart/metric/form/spreadsheet/file-artifact types) wired
  from backend through to a real frontend `BlockRenderer`.
- Chart rendering: Recharts for simple charts, TradingView widget for financial/candlestick data.
- Twelve Data market source added (demoting `yfinance` to fallback) + Redis cache-aside for
  market quotes.
- Real-time tick streaming via the existing WS hub pattern (symbol-scoped broadcast).
- Full mobile app parity: `apps/mobile/personal`'s API client, store, and all screens rewritten
  against real backend contracts (previously 100% mock — fake `setTimeout` auth, hardcoded
  identity, keyword-matched fake chat replies).
- Control Centre backlog #211–225 closed: branch-scoped RBAC, react-query migration, table
  virtualization, WS push for service health (replacing 15s polling), route-based code
  splitting, command palette (found already real), persistent "needs attention" strip,
  standardized empty/loading/error states, dark mode parity, role-adaptive dashboard, staff
  passkeys/session management, staged approval flow for destructive actions, mobile-responsive
  incident pages, inline audit-history affordance.

## 2026-07-18 — Senti Personal redesign + auth fixes

- Redesigned Senti Personal as a ChatGPT/Claude-style app (unified sidebar, Restrained design
  token system replacing the earlier Committed-teal palette).
- Fixed critical auth bugs (mock-fallback removal, real login/register flow).

## 2026-07-17 — Closed remaining tracked gaps

- Sentinel platform depth (sequence-anomaly detector, cross-domain correlation, dormant
  cyber/insider detector wiring).
- Scheduled/cron trigger mechanism for workflows and persona goals.
- IAM self-service view, key inventory, DLP hard-block mode.
- SDK and contract-testing completion (hand-rolled JSON-schema validator, 8 real
  schema/fixture pairs, 9/9 passing).
- Audit-finding fixes: mock-data masking, a silent pipeline fallback, a `.unwrap()` sweep across
  Rust crates.

## 2026-07-16 — Layers 18–19: fleet runtime + long-tail build-out

- Fleet-level Agent Runtime Platform wired into a live HTTP path (closed a dormant-crate gap).
- `brain/shujaa` cognitive depth, packs marketplace mechanics, fee engines, markets
  data-engine/technical/risk modules, USSD/voice channels, UI runtime, CLI tooling.

## 2026-07-13 — Layers 12–13: integration wrappers + compliance hardening

- Root-level integration wrappers over already-real backends (`registry/`).
- Fixed 41 orphaned Kenya-critical prompt files that were never actually read.
- Compliance/Security/Audit hardening pass (production-gating).
- Agent runtime boot gap closed (`swarm_control::boot()` now has a real caller).

## 2026-07-11 — Layers 7–10: product surface, DevOps, agent/swarm stub sweep

- Product surface/UX, platform devex, and multi-region infrastructure (real work, verified
  against the earlier audit that had flagged these as scaffolds).
- PKI and Secrets Vault (previously deferred) completed.
- 172 stub files fixed across 8 agent/swarm runtime crates.

## 2026-07-10 — Full-repo audit + Layers 1–6

- Full-repository audit: found and catalogued a 404-agent roster gap, 1,062 empty folders, and
  172 stub files — became the basis for the Layers 10–19 build plan.
- Layers 1–6 completed (real implementations, no scaffolds) — two subsystems that had been
  mislabeled as stubs in the earlier audit were corrected in the process.
- 13 root folders chartered with a layered build plan.

## 2026-07-09 — Shujaa's cognitive architecture + Track 2/3 foundations

- `brain/shujaa/` Phases 1–6 completed: adapters, self_model, policy, narration, tool_use,
  memory_bridge, evaluation, reasoning, planning, perception, cognitive_core, reflection,
  truth_validation, safety, personalities, world_model, prompts, api, configuration,
  checkpoints, tokenizer, runtime.
- Track 4 synthetic domain generator rebuilt to cover all 19 domains (later expanded further —
  see the sibling `senti-datasets` repo's own history).
- Missing base schema recovered: `users`/`tenants`/`team_members` plus 64 other tables.
- Senti Control Centre design-system critique fixes + light-mode overhaul.
- Track 2/3 waves: Chronos time policies, shared foundations, mid-tier capability builds across
  6 subsystems.

## 2026-07-07 — Repository restructure + architecture charters

- Phase 0 repository restructure completed (the directory layout documented in this repo's
  README dates from here).
- Senti Control Centre consolidated; Track 0 architecture charters landed.
- Graphify knowledge-graph index added (`graphify-out/`).

## 2026-06-30 — Initial migration

- Initial commit of Senti V2 code, followed by Phase 0 Step 2 (migration to the new directory
  tree).
