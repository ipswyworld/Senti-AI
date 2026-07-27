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

**RTO**: dominated by restore time on the real data volume size at incident time
— not measured here since it scales with data volume; re-time this section after
the next drill run and record the actual number.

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

- No Postgres read replica / standby — a lost primary is a restore-from-backup
  event, not a failover event. RTO is therefore backup-restore time, which is
  unmeasured here (see §1).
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
