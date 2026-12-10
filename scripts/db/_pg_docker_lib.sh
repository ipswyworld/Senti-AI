# scripts/db/_pg_docker_lib.sh -- helpers shared by the restore drill and the migration rollback tests.
#
# Sourced, not executed. Everything runs inside throwaway postgres:16-alpine containers through `docker exec`, so
# the host needs only docker and a POSIX shell (Linux, macOS, Git Bash on Windows). No psql on the host, no
# secrets: the containers get a random superuser password that is never printed, and every command connects over
# the container's local socket.

# Git Bash rewrites arguments that look like POSIX paths (/tmp/x -> C:/Program Files/Git/tmp/x); docker needs
# them verbatim.
export MSYS_NO_PATHCONV=1
export MSYS2_ARG_CONV_EXCL='*'

PG_IMAGE="${PG_IMAGE:-postgres:16-alpine}"
PG_SUPERUSER="${PG_SUPERUSER:-senti}"
PG_DB="${PG_DB:-senti_v2}"

# Containers started through pg_start, removed by pg_cleanup_all.
_PG_STARTED=""

log()  { printf '[%s] %s\n' "$(date -u '+%H:%M:%S')" "$*"; }
die()  { printf '[%s] FATAL: %s\n' "$(date -u '+%H:%M:%S')" "$*" >&2; exit 1; }

now_ms() {
    # GNU date has %N; BusyBox/macOS date may not, fall back to whole seconds.
    local n
    n="$(date +%s%N 2>/dev/null)"
    case "$n" in
        *N|"") echo $(( $(date +%s) * 1000 )) ;;
        *)     echo $(( n / 1000000 )) ;;
    esac
}

fmt_ms() { awk -v ms="$1" 'BEGIN { printf "%.1fs", ms / 1000 }'; }

# hostpath PATH -- a path docker.exe understands. On Git Bash MSYS_NO_PATHCONV stops the automatic /c/... -> C:/...
# conversion, so convert explicitly; elsewhere the path is returned unchanged.
hostpath() {
    if command -v cygpath >/dev/null 2>&1; then cygpath -m "$1"; else printf '%s' "$1"; fi
}

rand_hex() {
    if command -v openssl >/dev/null 2>&1; then openssl rand -hex "${1:-16}"
    else od -An -N"${1:-16}" -tx1 /dev/urandom | tr -d ' \n'; fi
}

# pg_start NAME HOST_PORT  -- start an empty Postgres 16, published on 127.0.0.1:HOST_PORT only.
pg_start() {
    local name="$1" port="$2"
    if docker ps -a --format '{{.Names}}' | grep -qx "$name"; then
        die "container $name already exists; refusing to touch it (remove it yourself if it is a stale drill container)"
    fi
    docker run -d --name "$name" \
        --label senti.drill=a28 \
        -e POSTGRES_USER="$PG_SUPERUSER" \
        -e POSTGRES_PASSWORD="$(rand_hex 16)" \
        -e POSTGRES_DB="$PG_DB" \
        -p "127.0.0.1:${port}:5432" \
        "$PG_IMAGE" >/dev/null || die "docker run $name failed"
    _PG_STARTED="$_PG_STARTED $name"
    pg_wait "$name"
}

# pg_wait NAME -- wait for the real server (the image's entrypoint runs a temporary init server first, which
# pg_isready would also accept).
pg_wait() {
    local name="$1" i
    for i in $(seq 1 120); do
        if docker logs "$name" 2>&1 | grep -q 'PostgreSQL init process complete' \
           && docker exec "$name" pg_isready -U "$PG_SUPERUSER" -d "$PG_DB" -q 2>/dev/null; then
            return 0
        fi
        sleep 0.5
    done
    docker logs "$name" 2>&1 | tail -20 >&2
    die "postgres in $name did not become ready"
}

# pg_rm NAME -- remove one container this script started (and its anonymous volume).
pg_rm() {
    docker rm -f -v "$1" >/dev/null 2>&1 || true
    _PG_STARTED="$(printf '%s' "$_PG_STARTED" | tr ' ' '\n' | grep -vx "$1" | tr '\n' ' ')"
}

pg_cleanup_all() {
    local c
    for c in $_PG_STARTED; do docker rm -f -v "$c" >/dev/null 2>&1 || true; done
    _PG_STARTED=""
}

# psql_in NAME [psql args...] -- psql inside the container as the superuser, stops on the first error.
psql_in() {
    local name="$1"; shift
    docker exec -i -e PGOPTIONS="${PSQL_PGOPTIONS--c client_min_messages=warning}" "$name" psql -X -q -U "$PG_SUPERUSER" -d "$PG_DB" -v ON_ERROR_STOP=1 "$@"
}

# psql_as NAME ROLE [psql args...] -- psql inside the container logged in as ROLE (local socket, trust auth).
psql_as() {
    local name="$1" role="$2"; shift 2
    docker exec -i -e PGOPTIONS="${PSQL_PGOPTIONS--c client_min_messages=warning}" "$name" psql -X -q -U "$role" -d "$PG_DB" -v ON_ERROR_STOP=1 "$@"
}

# pg_copy_migrations NAME MIGRATIONS_DIR -- copy the forward migrations into the container at /migrations.
pg_copy_migrations() {
    local name="$1" dir="$2"
    docker exec "$name" rm -rf /migrations
    docker cp "$(hostpath "$dir")" "$name:/migrations" >/dev/null || die "docker cp migrations into $name failed"
}

# pg_apply_migrations NAME [FROM_PREFIX] [TO_PREFIX] -- apply /migrations/*.sql in lexical order, the same way CI
# (.github/workflows/ci.yml "Apply migrations") and the compose initdb path do. Prefixes are inclusive and compare
# on the numeric version (e.g. 20250101000119). Runs inside the container: one docker exec, not one per file.
pg_apply_migrations() {
    local name="$1" from="${2:-0}" to="${3:-99999999999999}"
    docker exec -e FROM="$from" -e TO="$to" -e U="$PG_SUPERUSER" -e D="$PG_DB" "$name" sh -c '
        n=0
        for f in /migrations/*.sql; do
            v=$(basename "$f" | cut -d_ -f1)
            [ "$v" -lt "$FROM" ] && continue
            [ "$v" -gt "$TO" ] && continue
            psql -X -q -U "$U" -d "$D" -v ON_ERROR_STOP=1 -f "$f" >/dev/null 2>/tmp/migrate.err \
                || { echo "migration failed: $f" >&2; cat /tmp/migrate.err >&2; exit 1; }
            n=$((n+1))
        done
        echo "$n"
    '
}

# pg_apply_file NAME LOCAL_SQL_FILE -- run one local .sql file inside the container (stdin), stop on first error.
pg_apply_file() {
    local name="$1" file="$2"
    psql_in "$name" -f - < "$file" >/dev/null
}
