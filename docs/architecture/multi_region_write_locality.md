# Multi-Region Write Locality

## The honest constraint this doc exists to state

Vanilla Postgres (what this platform runs — confirmed via `docker-compose.yml`:
no Citus, no BDR, no Spanner-style distributed SQL anywhere in the stack) has
no real multi-master write story. One primary accepts writes; replicas are
read-only. That's not a configuration gap to close, it's what the database
actually is. Any architecture that claims "active-active writes across
regions on Postgres" without a distributed-SQL layer underneath it is either
wrong or quietly accepting eventual-consistency/conflict-resolution problems
it hasn't named.

This matters here specifically because [`sharding_strategy.md`](sharding_strategy.md)
and [`db/regional_read.rs`](../../core/api/src/db/regional_read.rs) (task
#357) both use "region" as a real concept, and it would be easy to imply from
that alone that this is a fully active-active multi-region deployment. It
isn't, and the rest of this doc says exactly what real thing it is instead.

## What's real: geo-partitioned single-writer-per-tenant

The actual achievable pattern, and the one this platform is built toward:

- Each **cell** (`cells` table, task #356) is scoped to one region.
- Each **shard** (`tenant_shard_map`, task #355) belongs to exactly one cell,
  via `shard_cell_map`.
- A given **tenant** is assigned to exactly one shard, therefore exactly one
  cell, therefore exactly one region, for writes.
- **Reads** can be served from a region-local replica
  (`RegionalReadRouter`, task #357) regardless of which region issued the
  request — replication lag is the only cost, and it's a real, bounded,
  well-understood one (standard Postgres streaming replication), not a
  conflict-resolution problem.

This is "multi-region" in the sense that matters for a data-residency-driven
platform (a Kenyan tenant's writes physically land in a Kenya-region
Postgres instance, a EU tenant's in an EU-region one) without pretending
Postgres does something it doesn't.

## What "active-active" would actually require

If a future, concrete need arises for a single tenant's writes to be
accepted in multiple regions simultaneously (not just reads), that requires
one of:

1. **A distributed SQL layer** (CockroachDB, YugabyteDB, or Citus with its
   distributed-transaction mode) — a real migration, not a config change, and
   a decision to make deliberately when a real trigger names it, the same
   discipline `sharding_strategy.md` already applies.
2. **Postgres-native multi-master extensions** (e.g. BDR / pglogical) — real,
   but bring real conflict-resolution semantics (last-write-wins or
   application-level merge logic) that every write path touching a
   multi-master table would need to be audited against. Not a drop-in.
3. **Redesigning the write path to be commutative/CRDT-based** for the
   specific tables that need it — the most surgical option, but requires
   picking specific tables/columns where this is safe (append-only ledgers
   are a much better candidate than mutable balance fields).

None of these are built, and none should be built speculatively. The
single-writer-per-tenant-region pattern above is the real, honest answer for
"how does Senti serve users in multiple regions" until a specific tenant's
requirements (regulatory multi-region write availability, not just latency)
force the question.

## Failover, not active-active

If a tenant's home region's primary Postgres instance is lost, recovery is
the real path documented in
[`disaster_recovery.md`](../runbooks/disaster_recovery.md): promote a
replica, or restore from a backup with the measured RPO/RTO that runbook now
tracks (task #351). That's real regional resilience — it is not the same
claim as "writes never stop during a regional outage," and this doc is here
so that distinction stays explicit rather than getting lost between
`sharding_strategy.md`, `regional_read.rs`, and the DR runbook each covering
one piece of the picture.
