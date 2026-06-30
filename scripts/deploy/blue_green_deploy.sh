#!/usr/bin/env bash
# Zero-downtime blue-green deployment for Senti platform
# Usage: ./blue_green_deploy.sh <version_tag>

set -euo pipefail

VERSION="${1:-latest}"
NGINX_CONF_DIR="/etc/nginx/conf.d"
SLOT_FILE="${NGINX_CONF_DIR}/active_slot.conf"
LOG_FILE="/var/log/senti/deployments.log"
HEALTH_TIMEOUT=60
HEALTH_INTERVAL=3

log() { echo "[$(date -u '+%Y-%m-%dT%H:%M:%SZ')] $*" | tee -a "${LOG_FILE}"; }

# Determine slots
CURRENT_SLOT=$(grep -oP '(?<=set \$active_upstream ")[^"]+' "${SLOT_FILE}")
TARGET_SLOT=$( [ "${CURRENT_SLOT}" = "blue" ] && echo "green" || echo "blue" )
TARGET_PORT=$( [ "${TARGET_SLOT}" = "blue"  ] && echo "8000"  || echo "8001" )

log "Deploy started: version=${VERSION} current=${CURRENT_SLOT} target=${TARGET_SLOT}"

# Pull and start target slot
log "Starting ${TARGET_SLOT} slot on port ${TARGET_PORT}..."
SLOT=${TARGET_SLOT} PORT=${TARGET_PORT} VERSION=${VERSION} \
    docker compose -f docker-compose.yml -f docker-compose.prod.yml \
    --project-name "senti-${TARGET_SLOT}" up -d --pull always

# Health check target slot
log "Health checking ${TARGET_SLOT} slot..."
ELAPSED=0
until curl -sf "http://127.0.0.1:${TARGET_PORT}/health" > /dev/null 2>&1; do
    if [ ${ELAPSED} -ge ${HEALTH_TIMEOUT} ]; then
        log "ERROR: Health check timed out after ${HEALTH_TIMEOUT}s - aborting"
        docker compose --project-name "senti-${TARGET_SLOT}" down
        exit 1
    fi
    sleep ${HEALTH_INTERVAL}
    ELAPSED=$((ELAPSED + HEALTH_INTERVAL))
done
log "${TARGET_SLOT} slot healthy after ${ELAPSED}s"

# Run smoke tests against target
log "Running smoke tests against ${TARGET_SLOT}..."
python3 scripts/deploy/smoke_tests.py --port "${TARGET_PORT}" || {
    log "ERROR: Smoke tests failed - aborting deployment"
    docker compose --project-name "senti-${TARGET_SLOT}" down
    exit 1
}
log "Smoke tests passed"

# Switch Nginx upstream
log "Switching Nginx to ${TARGET_SLOT} slot..."
cat > "${SLOT_FILE}" <<EOF
# Active slot - managed by blue_green_deploy.sh
# Last deploy: $(date -u '+%Y-%m-%dT%H:%M:%SZ') version=${VERSION}
set \$active_upstream "${TARGET_SLOT}";
EOF

nginx -t && nginx -s reload
log "Nginx reloaded - traffic now on ${TARGET_SLOT} (port ${TARGET_PORT})"

# Verify live traffic
sleep 5
LIVE_STATUS=$(curl -so /dev/null -w "%{http_code}" "https://api.senti.ai/health")
if [ "${LIVE_STATUS}" != "200" ]; then
    log "ERROR: Live health check failed (status=${LIVE_STATUS}) - rolling back"

    # Rollback: restore previous slot
    cat > "${SLOT_FILE}" <<EOF
set \$active_upstream "${CURRENT_SLOT}";
EOF
    nginx -t && nginx -s reload
    log "Rollback complete - restored ${CURRENT_SLOT}"
    exit 1
fi

log "Live health check passed (status=200)"

# Drain and stop previous slot
log "Draining ${CURRENT_SLOT} slot (30s)..."
sleep 30

docker compose --project-name "senti-${CURRENT_SLOT}" down
log "Deploy complete: ${CURRENT_SLOT} -> ${TARGET_SLOT} (version=${VERSION})"

# Record deployment
psql "${DATABASE_URL}" -c "
    INSERT INTO security_events (event_type, severity, details)
    VALUES ('deployment', 'low', '{
        \"version\": \"${VERSION}\",
        \"from_slot\": \"${CURRENT_SLOT}\",
        \"to_slot\": \"${TARGET_SLOT}\",
        \"deployed_by\": \"$(whoami)\"
    }'::jsonb);
" 2>/dev/null || true

log "Deployment recorded"
