#!/usr/bin/env bash
# scripts/db/test_migration_rollbacks.sh -- prove every down script in migrations_rollback/ really undoes its
# forward migration, and that both directions are idempotent.
#
# For each version V (default: 119..124, oldest first) on a throwaway Postgres 16 migrated to V-1:
#   fp0 = fingerprint                         (scripts/db/schema_fingerprint.sql)
#   forward V            -> fp1
#   forward V again      -> must equal fp1    (forward is idempotent)
#   down V               -> must equal fp0    (down really undoes it)
#   down V again         -> must equal fp0    (down is idempotent)
#   forward V            -> must equal fp1    (re-apply after rollback works)
# Then the whole chain: down newest..oldest must land on the pre-119 fingerprint, and forward oldest..newest on the
# post-124 one. Migration 121's data-loss guard is checked too (down must refuse while sales rows exist).
#
# Usage:  scripts/db/test_migration_rollbacks.sh [--keep] [--port 55433]
# Needs:  docker, bash. Linux, macOS or Git Bash. Exit 0 = all checks passed.

set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
# shellcheck source=_pg_docker_lib.sh
. "$ROOT/scripts/db/_pg_docker_lib.sh"

PORT=55433
KEEP=0
while [ $# -gt 0 ]; do
    case "$1" in
        --keep) KEEP=1 ;;
        --port) PORT="$2"; shift ;;
        *) die "unknown argument $1" ;;
    esac
    shift
done

MIG_DIR="$ROOT/migrations"
DOWN_DIR="$ROOT/migrations_rollback"
FP_SQL="$ROOT/scripts/db/schema_fingerprint.sql"
VERSIONS="${ROLLBACK_VERSIONS:-20250101000119 20250101000120 20250101000121 20250101000122 20250101000123 20250101000124}"

C="a28-rollback-$$"
WORK="$(mktemp -d "${TMPDIR:-/tmp}/a28-rollback.XXXXXX")"
FAILS=0
CHECKS=0

cleanup() {
    if [ "$KEEP" = 1 ]; then log "--keep: leaving container $C and $WORK"; else pg_cleanup_all; rm -rf "$WORK"; fi
}
trap cleanup EXIT

fwd_file()  { ls "$MIG_DIR"/"$1"_*.sql 2>/dev/null | head -1; }
down_file() { ls "$DOWN_DIR"/"$1"_*.down.sql 2>/dev/null | head -1; }

fingerprint() { psql_in "$C" -At -f - < "$FP_SQL" > "$WORK/$1.fp"; }

# expect_same LABEL A B
expect_same() {
    CHECKS=$((CHECKS+1))
    if cmp -s "$WORK/$2.fp" "$WORK/$3.fp"; then
        log "  PASS  $1"
    else
        FAILS=$((FAILS+1))
        log "  FAIL  $1  (fingerprint diff, < expected  > actual)"
        { diff "$WORK/$2.fp" "$WORK/$3.fp" | head -40 | sed "s/^/        /"; } || true
    fi
}

expect_true() {  # expect_true LABEL CMD...
    local label="$1"; shift
    CHECKS=$((CHECKS+1))
    if "$@"; then log "  PASS  $label"; else FAILS=$((FAILS+1)); log "  FAIL  $label"; fi
}

apply_fwd()  { pg_apply_file "$C" "$(fwd_file "$1")"; }
apply_down() { pg_apply_file "$C" "$(down_file "$1")"; }

# ---------------------------------------------------------------------------------------------------------------
for v in $VERSIONS; do
    [ -n "$(fwd_file "$v")" ]  || die "no forward migration for $v in $MIG_DIR"
    [ -n "$(down_file "$v")" ] || die "no down script for $v in $DOWN_DIR"
done
FIRST="$(echo "$VERSIONS" | awk '{print $1}')"
PREV=$(( FIRST - 1 ))

T0=$(now_ms)
log "starting throwaway $PG_IMAGE as $C on 127.0.0.1:$PORT"
pg_start "$C" "$PORT"
pg_copy_migrations "$C" "$MIG_DIR"
log "applying migrations up to $PREV"
n=$(pg_apply_migrations "$C" 0 "$PREV")
log "applied $n migrations in $(fmt_ms $(( $(now_ms) - T0 )))"

# Rows the data-changing migrations act on: a personal-tier studio agent (120 deactivates it) and a normal one.
psql_in "$C" <<'SQL'
INSERT INTO studio_agents (tenant_id, agent_key, display_name) VALUES
    ('personal', 'drill-personal-agent', 'Drill personal agent'),
    ('t_drill', 'drill-tenant-agent', 'Drill tenant agent');
SQL

# The pre-migration capture the runbook asks for before 120 (docs/runbooks/migration_rollback.md); 120's down
# script uses it to know which rows to reactivate.
psql_in "$C" -f - < "$DOWN_DIR/capture_before_20250101000120.sql" >/dev/null

fingerprint base
cp "$WORK/base.fp" "$WORK/chain_pre.fp"

for v in $VERSIONS; do
    log "== $v  $(basename "$(fwd_file "$v")")"
    t=$(now_ms)
    fingerprint "${v}_pre"
    apply_fwd "$v";  fingerprint "${v}_post"
    if cmp -s "$WORK/${v}_pre.fp" "$WORK/${v}_post.fp"; then
        log "  NOTE  forward $v changed nothing in the fingerprint"
    fi
    apply_fwd "$v";  fingerprint "${v}_post2";  expect_same "forward twice is idempotent"           "${v}_post" "${v}_post2"

    if [ "$v" = 20250101000121 ]; then
        psql_in "$C" -c "INSERT INTO sales_invoices (tenant_id, customer_name) VALUES ('t_drill', 'Guard test')" >/dev/null
        CHECKS=$((CHECKS+1))
        if pg_apply_file "$C" "$(down_file "$v")" 2>"$WORK/guard.err"; then
            FAILS=$((FAILS+1)); log "  FAIL  down 121 ran although sales_invoices had rows"
        else
            log "  PASS  down 121 refuses while sales data exists ($(grep -o 'refusing[^.]*' "$WORK/guard.err" | head -1))"
        fi
        # with the explicit override it must go through (and drop the row with the table)
        CHECKS=$((CHECKS+1))
        if docker exec -i -e PGOPTIONS='-c senti.rollback_allow_data_loss=on' "$C" \
               psql -X -q -U "$PG_SUPERUSER" -d "$PG_DB" -v ON_ERROR_STOP=1 -f - < "$(down_file "$v")" >/dev/null; then
            log "  PASS  down 121 runs with senti.rollback_allow_data_loss=on"
        else
            FAILS=$((FAILS+1)); log "  FAIL  down 121 failed even with the override"
        fi
        fingerprint "${v}_down";  expect_same "down (with override) restores pre-state" "${v}_pre" "${v}_down"
        apply_fwd "$v"
    fi

    apply_down "$v"; fingerprint "${v}_down";   expect_same "down restores the pre-migration state" "${v}_pre" "${v}_down"
    apply_down "$v"; fingerprint "${v}_down2";  expect_same "down twice is idempotent"              "${v}_pre" "${v}_down2"
    apply_fwd "$v";  fingerprint "${v}_redo";   expect_same "forward after down = forward"          "${v}_post" "${v}_redo"
    log "  ($(fmt_ms $(( $(now_ms) - t ))))"
done

LAST="$(echo "$VERSIONS" | awk '{print $NF}')"
cp "$WORK/${LAST}_redo.fp" "$WORK/chain_post.fp"

log "== full chain: down $(echo "$VERSIONS" | awk '{for(i=NF;i>0;i--) printf "%s ", substr($i,12)}')"
t=$(now_ms)
for v in $(echo "$VERSIONS" | awk '{for(i=NF;i>0;i--) print $i}'); do apply_down "$v"; done
fingerprint chain_down; expect_same "down 124..119 lands on the pre-119 state" chain_pre chain_down
for v in $VERSIONS; do apply_fwd "$v"; done
fingerprint chain_up;   expect_same "forward 119..124 lands on the post-124 state" chain_post chain_up
log "  ($(fmt_ms $(( $(now_ms) - t ))))"

# the post-124 state reached by stepwise forward/down/forward must equal a straight apply of everything
log "== straight apply of all migrations on a second fresh DB"
C2="a28-rollback-ref-$$"
C_SAVE="$C"
pg_start "$C2" "$(( PORT + 1 ))"
pg_copy_migrations "$C2" "$MIG_DIR"
pg_apply_migrations "$C2" 0 "$PREV" >/dev/null
C="$C2"
psql_in "$C" <<'SQL'
INSERT INTO studio_agents (tenant_id, agent_key, display_name) VALUES
    ('personal', 'drill-personal-agent', 'Drill personal agent'),
    ('t_drill', 'drill-tenant-agent', 'Drill tenant agent');
SQL
pg_apply_migrations "$C" "$FIRST" "$LAST" >/dev/null
fingerprint straight
C="$C_SAVE"
expect_same "stepwise result = straight apply of all migrations" straight chain_up

log "TOTAL $(fmt_ms $(( $(now_ms) - T0 )))  checks=$CHECKS  failed=$FAILS"
if [ "$FAILS" -eq 0 ]; then log "RESULT: PASS"; else log "RESULT: FAIL"; exit 1; fi
