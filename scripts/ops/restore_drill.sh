#!/usr/bin/env bash
# scripts/ops/restore_drill.sh -- end-to-end logical backup / restore drill on throwaway containers (A-28).
#
#   1. source:   fresh Postgres 16, every migration in migrations/ (same lexical psql loop as CI), the known
#                dataset in restore_drill_seed.sql; record data + schema fingerprints
#   2. backup:   pg_dumpall --globals-only --no-role-passwords (roles are cluster-wide and NOT in pg_dump)
#                + pg_dump -Fc of the database; copied off the container, sha256'd, encrypted with
#                AES-256-CBC/PBKDF2 like scripts/ops/pitr_drill.sh does, plaintext deleted
#   3. destroy:  the source container and its volume are removed
#   4. restore:  new container -> decrypt + checksum -> roles -> pg_restore --exit-on-error   (RTO clock runs here)
#   5. verify:   per-table exact row counts and content checksums identical; schema fingerprint identical
#                (tables, columns, indexes, constraints, RLS flags, every policy, grants, roles incl. app_user /
#                senti_rls_bypass); a tenant-scoped query logged in AS app_user returns exactly that tenant's rows,
#                no tenant -> no rows, cross-tenant insert rejected
#   6. negative control: delete one restored row and prove the verifier notices (the checks are not vacuous)
#
# Usage:  scripts/ops/restore_drill.sh [--keep] [--src-port 55432] [--dst-port 55434]
# Needs:  docker, bash, openssl. Linux, macOS, Git Bash. Exit 0 = PASS. Prints RTO.
# Touches nothing but the two containers it creates (label senti.drill=a28) and a temp dir it deletes.

set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
# shellcheck source=../db/_pg_docker_lib.sh
. "$ROOT/scripts/db/_pg_docker_lib.sh"

SRC_PORT=55432
DST_PORT=55434
KEEP=0
while [ $# -gt 0 ]; do
    case "$1" in
        --keep)     KEEP=1 ;;
        --src-port) SRC_PORT="$2"; shift ;;
        --dst-port) DST_PORT="$2"; shift ;;
        *) die "unknown argument $1" ;;
    esac
    shift
done

command -v openssl >/dev/null 2>&1 || die "openssl is required (backup encryption step)"
if command -v sha256sum >/dev/null 2>&1; then sha256() { sha256sum "$1" | cut -d' ' -f1; }
else sha256() { shasum -a 256 "$1" | cut -d' ' -f1; }; fi

SRC="a28-restore-src-$$"
DST="a28-restore-dst-$$"
WORK="$(mktemp -d "${TMPDIR:-/tmp}/a28-restore.XXXXXX")"
FAILS=0
CHECKS=0

# Throwaway encryption key for this run only: lives in this process's environment, never printed or written.
DRILL_BACKUP_KEY="$(rand_hex 32)"
export DRILL_BACKUP_KEY

cleanup() {
    if [ "$KEEP" = 1 ]; then log "--keep: leaving containers and $WORK"; else pg_cleanup_all; rm -rf "$WORK"; fi
}
trap cleanup EXIT

pass() { CHECKS=$((CHECKS+1)); log "  PASS  $*"; }
fail() { CHECKS=$((CHECKS+1)); FAILS=$((FAILS+1)); log "  FAIL  $*"; }

same_file() {  # same_file LABEL A B
    if cmp -s "$2" "$3"; then pass "$1"
    else fail "$1"; { diff "$2" "$3" | head -30 | sed "s/^/        /"; } || true; fi
}

# ---------------------------------------------------------------------------------------------------------------
T_ALL=$(now_ms)
log "== 1. source database"
t=$(now_ms)
pg_start "$SRC" "$SRC_PORT"
log "started $SRC ($PG_IMAGE, 127.0.0.1:$SRC_PORT) in $(fmt_ms $(( $(now_ms) - t )))"
t=$(now_ms)
pg_copy_migrations "$SRC" "$ROOT/migrations"
n=$(pg_apply_migrations "$SRC")
log "applied $n migrations in $(fmt_ms $(( $(now_ms) - t )))"
pg_apply_file "$SRC" "$ROOT/scripts/ops/restore_drill_seed.sql"
log "seeded the drill dataset (scripts/ops/restore_drill_seed.sql)"

psql_in "$SRC" -At -f - < "$ROOT/scripts/ops/restore_drill_verify.sql"   > "$WORK/src.data"
psql_in "$SRC" -At -f - < "$ROOT/scripts/db/schema_fingerprint.sql"      > "$WORK/src.schema"
log "source: $(grep -c '^count|' "$WORK/src.data") tables, $(awk -F'|' '/^count\|/ {s+=$3} END {print s}' "$WORK/src.data") rows," \
    "$(grep -c '^pol|' "$WORK/src.schema") RLS policies, $(grep -c '^rel|.*|rls=t|' "$WORK/src.schema") RLS-enabled tables"

# expected answers for the app_user check, computed as the owner with explicit WHERE clauses
expected_beta="$(psql_in "$SRC" -At -c "SELECT (SELECT count(*) FROM gl_journal_entries WHERE tenant_id = 'drill_beta') || '|' ||
                                              (SELECT count(*) FROM sales_invoices WHERE tenant_id = 'drill_beta') || '|' ||
                                              (SELECT sum(total_amount) FROM sales_invoices WHERE tenant_id = 'drill_beta')")"

log "== 2. backup"
t=$(now_ms)
docker exec "$SRC" sh -c "pg_dumpall -U '$PG_SUPERUSER' --globals-only --no-role-passwords > /tmp/globals.sql"
docker exec "$SRC" sh -c "pg_dump -U '$PG_SUPERUSER' -d '$PG_DB' -Fc -Z 6 -f /tmp/drill.dump"
docker cp "$SRC:/tmp/globals.sql" "$(hostpath "$WORK/globals.sql")" >/dev/null
docker cp "$SRC:/tmp/drill.dump"  "$(hostpath "$WORK/drill.dump")"  >/dev/null
DUMP_SHA="$(sha256 "$WORK/drill.dump")"
GLOB_SHA="$(sha256 "$WORK/globals.sql")"
DUMP_BYTES=$(wc -c < "$WORK/drill.dump" | tr -d ' ')
for f in drill.dump globals.sql; do
    openssl enc -aes-256-cbc -pbkdf2 -salt -pass env:DRILL_BACKUP_KEY -in "$WORK/$f" -out "$WORK/$f.enc"
    rm -f "$WORK/$f"
done
T_BACKUP=$(( $(now_ms) - t ))
log "pg_dump -Fc: $DUMP_BYTES bytes (sha256 ${DUMP_SHA:0:16}...), globals sha256 ${GLOB_SHA:0:16}..., encrypted, plaintext removed, $(fmt_ms $T_BACKUP)"

log "== 3. destroy the source"
pg_rm "$SRC"
if docker ps -a --format '{{.Names}}' | grep -qx "$SRC"; then die "source container still exists"; fi
log "removed $SRC and its volume"

log "== 4. restore into a fresh container  (RTO clock starts)"
T_RTO=$(now_ms)
pg_start "$DST" "$DST_PORT"
T_PROVISION=$(( $(now_ms) - T_RTO ))
t=$(now_ms)
for f in drill.dump globals.sql; do
    openssl enc -d -aes-256-cbc -pbkdf2 -pass env:DRILL_BACKUP_KEY -in "$WORK/$f.enc" -out "$WORK/$f"
done
[ "$(sha256 "$WORK/drill.dump")"  = "$DUMP_SHA" ] || die "dump checksum mismatch after decrypt"
[ "$(sha256 "$WORK/globals.sql")" = "$GLOB_SHA" ] || die "globals checksum mismatch after decrypt"
pass "decrypted backup matches its sha256"
# The fresh cluster already has its bootstrap superuser; every other role (app_user, senti_rls_bypass,
# senti_readonly) must exist before pg_restore replays GRANTs and CREATE POLICY ... TO app_user.
grep -v -E "^(CREATE|ALTER) ROLE \"?${PG_SUPERUSER}\"?( |;)" "$WORK/globals.sql" > "$WORK/globals.restore.sql"
docker cp "$(hostpath "$WORK/drill.dump")" "$DST:/tmp/drill.dump" >/dev/null
T_GLOBALS=$(( $(now_ms) - t ))

# Side check, excluded from the RTO: what a restore WITHOUT the roles does. Must fail on the missing app_user.
t_side=$(now_ms)
psql_in "$DST" -c "CREATE DATABASE roles_check" >/dev/null
if docker exec "$DST" pg_restore -U "$PG_SUPERUSER" -d roles_check --exit-on-error /tmp/drill.dump 2>"$WORK/noroles.err"; then
    fail "pg_restore without the globals dump succeeded (expected a missing-role error)"
else
    pass "without the globals dump pg_restore stops: $(grep -o 'role "[a-z_]*" does not exist' "$WORK/noroles.err" | head -1)"
fi
psql_in "$DST" -c "DROP DATABASE roles_check" >/dev/null
T_SIDE=$(( $(now_ms) - t_side ))

t=$(now_ms)
psql_in "$DST" -f - < "$WORK/globals.restore.sql" >/dev/null
T_GLOBALS=$(( T_GLOBALS + $(now_ms) - t ))
t=$(now_ms)
docker exec "$DST" pg_restore -U "$PG_SUPERUSER" -d "$PG_DB" --exit-on-error /tmp/drill.dump \
    || die "pg_restore failed"
T_RESTORE=$(( $(now_ms) - t ))
docker exec "$DST" rm -f /tmp/drill.dump
rm -f "$WORK/drill.dump" "$WORK/globals.sql"
log "provision $(fmt_ms $T_PROVISION), decrypt+roles $(fmt_ms $T_GLOBALS), pg_restore $(fmt_ms $T_RESTORE)"

log "== 5. verify"
t=$(now_ms)
psql_in "$DST" -At -f - < "$ROOT/scripts/ops/restore_drill_verify.sql" > "$WORK/dst.data"
psql_in "$DST" -At -f - < "$ROOT/scripts/db/schema_fingerprint.sql"   > "$WORK/dst.schema"
same_file "row counts identical on all $(grep -c '^count|' "$WORK/src.data") tables" \
    <(grep '^count|' "$WORK/src.data") <(grep '^count|' "$WORK/dst.data")
same_file "content checksums identical on $(grep -c '^sum|' "$WORK/src.data") key tables" \
    <(grep '^sum|' "$WORK/src.data") <(grep '^sum|' "$WORK/dst.data")
same_file "schema fingerprint identical ($(wc -l < "$WORK/src.schema" | tr -d ' ') lines: RLS flags, $(grep -c '^pol|' "$WORK/src.schema") policies, grants, indexes, constraints, roles)" \
    "$WORK/src.schema" "$WORK/dst.schema"
for r in app_user senti_rls_bypass; do
    if grep -q "^role|$r|" "$WORK/dst.schema"; then pass "role $r exists after restore: $(grep "^role|$r|" "$WORK/dst.schema" | cut -d'|' -f3-4)"
    else fail "role $r missing after restore"; fi
done

# tenant-scoped reads as app_user (a real login, so LOGIN from migration 123 survived too)
got_beta="$(psql_as "$DST" app_user -At -c "SET app.tenant_id = 'drill_beta';
    SELECT (SELECT count(*) FROM gl_journal_entries) || '|' || (SELECT count(*) FROM sales_invoices) || '|' ||
           (SELECT sum(total_amount) FROM sales_invoices)" | tail -1)"
if [ "$got_beta" = "$expected_beta" ]; then pass "app_user with app.tenant_id=drill_beta sees only beta: journals|invoices|total = $got_beta"
else fail "app_user tenant query: got '$got_beta', expected '$expected_beta'"; fi

got_none="$(psql_as "$DST" app_user -At -c "SELECT count(*) FROM gl_journal_entries" | tail -1)"
if [ "$got_none" = "0" ]; then pass "app_user without a tenant sees 0 journal entries"
else fail "app_user without a tenant sees $got_none journal entries"; fi

if psql_as "$DST" app_user -c "SET app.tenant_id = 'drill_beta';
       INSERT INTO sales_invoices (tenant_id, customer_name) VALUES ('drill_alpha', 'cross-tenant write')" >/dev/null 2>"$WORK/xt.err"; then
    fail "app_user in drill_beta could insert a drill_alpha invoice"
else
    pass "app_user cross-tenant insert rejected ($(grep -o 'new row violates[^"]*' "$WORK/xt.err" | head -1))"
fi
T_VERIFY=$(( $(now_ms) - t ))
RTO_MS=$(( $(now_ms) - T_RTO - T_SIDE ))
log "verification $(fmt_ms $T_VERIFY)"

log "== 6. negative control (the verifier must catch a lost row)"
psql_in "$DST" -c "DELETE FROM gl_journal_lines WHERE line_id = (SELECT min(line_id::text)::uuid FROM gl_journal_lines)" >/dev/null
psql_in "$DST" -At -f - < "$ROOT/scripts/ops/restore_drill_verify.sql" > "$WORK/tampered.data"
if cmp -s "$WORK/src.data" "$WORK/tampered.data"; then
    fail "verifier did NOT notice a deleted gl_journal_lines row"
else
    pass "verifier flags the deleted row: $(diff "$WORK/src.data" "$WORK/tampered.data" | grep '^>' | tr '\n' ' ')"
fi

log "== summary"
log "backup $(fmt_ms $T_BACKUP) | dump $DUMP_BYTES bytes | migrations+seed source: $(grep -c '^count|' "$WORK/src.data") tables"
log "RTO (fresh container -> restored and verified): $(fmt_ms $RTO_MS)" \
    "= provision $(fmt_ms $T_PROVISION) + decrypt/roles $(fmt_ms $T_GLOBALS) + pg_restore $(fmt_ms $T_RESTORE) + verify $(fmt_ms $T_VERIFY)"
log "total drill wall clock $(fmt_ms $(( $(now_ms) - T_ALL )))   checks=$CHECKS failed=$FAILS"
if [ "$FAILS" -eq 0 ]; then log "RESULT: PASS"; else log "RESULT: FAIL"; exit 1; fi
