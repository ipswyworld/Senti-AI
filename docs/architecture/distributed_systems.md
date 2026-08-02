# Distributed Systems — What's Real, What's Not, and Why

Senti isn't built as a distributed system in the "consensus cluster
running its own replicated state machine" sense — it's a modular
monolith (see `docs/architecture/service_boundaries.md`) plus a set of
genuinely distributed *supporting* services. This doc maps the real
capabilities to one coherent picture so "is X a gap or a non-goal" has a
grounded reference instead of being re-litigated per conversation.

## Real, deployed distributed capabilities

### Event-driven communication — Kafka

`core/api/src/kafka/topics.rs` — real topics in production use:
`QUERY_EVENTS`, `FEE_EXECUTIONS`, `SAFETY_EVENTS`, `MEMORY_WRITES`,
`TOOL_EXECUTIONS`, `AUTH_EVENTS`, `NOTIFICATIONS`, `ML_FEEDBACK`,
`APPROVALS`, `RATES_UPDATES`, `WORKFLOW_EVENTS`, `SEARCH_EVENTS`,
`AUDIT_SINK_DLQ` (Phase 2), `PRODUCT_EVENTS` (Phase 2). A real consumer
(`kafka/consumer.rs::run_audit_sink_consumer_loop`) durably persists a
subset of these into `kafka_event_log`, with a real dead-letter path
(Phase 2) for consumer failures. This is Senti's actual distributed
coordination substrate — services publish events, other services/the
audit sink consume them, decoupled in time and process.

### Distributed algorithms — in-process, not cross-machine

`swarms/control_plane/src/consensus.rs`:
- `LeaderElection` (line 83) — term/vote/lease-based leader election.
- `DistributedLock` (line 332) — `try_acquire`/`release`/`is_held`, built
  on a `SharedBlackboard` (in-process `Mutex<HashMap>`).

**Honest scope, per the file's own header comment**: these are real,
tested implementations of the algorithms themselves, but single-process
only. Multiple swarm nodes running as separate processes/machines would
need a real RPC/gossip transport underneath these types — not built.
Today, "leader election" and "distributed lock" mean coordination between
concurrent tasks within one process, not coordination across a fleet of
machines. If Senti ever runs the swarm control plane as multiple
replicated processes, this is the file to extend with a real transport
(gRPC + a lease table in Postgres/Redis is the natural next step, not
Raft/Paxos from scratch — see "What's explicitly not needed" below).

### Saga pattern — orchestrated multi-step transactions

`core/src/transaction_manager/mod.rs` — `SagaStep`, `SagaStatus`,
`NextAction`, `SagaExecution`. Real state-tracking for multi-step
transactions with compensation ordering (deciding what to roll back and
in what order on failure). Per its own header: this is pure
decision-logic (what should happen next), not the side-effecting
execution itself (calling tools, posting to the GL) — consistent with
`core` being logic-only across this codebase, with `core/api` and the
Python workers doing the actual I/O.

### Distributed data stores

- **ClickHouse** (real: `finance_lakehouse.rs`, `olap_sink.rs`,
  `data_residency.rs`, `docker-compose.yml`'s `clickhouse` service) — the
  real OLAP/analytics store, inherently distributed-capable (though run
  here as a single node — sharding it is a separate, unbuilt scaling
  step with no current trigger, same as Postgres per
  `docs/architecture/sharding_strategy.md`).
- **Qdrant** (real: `ports/inference_client.rs`, `ports/memory_store.rs`,
  `docker-compose.yml`'s `qdrant` service) — the real vector store backing
  memory/RAG retrieval.
- **Postgres RLS-based multi-tenant isolation**
  (`migrations/20250101000022_rls_coverage_remediation.sql`) — logical
  data partitioning by tenant within one physical database; this is
  isolation, not distribution, but it's the mechanism that would let a
  future physical shard-by-tenant split (if ever triggered) reuse the same
  tenant boundary already enforced at the row level.

### Distributed compute — the ML/Python workers

Confirmed via `docker-compose.yml`: `ml_worker`, `knowledge_worker`,
`currency_worker`, `subscriptions_worker`, `scheduled_jobs`,
`markets_worker`, `bank_import`, `erp_engine`, `docgen`,
`business_engine`, `validation_svc`, `llm_worker`, `embedding_worker`,
`rlm_worker`, `intent_worker`, `summary_worker`,
`shujaa_cognitive_api` — each a real, separately-deployed service (own
Docker image, own resource profile), communicating with the Rust core
over HTTP (`CONTROL_PLANE_URL` pattern, e.g.
`models/senti_ml/business/gl/engine.py`) and Kafka. This is the real,
working extraction pattern this codebase already uses for "should this be
its own service" — see `docs/architecture/service_boundaries.md`.

## What's explicitly NOT built, and why that's fine today

- **No distributed consensus beyond simple leader-election/lease
  renewal** — no Raft, no Paxos. `LeaderElection`/`DistributedLock` cover
  the real in-process coordination need today; a cross-machine consensus
  protocol is a large undertaking with a real trigger requirement (running
  the control plane as a replicated multi-node fleet) that doesn't exist
  yet. Revisit if/when the control plane is horizontally scaled to
  multiple concurrent instances needing to agree on shared state.
- **No gossip protocol** — no peer-to-peer state propagation between
  nodes. Kafka's pub/sub model covers the real event-propagation need;
  gossip solves a different problem (decentralized membership/state
  convergence without a broker) that Senti's centralized-broker
  architecture doesn't need.
- **No distributed task scheduler beyond the fleet runtime's own
  queueing** — `senti_fleet_runtime::FleetScheduler` (real,
  `AgentPoolManager` + `FleetResourceManager`) handles task scheduling
  within the process; there's no cluster-wide scheduler like a
  Kubernetes-native job queue on top of it. GKE's own scheduler already
  handles pod placement across nodes — a second, application-level
  distributed scheduler would duplicate that, not add real capability.
- **No distributed file system** — object storage (Cloud Storage,
  `integrations/storage.rs`) is the correct tool for Senti's actual need
  (durable blob storage for documents/exports), not a gap. A distributed
  file system (HDFS-style) solves a different problem (POSIX-like shared
  file access across compute nodes) Senti's architecture doesn't require.

## Reference point going forward

When a future question is "should we build X distributed-systems
capability," check this doc first: if X already has a real
implementation above, extend it; if X is in the "not built" list, its
entry states the real trigger condition — don't build ahead of that
trigger.
