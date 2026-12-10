# Database restore drill and point-in-time recovery

What a restore of the senti_v2 Postgres database actually takes, proven on throwaway containers, and an honest
account of what point-in-time recovery exists today. Companion to [disaster_recovery.md](disaster_recovery.md)
(incident flow) and [migration_rollback.md](migration_rollback.md) (backing out a bad migration).

## 1. The drill: `scripts/ops/restore_drill.sh`

```bash
scripts/ops/restore_drill.sh            # Linux, macOS, Git Bash; needs docker + openssl; exit 0 = PASS
scripts/ops/restore_drill.sh --keep     # leave the containers and work dir for inspection
```

It touches nothing but two containers it creates (`a28-restore-src-<pid>` on 127.0.0.1:55432 and
`a28-restore-dst-<pid>` on 127.0.0.1:55434, label `senti.drill=a28`) and a temp directory, and removes all of them
on exit, pass or fail. No psql on the host; every command runs inside the containers. The superuser password and
the backup encryption key are random per run and never printed.

| Step | What happens |
|---|---|
| 1. Source | fresh `postgres:16-alpine`; every file in `migrations/` applied in lexical order with `ON_ERROR_STOP=1` (the CI loop); the known dataset in [`restore_drill_seed.sql`](../../scripts/ops/restore_drill_seed.sql): 3 tenants with different volumes, 12 GL accounts, 10 balanced journals / 20 lines, 7 issued sales invoices / 14 lines, 6 ERP invoices |
| 2. Backup | `pg_dumpall --globals-only --no-role-passwords` (roles) + `pg_dump -Fc -Z 6` (database); copied out of the container, sha256 recorded, encrypted AES-256-CBC/PBKDF2 (as `pitr_drill.sh` does), plaintext deleted |
| 3. Destroy | the source container and its volume are removed |
| 4. Restore (RTO clock) | new container, decrypt, sha256 check, roles, `pg_restore --exit-on-error` |
| 5. Verify | exact `count(*)` of every table identical; md5 over every row of the 8 key money/tenant tables identical; the full schema fingerprint ([`schema_fingerprint.sql`](../../scripts/db/schema_fingerprint.sql): RLS flags, every policy, every grant, indexes, constraints, triggers, functions, roles) identical; logged in **as app_user**, `app.tenant_id = drill_beta` returns exactly beta's journals, invoices and invoice total, no tenant returns 0 rows, a cross-tenant insert is rejected by the policy |
| 6. Negative control | one restored journal line is deleted and the verifier must report it, so a PASS cannot come from a check that compares nothing |

### Why the roles step is not optional

`app_user`, `senti_rls_bypass` and `senti_readonly` are created by migration `20250100000013`, but roles belong to
the Postgres *cluster*, not the database, and `pg_dump` never contains them. Restoring a `pg_dump` into a new
cluster without them fails at the first `GRANT ... TO app_user` / `CREATE POLICY ... TO app_user` (with
`--exit-on-error`), or, without that flag, "succeeds" with every grant and policy silently missing, which leaves
the restored database open (no RLS policies) or unusable for the RLS pool. Always restore
`pg_dumpall --globals-only` first. On managed Postgres (RDS, Cloud SQL) use `--no-role-passwords`: the provider
does not let you read password hashes, and the app_user password is set by operations
(`ALTER ROLE app_user PASSWORD ...`, see migration 123) after the restore anyway.

### Ownership matters for RLS

Restore as the same owner role (no `--no-owner`), or make sure the restoring role ends up owning the tables only
if that is what production does: the table owner bypasses row-level security, so a restore that changes ownership
changes who is subject to the policies.

## 2. Results

**Run 2026-12-10, 18:26-18:33 UTC**, Windows 11 + Git Bash + Docker Desktop, `postgres:16-alpine`, a shared
and heavily loaded workstation (six other agents building at the same time), so read the timings as an upper
bound for this data size, not a benchmark. Command: `scripts/ops/restore_drill.sh`. **RESULT: PASS, 11/11 checks.**

| Phase | Measured |
|---|---|
| Source container start | 46.7s |
| Apply 126 migrations (in-container psql loop) | 79.1s |
| Source after seed | 330 tables, 1,014 rows in total (including reference data the migrations insert), 560 RLS policies, schema fingerprint 8,113 lines |
| Backup (globals + `pg_dump -Fc -Z 6`, copy out, sha256, encrypt) | 17.1s, dump 1,540,951 bytes |
| Destroy source container + volume | 7s |
| **RTO: fresh container to restored and verified** | **171.3s** = provision 35.7s + decrypt/checksum/roles 6.8s + `pg_restore` 88.3s + verification 33.7s |
| Total drill wall clock | 434.6s |

Checks that passed:
- decrypted dump and globals match the sha256 taken at backup time;
- side check (excluded from RTO): `pg_restore --exit-on-error` into a database without the globals stops with
  `role "app_user" does not exist`, which shows the roles step is required;
- exact row counts identical on all 330 tables;
- md5 content checksums identical on the 8 key tables (tenants, gl_accounts, gl_journal_entries, gl_journal_lines,
  sales_invoices, sales_invoice_lines, sales_invoice_counters, canonical_invoices);
- full schema fingerprint identical (8,113 lines: 560 policies, RLS flags, every ACL, indexes, constraints,
  triggers, functions, roles);
- `app_user` exists with `LOGIN` (migration 123) and is not superuser; `senti_rls_bypass` exists;
- logged in as app_user with `app.tenant_id = drill_beta`: journals|invoices|invoice total = `3|2|1940.00`,
  exactly beta's rows (the source has 10 journals and 7 invoices across 3 tenants);
- app_user with no tenant set sees 0 journal entries;
- app_user in drill_beta inserting a drill_alpha invoice is rejected (`new row violates row-level security policy`);
- negative control: after deleting one restored journal line the verifier reports `count|gl_journal_lines|19`
  and a different checksum.

`pg_restore` time is dominated by the schema (330 tables with their indexes and constraints, 560 policies), not
by data; for production, add the time to restore the real data volume (scale with the dump size, use
`pg_restore -j N` to parallelise) and re-run the drill against a production-sized copy to get a real number.

## 3. Production backups: what exists today

Found by reading the repository, not by inspecting a live environment (none was reachable from here):

| Where | Backup | PITR |
|---|---|---|
| `docker-compose.yml` / `docker-compose.prod.yml` | **None.** No backup service, no cron container, no volume snapshot. The `postgres` service runs image defaults: `wal_level=replica`, `archive_mode=off`, no `archive_command` | **No.** WAL is recycled, never archived |
| `scripts/ops/pitr_drill.sh` | A manual/"monthly" logical `pg_dump` (plain SQL) → gzip → openssl → optional GCS/S3 upload, logged to `backup_audit_log`. Nothing in the repo schedules it | **No**, despite the name: it is a logical dump. Its target-time argument is only printed |
| Terraform `providers/gcp` (Cloud SQL, `REGIONAL`) | `backup_configuration { enabled = true }`, daily at 03:00 | **Yes**: `point_in_time_recovery_enabled = true` (provider default 7 days of transaction logs, 7 retained backups) |
| Terraform `providers/aws` (RDS) | `backup_retention_period = 7`, window 03:00-04:00, final snapshot on delete, `deletion_protection` | **Yes**: RDS PITR is on whenever retention > 0 (any second in the last 7 days, typically up to ~5 minutes ago) |
| Terraform `providers/azure` (Flexible Server) | `backup_retention_days = 7`, `geo_redundant_backup_enabled = true` | **Yes**, within 7 days (service feature) |
| Terraform `providers/digitalocean` | managed cluster, no backup settings in the file | Provider default only, not verified here |
| Terraform `providers/hetzner` | no managed database: Postgres would be self-hosted | **No**, unless set up as in section 4b |
| Terraform `providers/oracle` | `oci_database_autonomous_database`, commented "PostgreSQL-compatible" | Not applicable: Autonomous Database is Oracle Database, not Postgres. The comment is wrong; senti_v2's migrations do not run there |

**Gaps, stated plainly:**
- Which provider production actually runs on is not recorded in the repo. If production is the compose stack on a
  VM (or Hetzner), there is **no backup at all** unless someone runs `pitr_drill.sh` by hand, and **no PITR**.
  RPO is then "since the last manual dump".
- `pitr_drill.sh`'s restore pipes plain SQL into `psql` **without `ON_ERROR_STOP`**, so a restore that fails half
  way still continues; a row-count `MISMATCH` is logged but the script still ends with "PITR drill PASSED"; and it
  restores into the *same* cluster, so it never notices that roles are missing from the dump. Its checks are
  table counts on five tables only. `restore_drill.sh` closes these for the drill itself; `pitr_drill.sh` should
  get `ON_ERROR_STOP=1`, exit non-zero on mismatch, and a globals dump (not done here: out of this task's scope).
- 7 days of PITR on the managed providers: a corruption noticed after a week can only be repaired from older
  logical dumps, and none are scheduled.
- No restore has been timed against production-sized data. The RTO below is for a near-empty database (schema
  dominates); restore time grows with data, roughly with the dump size.

## 4. How point-in-time recovery works (and what to do)

PITR = a physical base backup + every WAL segment written since. Replaying WAL up to a chosen timestamp rebuilds
the database exactly as it was at that moment (for example one second before a bad migration or a mistaken
`DELETE`). It always restores a whole cluster (all databases, roles included) into a **new** instance; you then
verify and either cut over or copy the needed rows back.

### 4a. Managed Postgres (what the Terraform configures)

| Provider | Restore to a point in time (always into a new instance) |
|---|---|
| GCP Cloud SQL | `gcloud sql instances clone senti-postgres-<env> senti-pitr-<date> --point-in-time '2026-12-10T08:59:59Z'` |
| AWS RDS | `aws rds restore-db-instance-to-point-in-time --source-db-instance-identifier senti-postgres-<env> --target-db-instance-identifier senti-pitr-<date> --restore-time 2026-12-10T08:59:59Z` (re-apply the security group / subnet group / parameter group: they are not copied) |
| Azure Flexible Server | `az postgres flexible-server restore --resource-group <rg> --name senti-pitr-<date> --source-server <server> --restore-time 2026-12-10T08:59:59Z` |

Then, on the new instance: set the app_user password, run `scripts/ops/restore_drill_verify.sql` and
`scripts/db/schema_fingerprint.sql` (compare against the last known-good outputs), run the tenant-scoped app_user
check from `restore_drill.sh` step 5, point a staging API at it, and only then re-point `DATABASE_URL`,
`DATABASE_URL_APP` and PgBouncer. Untested so far: none of these commands has been run against a real instance of
this project.

### 4b. Self-hosted Postgres (compose stack, Hetzner): what would have to be added

Nothing below is configured today.
1. `postgresql.conf`: `wal_level = replica`, `archive_mode = on`,
   `archive_command` pushing each segment off the host (pgBackRest or WAL-G to S3/GCS; a local directory is not a
   backup), `archive_timeout = 60` to bound RPO to about a minute on a quiet database.
2. A nightly base backup (`pgbackrest backup` / `wal-g backup-push`) and retention (for example 14 days), with
   the same encryption and off-box rules `pitr_drill.sh` already applies to dumps.
3. Restore: stop, empty the data directory, `pgbackrest restore --type=time --target='2026-12-10 08:59:59+00'`
   (or restore the base backup and set `restore_command` + `recovery_target_time`, create `recovery.signal`),
   start, let it replay, check, then `SELECT pg_wal_replay_resume()` / promote.
4. Alert when archiving fails (`pg_stat_archiver.failed_count`, `last_archived_time` older than a few minutes),
   or PITR silently stops working.
5. Keep running `restore_drill.sh` (logical) monthly in CI or by hand in addition: it is the one check that the
   *schema and RLS* survive a restore into a new cluster; physical PITR does not exercise that path.

## 5. Running a real restore during an incident (logical backup)

1. New instance/container on Postgres 16 (same major version or newer than the dump).
2. `psql -v ON_ERROR_STOP=1 -f globals.sql` (minus the line creating the bootstrap superuser, as the drill does).
3. `pg_restore -d <db> --exit-on-error -j 4 backup.dump` (`-j` parallel restore needs the custom/directory format,
   another reason to prefer `-Fc` over the plain SQL `pitr_drill.sh` writes).
4. Verify with `restore_drill_verify.sql` + `schema_fingerprint.sql` against the outputs saved at backup time (or
   at least the five-table count check from `disaster_recovery.md`), and the app_user tenant check.
5. Set the app_user password, then re-point the app.
