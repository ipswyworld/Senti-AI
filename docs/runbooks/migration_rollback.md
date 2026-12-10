# Migration rollback runbook

How to back out a bad database migration without making the incident worse. Written for senti_v2 as it is
today: forward-only SQL files in [`migrations/`](../../migrations/), applied in lexical order with
`psql -v ON_ERROR_STOP=1 -f` (the loop in `.github/workflows/ci.yml`, "Apply migrations"; the compose `postgres`
service runs the same files through `/docker-entrypoint-initdb.d` on an empty volume only). There is no migration
runner in the application and no ledger table in a fresh database: nothing records which files a given database
has had, except the schema itself. Down scripts for the most recent risky migrations (119 to 124) live in
[`migrations_rollback/`](../../migrations_rollback/), separate from the forward files so that no tool that globs
`migrations/*.sql` (CI, initdb, `sqlx migrate`) ever picks them up.

Related: [restore drill and PITR notes](restore_drill.md), [disaster recovery](disaster_recovery.md).

## 1. Decide: forward fix, down script, or restore

Work down this list and stop at the first option that fits.

1. **Forward fix (default).** Write a new migration `2025010100NNNN_fix_....sql` that corrects the problem, review
   it like any other, apply it the normal way. History stays linear, every environment converges through the same
   files, and nothing that ran is "un-run". Use this whenever the database is still serving correctly enough to
   wait for a reviewed fix (wrong policy, missing grant, missing index, bad default, wrong data in a few rows).
2. **Down script.** Acceptable only when all of these hold:
   - the migration is the newest one applied, or you roll back everything newer first (strict reverse order);
   - it is causing an active incident (errors, outage, a security hole it opened) and a forward fix is not ready;
   - its down script exists in `migrations_rollback/`, and that script passed `scripts/db/test_migration_rollbacks.sh`;
   - the down script does not destroy data that matters, or that data is backed up and verified first
     (121's guard enforces this for sales invoices);
   - the application version that needs the migration is rolled back first (see section 3).
3. **Restore from backup / PITR.** When data was destroyed or corrupted by the migration (a bad `UPDATE`/`DELETE`,
   a dropped column), no down script can bring it back. Restore the pre-migration backup into a *new* instance,
   copy the affected rows back, or cut over to the restored instance. See [restore_drill.md](restore_drill.md).

A down script is itself a schema change on production. It gets the same care as a forward migration: reviewed,
run in a transaction, preceded by a backup, followed by verification.

## 2. Before every production migration (so a rollback is possible at all)

1. **Backup immediately before.** Logical, custom format, plus roles (roles are cluster-wide and pg_dump does not
   include them):
   ```bash
   pg_dumpall "$ADMIN_URL" --globals-only --no-role-passwords > pre_<version>_globals.sql
   pg_dump    "$DATABASE_URL" -Fc -Z 6 -f pre_<version>.dump
   pg_restore --list pre_<version>.dump > /dev/null && sha256sum pre_<version>.dump   # readable + checksum
   ```
   On a managed instance also note the exact UTC time (or take an on-demand snapshot): PITR to "one second before
   the migration" is the fallback when the logical dump is too slow to restore (see restore_drill.md, section 4).
   For a huge database, at least dump the tables the migration touches (`pg_dump -Fc -t <table> ...`).
2. **Run the pre-migration capture if the migration has one** (`migrations_rollback/capture_before_<version>.sql`).
   Data-only migrations cannot be reversed without it (120).
3. **Fingerprint the schema** so the rollback can be checked against reality, not memory:
   ```bash
   psql "$DATABASE_URL" -X -At -v ON_ERROR_STOP=1 -f scripts/db/schema_fingerprint.sql > fp_before_<version>.txt
   ```
4. Apply the migration with `ON_ERROR_STOP=1` (each file either completes or, for the files wrapped in a
   transaction, rolls back; files that are not wrapped can stop half way, see "Partial failure" below).
5. Fingerprint again (`fp_after_<version>.txt`) and keep both files with the change record.

## 3. Order of operations with the application deploy

Expand/contract: the database must always be compatible with both the app version running now and the one being
deployed.

**Deploying:** migration first, then the app that needs it. A migration that only adds (tables, columns,
policies, grants) is safe to run under the old app.

**Rolling back:**
1. Roll back the application first, to the version that does not need the migration (`scripts/deploy/`
   blue/green or canary switch, or the previous image tag). Confirm it is healthy.
2. Only then run the down script. Running it under the new app turns an app bug into an outage (for example,
   dropping 121's tables while the invoicing handlers are live, or 123's `NOLOGIN` while `DATABASE_URL_APP`
   connects as app_user).
3. If the migration was a security fix (119, 122, 124), rolling it back re-opens the hole. Get an explicit
   decision from the owner, time-box it, and keep the forward fix as the actual remedy.

**Partial failure** (the forward file stopped half way): the files that are wrapped in `BEGIN; ... COMMIT;` or a
single `DO` block roll back on their own. The others (119, 121, 124 are plain multi-statement files) can leave
some statements applied. All down scripts here are written with `IF EXISTS` guards, so running the down script
for a half-applied migration is safe and lands on the pre-migration state. Then fix the forward file and re-run
it; every forward file from 119 to 124 is idempotent (proven below).

## 4. Running a down script

```bash
# 0. app already rolled back (section 3), backup taken (section 2)
psql "$DATABASE_URL" -X -At -v ON_ERROR_STOP=1 -f scripts/db/schema_fingerprint.sql > fp_before_rollback.txt
# 1. newest first, one file at a time, stop on the first error (each down script is one transaction)
psql "$DATABASE_URL" -X -v ON_ERROR_STOP=1 -f migrations_rollback/20250101000124_app_user_grants_and_policy_pairs.down.sql
# 2. verify: the schema must now equal the fingerprint taken before the forward migration
psql "$DATABASE_URL" -X -At -v ON_ERROR_STOP=1 -f scripts/db/schema_fingerprint.sql > fp_after_rollback.txt
diff fp_before_<version>.txt fp_after_rollback.txt && echo "rollback verified"
```
Run as the role that owns the tables (the same role that applied the migrations). `ALTER ROLE` in 123's down
needs `CREATEROLE` or superuser. If `_sqlx_migrations` exists (a database migrated with `sqlx migrate`), each down
script also deletes its own version row so the ledger stays truthful.

After the rollback: watch the API error rate and `GET /health`, run `tests/security/rls_isolation.py` if a policy
or grant changed, and record what was rolled back, why, and the fingerprint diff in the incident notes.

## 5. Down scripts for 119 to 124

| Version | What the forward file does | Down script restores | Not reversible / risk |
|---|---|---|---|
| 119 `ontology_rls_and_uniqueness` | app_user PERMISSIVE policy on `kg_entities`/`kg_relationships`; dedupes `kg_relationships` and adds `uq_kg_relationships_edge`; RLS + 3 policies on `bank_statement_lines`; table grants | drops the policies and the unique index, disables RLS on `bank_statement_lines`, revokes the grants 119 added | The duplicate `kg_relationships` rows 119 deleted are gone (they were duplicates). Re-opens `bank_statement_lines` to all tenants for app_user |
| 120 `studio_agents_personal_namespace` | data only: deactivates studio agents under the shared tenant `personal` | reactivates exactly the rows recorded by `capture_before_20250101000120.sql`; without the capture it changes nothing and warns | Postgres does not record which rows an `UPDATE` changed. Production already ran 120 without a capture, so there the only source is the pre-migration backup. Reactivation re-creates the A-63 cross-user exposure |
| 121 `sales_invoicing_and_receipts` | creates `sales_invoices`, `sales_invoice_lines`, `sales_invoice_payments`, `sales_invoice_counters`, `receipt_deliveries` with RLS | drops the five tables | Destroys issued tax invoices and payments. Refuses while any row exists unless `senti.rollback_allow_data_loss=on`. Never drop issued invoices to renumber them (KRA: no gaps) |
| 122 `rls_close_app_user_gaps` | RESTRICTIVE tenant policy on `service_accounts`, `flag_evaluations` | drops those two policies | Re-opens both tables across tenants for app_user |
| 123 `app_user_login` | `ALTER ROLE app_user LOGIN` | `ALTER ROLE app_user NOLOGIN` | Cluster-wide (every database on the server). Breaks the `DATABASE_URL_APP` pool if it is in use |
| 124 `app_user_grants_and_policy_pairs` | DML on all tables + sequences and default privileges for app_user; app_user PERMISSIVE policy on tables that only had a RESTRICTIVE one; `tenant_members_scope` replaces `tenant_members_self_access` | revokes exactly the grants 124 added (list derived from the fingerprint diff, see the file), removes the default privileges, drops the PERMISSIVE policies 124 created, restores `tenant_members_self_access` | The grant list is exact for a database built from these migrations. If someone granted app_user something by hand on production, compare `fp_before_124` first. Tables created after 124 (125+) inherit the default privileges and are not touched |

## 6. Test results

**Run 2026-12-10, 18:17-18:25 UTC**, `scripts/db/test_migration_rollbacks.sh` on throwaway `postgres:16-alpine`
containers (Windows 11 + Git Bash + Docker Desktop, loaded shared machine). **RESULT: PASS, 30/30 checks, 524.7s.**

Setup: fresh database, the 119 migration files up to `20250101000118` applied (68.2s), one personal-tier and one
normal studio agent inserted, the 120 pre-migration capture taken. Then for each version, with the schema
fingerprint (about 8,000 lines) compared byte for byte:

| Version | forward x2 = x1 | down = pre-state | down x2 = x1 | forward after down = forward | extra | time |
|---|---|---|---|---|---|---|
| 119 | PASS | PASS | PASS | PASS | | 32.8s |
| 120 | PASS | PASS (captured row reactivated) | PASS | PASS | | 34.0s |
| 121 | PASS | PASS | PASS | PASS | down refuses while `sales_invoices` has a row: PASS; down with `senti.rollback_allow_data_loss=on`: PASS, lands on pre-state | 64.7s |
| 122 | PASS | PASS | PASS | PASS | | 39.1s |
| 123 | PASS | PASS | PASS | PASS | | 24.9s |
| 124 | PASS | PASS | PASS | PASS | | 65.3s |

- Full chain: down 124, 123, 122, 121, 120, 119 lands exactly on the pre-119 fingerprint (PASS), and forward
  119..124 lands exactly on the post-124 fingerprint (PASS), 53.5s.
- The schema reached by all that forward/down/forward is identical to a second fresh database that simply applied
  every migration in order (PASS), so the round trips leave nothing behind.

What the first runs caught (fixed before the passing run): 119's down revoked too much (app_user already had
SELECT/INSERT/UPDATE on the three tables before 119; only DELETE was new), and a blanket 124 down left 109
policies and 311 relation grants behind. The 124 down script now carries the exact lists derived from the
fingerprint diff. Writing a down script from reading the forward file alone was wrong twice out of six; run the
test.

Note: while this ran, another change added `20250101000125_agent_missions.sql`. The rollback test covers 119 to
124 only (by version), the restore drill applied all 126 files. 125 needs its own down script (section 7) before
124 can be rolled back in strict order on a database that has 125.

## 7. Adding a down script for a new migration

1. Write `migrations_rollback/<version>_<name>.down.sql`: one transaction, every statement guarded (`IF EXISTS`,
   `to_regclass`), a header that says what it cannot restore and what it re-exposes, the `_sqlx_migrations` guard.
2. If the forward file changes data, add `capture_before_<version>.sql` and make the down script read it.
3. Add the version to `ROLLBACK_VERSIONS` (or the default list) in `scripts/db/test_migration_rollbacks.sh` and run
   it. It must print `RESULT: PASS`: forward twice = once, down restores the exact pre-migration fingerprint, down
   twice = once, forward after down = forward, and the full reverse chain lands where it started.
