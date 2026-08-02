# Sharding Strategy

## What's already real (verified this session, not re-built)

Three of the four pieces originally grouped under "sharding / distributed
locks / leader election / Saga pattern" already exist as real, tested,
wired-in code — this doc corrects the roadmap tracker rather than duplicating
working infrastructure:

- **Distributed locks**: `senti_swarm_control::DistributedLock`, instantiated
  as `DIST_LOCK` in `core/src/tools/platform_state.rs:83`, callable via a real
  tool action (`acquire`/`release`/`status`) in
  `core/src/tools/platform_ops.rs:222-238`. Not dormant — reachable from any
  platform agent through the same tool-executor path as every other real tool.
- **Leader election**: `senti_swarm_control::LeaderElection`, instantiated as
  `LEADER_ELECTION` in `platform_state.rs:63-64`, real majority-vote/
  lease-renewal logic (per `consensus.rs`'s own tests, referenced in
  `platform_state.rs:58-62`'s doc comment), wired to a real `cast_vote` tool
  action in `platform_ops.rs:167-170`.
- **Saga pattern**: `core/src/transaction_manager/mod.rs` — a complete,
  tested (3 real test cases covering happy path, reverse-order compensation,
  and compensation-failure) saga state machine: run steps forward, compensate
  in reverse on failure, flag `CompensationFailed` for human intervention
  rather than silently retrying. Deliberately pure state-tracking (the caller
  drives execution), consistent with `core`'s separation from I/O.

## What's genuinely missing: sharding

This is real, and it's real for a concrete reason: **there is currently one
Postgres instance** in this stack (`docker-compose.yml`'s `postgres` service —
confirmed no second Postgres service, no read replica, no shard router
anywhere in the compose files or migrations). #206's range-partitioning
(`migrations/20250101000062_partition_time_series_tables.sql`) splits big
tables into monthly partitions *within* that one instance — real and valuable
for query performance and vacuum/maintenance cost, but it is not sharding.
Sharding means routing different rows to *different database instances/nodes*,
which this deployment doesn't have.

**Why this document doesn't build fake sharding scaffolding**: adding
shard-routing code with nowhere real to route to would be exactly the kind of
dishonest placeholder this project has spent multiple sessions removing
(fabricated data, silent no-ops, scaffolds with no real backing). A sharding
layer is only real once there's a second database instance for it to route
to. What follows is the concrete design to build *when* that trigger is hit —
not code shipped ahead of the infrastructure it needs.

### The natural shard key: `tenant_id`

This schema is already tenant-scoped almost everywhere — `tenant_id` appears
across `gl_journal_entries`, `business_entities`, `canonical_payments`,
`loan_applications`, `audit_log`, and the RLS-policy pattern audited in #45/
#210 already assumes per-tenant row scoping as the primary access-control
dimension. That makes `tenant_id` the natural shard key: it requires no new
column anywhere, and it matches how RLS already isolates tenants from each
other (a sharded-by-tenant deployment is a natural extension of an
already-tenant-isolated one, not a redesign).

**Personal-tier users** (no `tenant_id` — see `personal_transactions`'s
`user_hash`-based RLS from #206) would shard on `user_hash` instead, following
the same principle: shard on whatever column already scopes row-level access
for that table family.

### Trigger for building this

Build real shard-routing (not before) when one of these becomes true:

1. A single Postgres instance can no longer hold the working set in memory /
   sustain write throughput for the combined tenant base — i.e. an actual
   capacity ceiling is measured, not anticipated.
2. A data-residency requirement (Track 3's multi-region residency work,
   `core/src/data_residency.rs`) needs a specific tenant's data to physically
   live in a specific region's database, not just be tagged with a region —
   this is actually the more likely trigger given this platform's real
   multi-country (Kenya-critical, pan-African) scope, and would arrive before
   pure capacity pressure does.

### Design sketch for when the trigger hits

1. **Shard map**: a small lookup table (`tenant_shard_map(tenant_id,
   shard_id)`) — deliberately NOT derived by a hash-mod-N scheme, since
   residency requirements (trigger #2 above) mean shard assignment is a
   business/legal decision per tenant, not a uniform distribution problem.
2. **Router**: a thin layer in `core/api` (candidate location:
   `core/api/src/db.rs`, which already centralizes pool construction) that
   resolves `tenant_id` → shard's `PgPool` before any query, reusing the same
   `AuthUser`/`require_tenant` extraction pattern already used everywhere
   (`ledger_widgets.rs`, `loan_origination.rs`, etc. all already call
   `require_tenant(&auth)` before touching the DB — the router slots in right
   after that call, not before it).
3. **Cross-shard queries** (platform-wide admin aggregates in `admin.rs`) are
   the real complexity: they'd need fan-out + merge instead of a single query.
   Scope this narrowly to the handful of genuinely cross-tenant admin
   endpoints rather than assuming every query needs to become shard-aware.
4. **Migrations**: `migrations/` would need to run against every shard, not
   just one — a real operational change to however migrations are currently
   applied (not designed here, since it depends on the shard count/topology
   at build time).

## Update: the routing layer is now real (task #355)

This was intentionally a design sketch, not code, until the platform's
stated design target became explicit: billions of users, multi-region,
pan-African from the start. That's the forward-looking version of trigger
#2 above (data residency) — a target stated in advance rather than a
capacity ceiling measured after the fact — which is a legitimate reason to
build the *routing* infrastructure ahead of the incident that would
otherwise force it, while still not fabricating data placement that
doesn't exist.

What's real now, exactly as designed above:
- `migrations/20250101000106_tenant_shard_map.sql` — the real lookup
  table, backfilled so every existing tenant is honestly recorded as
  shard 0 (the one real Postgres instance this deployment has).
- `core/api/src/db/shard_router.rs` — `ShardRouter`, real code: resolves
  `tenant_id → shard_id` via the map (assigning + persisting on first
  miss, not a hash formula), and routes to the shard's `PgPool`. Reads
  `SENTI_SHARD_COUNT` / `DATABASE_URL_SHARD_<n>`; with neither set (true
  today) every tenant resolves to shard 0, which *is* the primary `pg`
  pool — zero behavior change, same discipline as `pg_read` (#204/#205).
- `AppState::shard_router` — available to any handler that wants to
  route through it, following the same "infrastructure exists before any
  caller adopts it" rollout `pg_read` used.

What's still genuinely not real, and won't be faked: no handler has been
migrated to actually route reads/writes through a non-zero shard, no
second Postgres instance is provisioned, and cross-shard fan-out queries
(item 3 in the design sketch above) aren't built. Those remain real,
separate pieces of work gated on an actual second shard existing — this
update closes the "there's nowhere to route to" objection for the router
itself, not the full sharded deployment.
