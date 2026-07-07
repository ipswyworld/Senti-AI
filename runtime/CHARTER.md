# CHARTER: runtime/ (root)

**Scope:** The fleet-level Agent Runtime Platform — stateless agent pooling and horizontal autoscaling. This is the "10,000 Tax Agent instances, borrow/reset/return" design: distinct from single-agent execution.

**Existing sub-structure** (pre-scaffolded, no implementation yet): `dispatcher/`, `queues/`, `pipeline/`, `sessions/`, `recovery/`, `retries/`, `checkpoints/`, `sandbox/`, `scheduler/`, `executor/`, `orchestration/`, `state/`, `api/`, plus observability subfolders `logging/`, `metrics/`, `monitoring/`, `tracing/`.

**Canonical decision (Track 0):** `agents/runtime/` (built crate: `executor.rs`, `manager.rs`, `scheduler.rs`, `sandbox.rs`, etc.) is the *single-agent* execution engine — keep it as-is, don't duplicate it. This folder (`runtime/` root) is the fleet/pool layer *above* it: Agent Scheduler, Agent Pool Manager, Resource Manager, stateless instantiation (request → load context/memory/policies → execute → save → destroy, ~300ms lifetime), pooled instances (borrow → reset → clear → return), per-tenant isolation, backpressure, agent versioning. `agents/runtime/pool_manager/` (currently empty) likely folds into this root `runtime/` rather than duplicating — resolve during implementation, not before.

**Backlog reference:** `SENTI_TODO.md`, Track 2 [Backend] #21 (Agent Runtime Platform). Priority HIGH — foundational to every agent working at real scale, and shapes how Track 1's tool-binding should be designed even before scale hits.

**Do not build here:** Single-agent execution logic (→ `agents/runtime/`, already built).
