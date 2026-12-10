# System B: what it is (W20 decision input, 2026-12-05)

**System A** is the agent engine customers actually use: `agents/base` (the governed loop: tier check, budget,
approval gate, audit, memory), `agents/registry` (404 TOML definitions, router) and the `core/api` routes
`/api/v2/agents/*`, `/api/v2/studio/*`, schedules and approvals. Everything tested end to end lives here.

**System B** is a second, older agent architecture (swarms, pools, missions) that was scaffolded before System A.
The 2026-09 fleet audit called it dormant. That is now only partly true: six later fixes wired thin slices of
it into `core/api`, but nothing in any app calls those slices.

| Part | Size | Wired into core/api? | Used by any app? |
|---|---|---|---|
| `swarms/control_plane` (`SentiAgentSystem`) | 47 files, 3.0k LOC | Yes: booted in `main.rs`; **this boot is the 207 resident no-op agents** (W23) | No |
| `swarms/missions` | 27 files, 1.0k LOC | Yes: `planning.rs` uses its `DependencyGraph` + `CheckpointSystem` | Indirectly (planning) |
| `runtime/` (fleet pools, scheduler, quotas) | crate | Yes: 6 `/api/v2/runtime/*` routes, staff-only | No |
| `agents/lifecycle`, `agents/monitoring`, `agents/security` | crates | Yes: 6 `/api/v2/agents/:key/{lifecycle,monitoring,security}` routes | No |
| `agents/runtime` (36 exempted `unwrap()`s) | 34 files, 1.2k LOC | Only for one type (`TaskPriority`) | No |
| `swarms/{communication,governance,memory_sync,customer_swarm,platform_swarm,team_swarm}` | ~150 files, 6.8k LOC | Only through `control_plane` | No |
| `swarms/{api,coordinator,resource_manager,security,templates,versioning,monitoring,planner}` | empty or under 40 LOC | No | No |
| `digital_workers/` | 11 Python files, 175 LOC of reference stubs | No | No |
| `academy/`, `hiring/`, `retirement/`, `shared/`, `work_agents/` | charter text, 0 agent definitions | No | No |

55 of the 260 swarm `.rs` files are `_folded.rs` (code merged in from elsewhere and kept for reference).

## What it overlaps with in System A
- Dispatch and pools (`runtime/`) duplicate what `run_platform_agent` already does per request, minus governance.
- `agents/security::authorize` duplicates the tier and permission gate in `agent_governance.rs`.
- `memory_sync` duplicates `agent_memory` (W11), which has export, erasure and injection-safety; `memory_sync` has none.
- Mission dispatch (W24) and the orchestrators (W10) were meant to run on `control_plane`.

## Options
1. **Retire most of it (recommended).** Keep `swarms/missions` (it does real work for planning). Delete the
   empty swarm folders, `digital_workers/`, the folded files and the unused `agents/runtime` surface. Remove the
   `SentiAgentSystem` boot (already decided under W23) and the 12 unused staff routes. Build W24/W10 on System A's
   governed path instead, so missions inherit budgets, approvals and audit.
2. **Merge selectively.** Same as 1, but first port anything System A lacks (for example per-tenant quotas from
   `runtime/`) into System A, then retire the rest.
3. **Keep both.** No work now; the cost is a second, ungoverned path to running agents and about 12k LOC to keep
   compiling.
