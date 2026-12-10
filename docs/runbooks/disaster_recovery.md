# Disaster Recovery Runbook

Grounded in the actual stack defined in [`docker-compose.yml`](../../docker-compose.yml)
and the resilience code already built into `core/` — not a generic template. Every
claim below points at a real file. If a claim here stops matching the code, fix the
claim, not the reader's trust in it.

## Scope

Five stateful dependencies can fail independently: Postgres, PgBouncer, Redis,
Kafka, and the outbound payment rails (M-Pesa/MoMo/Airtel — external, not
self-hosted). Each has a different real recovery story below. There is currently
**one** Postgres replica (no read replica / standby configured in
`docker-compose.yml` or `docker-compose.prod.yml`) — recovery for a lost primary
today means restore-from-backup, not failover. That's the single biggest RTO/RPO
gap this runbook has to be honest about (see "Known gaps" at the end).

## 1. Postgres — the system of record

**A-28 update (2026-12-10):** a self-contained restore drill that destroys the source and restores into a *new*
cluster, roles and RLS included, now exists and has been run: [restore_drill.md](restore_drill.md)
(`scripts/ops/restore_drill.sh`, measured RTO and an honest PITR inventory). It found that `pitr_drill.sh` below
restores without `ON_ERROR_STOP`, still reports PASSED on a row-count mismatch, and never exercises roles (they are
not in `pg_dump`); read the caveats there before relying on it. Backing out a bad migration:
[migration_rollback.md](migration_rollback.md).

**Real backup/restore drill already exists**: [`scripts/ops/pitr_drill.sh`](../../scripts/ops/pitr_drill.sh).
Run monthly (per its own header comment). It performs a real `pg_dump` →
AES-256-encrypted → checksummed backup, restores it into an isolated
`senti_pitr_test_*` database, and verifies row counts on five real financial
tables (`gl_journal_entries`, `payroll_runs`, `canonical_invoices`,
`canonical_payments`, `audit_chain_log`) match the source. Every run is logged
to `backup_audit_log`.

**In an actual primary-loss incident:**
1. Stop the app from writing further (scale `control_plane` etc. to 0, or rely on
   PgBouncer's connection refusal once Postgres is down — `pgbouncer` in
   `docker-compose.yml` sits in front of Postgres already, per #205).
2. Provision a fresh Postgres instance/volume.
3. Restore the most recent encrypted backup using the same decrypt→gunzip→`psql`
   pipeline `pitr_drill.sh` already proves works (lines 46–50 of that script) —
   don't improvise a new restore procedure during a live incident; reuse the
   drilled one.
4. Re-point `DATABASE_URL` (and PgBouncer's upstream) at the restored instance.
5. Run the five-table row-count check from `pitr_drill.sh` manually against
   production data before declaring the restore complete.

**RPO**: bounded by backup cadence (currently monthly drills — that is a *drill*
cadence, not a *production backup* cadence; confirm the actual production
`pg_dump`/WAL-archiving schedule separately, since this runbook only found the
drill script, not a running backup cron). **This is a real gap**: a monthly drill
proves restore *works*, it does not by itself give a tight RPO. Flag this to
whoever owns production backup scheduling.

`pitr_drill.sh` now **measures** the real RPO on every run rather than just
stating a target: `backup_audit_log.rpo_seconds` records the actual gap
between this backup and the previous completed one (STEP 1e). Query it
directly instead of guessing:
```sql
SELECT completed_at, rpo_seconds, rto_seconds, immutable
FROM backup_audit_log WHERE status IN ('completed','restored')
ORDER BY completed_at DESC LIMIT 10;
```
If `rpo_seconds` is regularly larger than the drill cadence implies, backups
are silently failing or running less often than assumed — that's the real
signal this column exists to surface.

**Capacity planning**: `docker-compose.yml`'s `postgres` service has no
`deploy.resources` limits at all today — unlike most other services here
(`control_plane` gets `limits: {memory: 1g, cpus: "1.0"}`), Postgres is
unconstrained, relying on host/Docker Desktop defaults. No measured sizing
data exists yet on whether that's generous or dangerously unbounded under
real load. See `docs/architecture/database_performance.md` for the fuller
DB/performance picture (indexing, read-replica routing plumbing added this
session via `AppState::pg_read`, query optimization via `pg_stat_statements`).

**RTO**: dominated by restore time on the real data volume size at incident time.
`pitr_drill.sh` now measures this directly (STEP 4b: wall-clock time from
isolated-DB creation through table-count verification) and records it as
`backup_audit_log.rto_seconds` on every drill run — read the last few rows
(query above) for the actual current number instead of an estimate; it will
grow over time as production data volume grows, so re-check it periodically
rather than treating one measurement as permanent.

**Immutability**: backups are protected against overwrite/delete (WORM) only
when the drill is run with `BACKUP_IMMUTABLE=true` — this applies a real GCS
Object Retention Lock or S3 Object Lock (COMPLIANCE mode, `BACKUP_IMMUTABLE_DAYS`
retention window, default 90) to the primary upload at write time, not just a
naming convention. Check `backup_audit_log.immutable`/`immutable_until` for
whether a given backup is actually locked — a compromised storage credential
cannot delete a backup where `immutable = TRUE` and `immutable_until` is still
in the future, which is the real ransomware/insider-threat defense this is
for. `BACKUP_IMMUTABLE` is not on by default because S3 Object Lock can only
be enabled on a bucket at creation time — confirm the target bucket supports
it before flipping this on in production.

**True cross-cloud redundancy**: `SECONDARY_STORAGE_BACKEND` (set to the
provider `STORAGE_BACKEND` isn't already using — e.g. primary `gcs`, secondary
`s3`) writes an independent second copy to a different cloud provider, not
just a different bucket on the same provider. Both `storage_path` and
`secondary_storage_path` are recorded per backup in `backup_audit_log`; a
restore should fail over to the secondary if the primary destination is
unreachable, rather than treating a primary-storage outage as a full DR event.

**Failover procedure (Phase 2, infra roadmap)**: with `AppState::pg_read` +
`DATABASE_URL_REPLICA` routing now real (`core/api/src/main.rs`,
`docs/architecture/database_performance.md`), once a real replica is
provisioned, primary failure recovery becomes:
1. Confirm the replica is caught up (check replication lag - a real replica
   provisioning step, not something this repo's code can verify on its own).
2. **Automated (task #322)**: `POST /api/v2/ops/failover/promote-replica`,
   restricted to staff with `superadmin`/`sre`/`cto` roles
   (`core/api/src/ops/failover.rs`), calls GCP Cloud SQL Admin API's real
   `instances.promoteReplica` REST method for `CLOUDSQL_REPLICA_INSTANCE`
   using the same GCE/GKE metadata-server ADC token pattern already used
   for GCS/KMS elsewhere in this repo - no separate credential to manage.
   The call is asynchronous on GCP's side; the response is the GCP
   Operation resource (`operation_id`/`operation_status`), not a completion
   guarantee - poll `sqladmin.googleapis.com/v1/projects/{p}/operations/{id}`
   or watch the Cloud SQL console until it reports `DONE` before proceeding
   to step 3. (For AWS RDS deployments, the equivalent
   `promote-read-replica` API call is not yet wired - only the GCP path is
   real today.)
3. Re-point `DATABASE_URL` (not `DATABASE_URL_REPLICA`) at the newly-promoted
   instance, and unset `DATABASE_URL_REPLICA` until a new replica exists
   downstream of it - `pg_read` safely falls back to cloning the primary pool
   when the env var is absent (see `main.rs`'s pool-construction comment), so
   this doesn't require a code change, just a config/redeploy step.
4. Run the five-table row-count check from `pitr_drill.sh` against the
   promoted instance before declaring it fully trusted.
5. Provision a new replica downstream of the promoted primary once traffic is
   stable, to restore read-scaling/failover capacity for next time.

**Capacity planning (task #334)**: `GET /api/v2/ops/capacity` (staff-only,
`core/api/src/observability/capacity.rs`) returns a real, live snapshot —
`pg_database_size`, active/max connection counts, and the 10 largest tables
via `pg_total_relation_size` — and persists it to `capacity_snapshots`.
Every call also computes real growth (`db_growth_bytes_30d`) against the
oldest snapshot within the trailing 30 days, so "are we running out of
room" has an actual measured answer instead of the previously-unmeasured
placeholder.
Step 2 is now a real, authenticated API call instead of a console click.
Steps 1, 3, 4, 5 remain manual/config actions by design - re-pointing
traffic and re-provisioning are exactly the kind of consequential,
hard-to-reverse decisions this project's own operating rules reserve for a
human, not full automation.

## 2. PgBouncer

Stateless connection pooler (`pgbouncer` service, `docker-compose.yml`) — holds
no data of its own. Recovery is just `docker compose up -d pgbouncer` /
container restart. Confirm its `pool_size` config still matches the connection
pool sizing raised in #204 (`main.rs`/`grpc_server.rs`) after any restore, so the
two don't drift out of sync.

## 3. Redis

Configured with `--maxmemory-policy allkeys-lru` and a persistent `redis-data`
volume (`docker-compose.yml:104`) — so a container restart recovers cached data
from the volume, but Redis here is explicitly a **cache**, not a system of
record (see `core/api/src/cache/redis_cache.rs`'s cache-aside pattern from #209).
**Real implication: Redis data loss is not a data-loss incident** — the
cache-aside pattern means every cached value has an authoritative source in
Postgres and just gets recomputed on next read. `GET /health`
(`core/api/src/api/handlers/health.rs`) already reports `"degraded"` (not
`"unhealthy"`) when Redis is down and Postgres is up, confirming this is
designed-for degraded-not-down behavior, not an assumption — see
`scripts/chaos/chaos_drill.sh`'s redis scenario, which drills this exact case.

**Recovery**: restart the container. No manual data reconstruction needed.

## 4. Kafka

Single-broker KRaft mode (`KAFKA_NODE_ID: 1`, replication factor 1 throughout —
`docker-compose.yml:119-147`), so there's no in-cluster redundancy today: this
node's `kafka-data` volume **is** the only copy of unconsumed topic data. Kafka
here is the audit/analytics sink (#207's real consumer,
`core/api/src/kafka/`) — off the request-serving critical path (confirmed by
`scripts/chaos/chaos_drill.sh`'s kafka scenario: `/health` should stay `"ok"`
with Kafka down, since nothing in the request path blocks on it).

**Recovery**: restart the container; the consumer resumes from its last
committed offset automatically (standard Kafka consumer-group behavior — no
custom checkpoint code needed here since offset tracking is Kafka-native).
**Real gap**: replication factor 1 means a lost volume (not just a restarted
container) loses unconsumed audit/analytics events permanently — there is no
redundant broker to recover from. Acceptable today because Kafka is a sink for
audit/analytics, not the audit-of-record (`audit_log` in Postgres, now
partitioned per #206, is the source of truth) — but flag this if Kafka's role
ever expands beyond that.

## 5. Payment rails (M-Pesa, MTN MoMo, Airtel Money)

External providers, not self-hosted — "recovery" here means the platform's own
resilience against *their* outages, not restoring a service we run.
`core/src/resilience.rs` (this session) gives every outbound call a 15s timeout
and wraps stk_push/b2c/status (M-Pesa), request_to_pay/transfer/status (MoMo),
and collect/status (Airtel) in a shared circuit breaker (5 consecutive failures
→ open for 60s). During a real provider outage: the breaker opens after the 5th
failure, further calls fail fast with a clear "circuit open" error instead of
piling up hung connections, and it self-tests again after 60s. No manual
intervention needed to recover once the provider itself recovers.

## Chaos drills

[`scripts/chaos/chaos_drill.sh`](../../scripts/chaos/chaos_drill.sh) (this
session) exercises the Redis and Kafka scenarios above against a real running
`docker compose` stack: stops the container, polls `GET /health` for the
expected degraded/stable state, restarts it, and confirms automatic recovery.
Postgres is deliberately excluded from this script (that's `pitr_drill.sh`'s
job — a backup/restore drill, not a live-outage drill, since killing the shared
primary DB in a dev/staging stack has no isolated blast radius). Run before any
change to `redis_cache.rs`, the Kafka consumer, or the health-check logic
itself, and periodically as a standing SRE practice alongside the monthly PITR
drill.

## Known gaps (honest, not hidden)

- No Postgres read replica / standby is actually PROVISIONED — a lost primary
  is still a restore-from-backup event, not a failover event, and RTO is still
  backup-restore time (unmeasured, see §1). What changed this session:
  `AppState::pg_read` (`core/api/src/main.rs`) and `DATABASE_URL_REPLICA` real
  connection-routing plumbing now exist and are already wired into the
  read-heavy admin dashboard endpoints - the moment a real replica instance is
  provisioned (an infra/ops action, not something buildable without cloud
  credentials), setting one env var starts actually using it for both read
  scaling and, with a real promotion runbook, failover - no handler code
  needs to change again. See `docs/architecture/database_performance.md`.
- Production backup *cadence* (as opposed to the drill script's monthly
  cadence) was not found in this repo — confirm separately with whoever owns
  the production backup cron/scheduler.
- Kafka is single-broker with replication factor 1 — acceptable given its role
  as an audit/analytics sink (not the audit-of-record), but worth revisiting if
  that role ever expands.
- This runbook and `chaos_drill.sh` were written by reading the real compose
  file and real resilience code, not run end-to-end against a live cluster in
  this session (no live infrastructure was available to run `docker compose`
  against here) — the next person to run `chaos_drill.sh` for real should
  correct anything that doesn't match observed behavior.
