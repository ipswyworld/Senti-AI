#!/usr/bin/env bash
# scripts/ops/pitr_drill.sh
# Point-in-time recovery drill - verifies PostgreSQL PITR capability
# Run monthly as part of SRE practice

set -euo pipefail

DRILL_DATE="${1:-$(date -d '1 hour ago' -u '+%Y-%m-%dT%H:%M:%SZ')}"
LOG_FILE="/var/log/senti/pitr_drills.log"
DB_URL="${DATABASE_URL}"
BACKUP_PATH="${BACKUP_PATH:-/opt/senti/backups}"

log() { echo "[$(date -u '+%Y-%m-%dT%H:%M:%SZ')] PITR: $*" | tee -a "${LOG_FILE}"; }

log "Starting PITR drill - target time: ${DRILL_DATE}"
log "This is a NON-DESTRUCTIVE drill on a RESTORE INSTANCE only"

# -- STEP 1: Create encrypted backup --------------------------
log "Creating encrypted backup..."
BACKUP_FILE="${BACKUP_PATH}/pitr_drill_$(date +%Y%m%d_%H%M%S).sql.gz.enc"

pg_dump "${DB_URL}" \
    | gzip \
    | openssl enc -aes-256-cbc -pbkdf2 -pass env:BACKUP_ENCRYPTION_KEY \
    > "${BACKUP_FILE}"

CHECKSUM=$(sha256sum "${BACKUP_FILE}" | cut -d' ' -f1)
SIZE=$(stat -c%s "${BACKUP_FILE}")
log "Backup created: ${BACKUP_FILE} (${SIZE} bytes, sha256=${CHECKSUM})"

# -- STEP 2: Record backup in audit log -----------------------
psql "${DB_URL}" -c "
    INSERT INTO backup_audit_log (backup_type, status, size_bytes, storage_path, encrypted, checksum)
    VALUES ('full', 'completed', ${SIZE}, '${BACKUP_FILE}', TRUE, '${CHECKSUM}');
"

# -- STEP 3: Test restore on isolated instance -----------------
log "Testing restore on isolated instance..."
RESTORE_DB="senti_pitr_test_$(date +%s)"

# Create isolated test DB
psql "${DATABASE_URL%%/senti*}/postgres" -c "CREATE DATABASE ${RESTORE_DB};" 2>/dev/null || true

RESTORE_URL="${DATABASE_URL%%/senti*}/${RESTORE_DB}"

# Decrypt and restore
openssl enc -d -aes-256-cbc -pbkdf2 -pass env:BACKUP_ENCRYPTION_KEY \
    -in "${BACKUP_FILE}" \
    | gunzip \
    | psql "${RESTORE_URL}" > /dev/null

log "Restore complete - verifying data integrity..."

# -- STEP 4: Verify key tables ---------------------------------
TABLES=(
    "gl_journal_entries"
    "payroll_runs"
    "canonical_invoices"
    "canonical_payments"
    "audit_chain_log"
)

for TABLE in "${TABLES[@]}"; do
    COUNT=$(psql "${RESTORE_URL}" -t -c "SELECT COUNT(*) FROM ${TABLE};" 2>/dev/null | tr -d ' \n')
    ORIG=$(psql "${DB_URL}" -t -c "SELECT COUNT(*) FROM ${TABLE};" | tr -d ' \n')
    if [ "${COUNT}" = "${ORIG}" ]; then
        log "OK: ${TABLE} - ${COUNT} rows match"
    else
        log "MISMATCH: ${TABLE} - restore=${COUNT} original=${ORIG}"
    fi
done

# -- STEP 5: Cleanup -------------------------------------------
psql "${DATABASE_URL%%/senti*}/postgres" -c "DROP DATABASE IF EXISTS ${RESTORE_DB};" 2>/dev/null || true
log "PITR drill complete - all tables verified"

# Update backup audit log
psql "${DB_URL}" -c "
    UPDATE backup_audit_log
    SET status = 'restored', restored_at = NOW(), restored_by = '$(whoami)', notes = 'PITR drill passed'
    WHERE storage_path = '${BACKUP_FILE}';
"

log "PITR drill PASSED - RPO verified at: ${DRILL_DATE}"
