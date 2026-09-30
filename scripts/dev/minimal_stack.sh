#!/usr/bin/env bash
# Minimal local stack: Postgres + Redis + the calculator engine, in containers. Run the backend natively.
# Audit A-42 (MASTER_WORK_QUEUE.md): booting "the API" via compose drags in kafka, clamav and jaeger
# (control_plane depends_on them), and a new engineer had no fast path.
#
#   scripts/dev/minimal_stack.sh up      start the three containers and wait for Postgres
#   scripts/dev/minimal_stack.sh down    stop them (data volumes are kept)
#
# Then run the backend from the repo root:   cargo run --bin backend
#
# The set below was checked: the dependency closure of postgres + redis + fee_engine is exactly those
# three services, so nothing else starts.
#
# PORT NOTE: docker-compose.yml publishes Postgres on 5432 and Redis on 6379. A repo-root .env written for
# hand-run containers may still say 54321 / 6380. The backend reads DATABASE_URL / REDIS_URL from .env, so
# make them match these ports or the backend will not find the database.
set -euo pipefail
cd "$(dirname "$0")/../.."

SERVICES=(postgres redis fee_engine)

case "${1:-up}" in
  up)
    docker compose up -d "${SERVICES[@]}"
    echo "waiting for Postgres..."
    for _ in $(seq 1 30); do
      if docker compose exec -T postgres sh -c 'pg_isready -U "$POSTGRES_USER" -d "$POSTGRES_DB"' >/dev/null 2>&1; then
        echo "Postgres is ready."
        break
      fi
      sleep 2
    done
    echo
    echo "Containers:  postgres :5432   redis :6379   fee_engine :8300"
    if grep -qE '(:54321|:6380)' .env 2>/dev/null; then
      echo "WARNING: .env points at :54321 and/or :6380, but compose publishes :5432 and :6379."
      echo "         Update DATABASE_URL / REDIS_URL in .env before running the backend."
    fi
    echo "Next:  cargo run --bin backend"
    ;;
  down)
    docker compose stop "${SERVICES[@]}"
    ;;
  *)
    echo "usage: $0 [up|down]" >&2
    exit 2
    ;;
esac
