# Service Boundaries — Modular Monolith, Formalized

This is a stated architectural decision, not an open question re-litigated
per conversation. The real code already answers it.

## The decision

Senti is a **modular monolith** for the Rust core, with a **hybrid
extraction pattern** for genuinely different-workload components. This is
already true today, not a target state:

- `core/api` is a single deployable — `routes.rs` builds one `Router`,
  every handler runs in-process. Distinct domains (Shujaa/FEE/Chronos/
  Sentinel/Markets/World Model) live as separate Rust modules and
  workspace crates (`senti_swarm_control`, `senti_fleet_runtime`,
  `senti_agent_runtime`, `senti_chronos`, `fee/engine`) with real module
  boundaries — internal structure, not separate deployments.
- The Python ML/compute workers (`llm_worker`, `embedding_worker`,
  `markets_worker`, `ml_worker`, and the rest of `docker-compose.yml`'s
  Python service block) are already separate services — extracted
  specifically because they have a genuinely different resource profile
  (GPU-bound, Python ML stack, different scaling curve) from the Rust
  core.

## The rule for "should X be its own service"

Stay a modular monolith by default for the Rust core. Extract a component
into its own service only when it has a **real, measured** reason to:

1. A different scaling curve (the ML workers need GPU nodes and scale
   independently of the API's request volume — the actual reason they're
   separate today).
2. A different reliability contract (a component that needs to fail
   independently without taking down the whole API).
3. A different team-ownership boundary (a component a separate team
   deploys on its own cadence).

This is the same bar the ML workers already met when they were extracted
— not a bar being introduced now for the first time. A module getting
large is not, on its own, a reason to extract it; module boundaries
inside the monolith (workspace crates) solve organizational clarity
without paying the operational cost of a network hop, a second deploy
pipeline, and a second on-call surface.

## What this means in practice

- New backend features default to a new module/handler inside
  `core/api`, not a new service.
- A new Python ML capability defaults to the existing worker pattern
  (its own `docker-compose.yml` service, `CONTROL_PLANE_URL` callback
  pattern to reach the Rust core) — this is the proven, working pattern,
  not a new one to invent per feature.
- Before proposing a new standalone service, check it against the three
  criteria above with real numbers (not "it might scale differently
  someday") — see `docs/architecture/distributed_systems.md` for how the
  existing extracted services (Kafka, the ML workers) fit into the wider
  picture once a component does meet the bar.
