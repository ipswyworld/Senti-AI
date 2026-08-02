# Database & Performance Engineering

Real current state per topic, grounded in the actual codebase and this
session's own changes — not a generic checklist. Where something is already
built, it's cited with file:line. Where it's a genuine gap, it's marked
**MISSING** and either built this pass or explicitly deferred with the real
reason why (consistent with `docs/architecture/sharding_strategy.md`'s
established pattern: no scaffolding shipped without something real to plug
into).

## Indexing — fixed this session

`migrations/20250101000073_dashboard_query_indexes.sql` adds five real
indexes, each grounded in a specific query that was missing one — not
speculative additions:
- `audit_chain_log(created_at)` — `admin.rs::get_dashboard`'s 24h count
  filters on `created_at` alone; the only prior index led with `tenant_id`.
- `tenants(tenant_id) WHERE is_active` / `users(user_hash) WHERE is_active`
  — partial indexes matching `get_dashboard`'s exact `WHERE is_active = true`
  filters, previously unindexed.
- `tenant_members(tenant_id)` — `list_tenants`' `LEFT JOIN` keys on
  `tenant_id`, but `tenant_members`' only index was its composite PK
  `(user_hash, tenant_id)` — `tenant_id` as the second column can't serve
  that join efficiently.
- `tenants(created_at DESC)` — matches `list_tenants`' `ORDER BY ... LIMIT/
  OFFSET` pagination exactly.

No live Postgres was available this session to `EXPLAIN ANALYZE` these —
they're derived from reading the query code directly. `pg_stat_statements`
(enabled in the same migration) is the real next step: it turns the *next*
indexing pass from code-reading into evidence from actually-observed query
cost.

## Caching — real, extended this session

`core/api/src/cache/redis_cache.rs` — cache-aside pattern, documented TTLs,
already covers the admin dashboard and system health (#209). Not extended
further this pass; the real bug in the three dashboards fixed in Phase 0 was
wrong field names, not a caching gap.

## Connection pooling — real, no action needed

PgBouncer (session-pooling mode, deliberately not transaction-mode — see the
service's own comment in `docker-compose.yml` about why, re: sqlx prepared
statements) plus raised `DB_POOL_MAX_CONNECTIONS`/`MIN` in both `main.rs` and
`grpc_server.rs` (#204/#205).

## Query optimization — `pg_stat_statements` enabled this session

Previously **MISSING** — no query-plan tooling existed anywhere. Enabling
the extension is the standard, low-risk first step; add "review top queries
by total_time monthly" to the on-call rotation once there's real production
traffic to review.

## Replication — read-replica routing built this session

`AppState::pg_read` (`core/api/src/main.rs`) and `DATABASE_URL_REPLICA` env
var. Deliberately safe-by-default: with no replica configured (true today —
confirmed one Postgres instance in `docker-compose.yml`, no second instance
anywhere), `pg_read` is just a clone of the primary pool handle — zero
behavior change. `admin.rs`'s `get_dashboard`, `list_tenants`, and
`list_providers` (the three real read-heavy endpoints fixed in Phase 0) now
route through it, so provisioning a real replica and setting one env var
starts actually routing those reads without touching handler code again.
Closes the DR runbook's stated "no read replica" gap for the routing side;
provisioning the actual replica instance is an infra/ops action, not
something this session can do without cloud credentials.

## Sharding — DESIGN-ONLY, unchanged

See `docs/architecture/sharding_strategy.md` (prior session). Still correct:
one Postgres instance, no trigger met yet. Re-checked this pass, nothing
changed.

## Vertical partitioning — assessed, no change made

Real candidate found: `business_entities.custom_attributes` (JSONB) holds
everything from inventory quantity to customer `balance_owed` to shift
reconciliation data in one column, queried alongside narrow, frequently-
filtered columns (`tenant_id`, `entity_type`). Splitting hot/cold columns
into a separate table is a real technique, but the honest assessment here:
without `pg_stat_statements` evidence (just enabled) showing this table's
JSONB reads/writes are actually a measured bottleneck, restructuring it now
would be speculative schema churn on a table `ledger_widgets.rs` and
`loan_origination.rs` both already depend on. Revisit once there's real
query-cost evidence.

## Denormalization — assessed, no change made

The real candidates (dashboard aggregates) were already the cheapest
possible query shape (single `COUNT(*)` per metric) — the actual problem
fixed this session was missing indexes, not needing pre-computed denormalized
values on top of them. Introducing a denormalized summary table for four
`COUNT(*)` queries that now hit real indexes would add write-path complexity
(keeping it in sync) for a read that's already cheap. Not done — would be
solving a problem the indexing fix already solved.

## Materialized views — real for ClickHouse, assessed for Postgres

`finance_lakehouse`'s ClickHouse materialized views (`docker-compose.yml`'s
init SQL, `core/api/src/finance_lakehouse.rs`) are real and already the
right tool for genuinely expensive cross-tenant financial aggregation.
For Postgres specifically: no current query justifies one — see
Denormalization above, same reasoning applies (indexed `COUNT(*)` is already
fast; a materialized view adds refresh-staleness complexity for no
measured benefit). Build one the day a real Postgres-side aggregate query
shows up in `pg_stat_statements` as consistently expensive, not before.

## Vertical scaling — documented, no code

`docker-compose.yml`'s `postgres` service has **no `deploy.resources`
limits at all** today — unlike most other services here (e.g. `control_plane`
gets `limits: {memory: 1g, cpus: "1.0"}`), Postgres is unconstrained,
relying entirely on host/Docker Desktop defaults. This is worth stating
plainly rather than leaving implicit: there is no current explicit ceiling
on Postgres's resource use, and no measured data yet on whether that's
generous or dangerously unbounded in production. Add to the DR runbook's
capacity-planning section as the real current baseline; revisit with actual
sizing once there's production load to measure against.
