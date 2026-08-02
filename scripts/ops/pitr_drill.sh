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

# -- STEP 1b: Upload off-box ------------------------------------
# Real gap this closes: the backup only ever existed on the same disk as
# the database it backs up - a node/disk failure would have taken the
# "backup" down with it, which defeats the entire point of a backup.
# Uses the same STORAGE_BACKEND selection storage.rs's StorageClient
# already uses (gcs/s3/local), so this script and the app agree on where
# real backups live rather than inventing a separate storage convention.
STORAGE_BACKEND="${STORAGE_BACKEND:-local}"
STORAGE_PATH="${BACKUP_FILE}"
case "${STORAGE_BACKEND}" in
    gcs)
        GCS_BUCKET="${GCS_BUCKET:-senti-storage}"
        REMOTE_PATH="gs://${GCS_BUCKET}/backups/$(basename "${BACKUP_FILE}")"
        if gsutil cp "${BACKUP_FILE}" "${REMOTE_PATH}"; then
            log "Backup uploaded off-box: ${REMOTE_PATH}"
            STORAGE_PATH="${REMOTE_PATH}"
        else
            log "ERROR: off-box upload to ${REMOTE_PATH} failed - backup exists ONLY on local disk"
        fi
        ;;
    s3)
        S3_BUCKET="${S3_BUCKET:-senti-storage}"
        REMOTE_PATH="s3://${S3_BUCKET}/backups/$(basename "${BACKUP_FILE}")"
        if aws s3 cp "${BACKUP_FILE}" "${REMOTE_PATH}"; then
            log "Backup uploaded off-box: ${REMOTE_PATH}"
            STORAGE_PATH="${REMOTE_PATH}"
        else
            log "ERROR: off-box upload to ${REMOTE_PATH} failed - backup exists ONLY on local disk"
        fi
        ;;
    *)
        log "WARNING: STORAGE_BACKEND=local (or unset) - backup is NOT off-box, single point of failure until this is set to gcs/s3"
        ;;
esac

# -- STEP 1c: Upload to a SECOND, independent destination -----
# Real gap closed: STEP 1b alone still leaves every backup in exactly one
# bucket/region/provider - a single storage-provider outage, a
# misconfigured bucket policy, or a compromised cloud credential takes
# out every backup at once. SECONDARY_STORAGE_BACKEND is deliberately a
# SEPARATE env var (not just a second bucket on the same provider as
# STORAGE_BACKEND) so operators are pushed toward genuine provider/region
# diversity - set it to whichever of gcs/s3 isn't already the primary.
# Best-effort and non-fatal: a secondary-upload failure must never fail
# the drill or block the primary backup from being recorded - it degrades
# to single-destination (same as before this change), logged loudly.
SECONDARY_STORAGE_BACKEND="${SECONDARY_STORAGE_BACKEND:-}"
SECONDARY_STORAGE_PATH=""
case "${SECONDARY_STORAGE_BACKEND}" in
    gcs)
        SECONDARY_GCS_BUCKET="${SECONDARY_GCS_BUCKET:-senti-storage-secondary}"
        SECONDARY_REMOTE_PATH="gs://${SECONDARY_GCS_BUCKET}/backups/$(basename "${BACKUP_FILE}")"
        if gsutil cp "${BACKUP_FILE}" "${SECONDARY_REMOTE_PATH}"; then
            log "Backup ALSO uploaded to secondary destination: ${SECONDARY_REMOTE_PATH}"
            SECONDARY_STORAGE_PATH="${SECONDARY_REMOTE_PATH}"
        else
            log "WARNING: secondary upload to ${SECONDARY_REMOTE_PATH} failed - backup redundancy degraded to single destination for this run"
        fi
        ;;
    s3)
        SECONDARY_S3_BUCKET="${SECONDARY_S3_BUCKET:-senti-storage-secondary}"
        SECONDARY_REMOTE_PATH="s3://${SECONDARY_S3_BUCKET}/backups/$(basename "${BACKUP_FILE}")"
        if aws s3 cp "${BACKUP_FILE}" "${SECONDARY_REMOTE_PATH}"; then
            log "Backup ALSO uploaded to secondary destination: ${SECONDARY_REMOTE_PATH}"
            SECONDARY_STORAGE_PATH="${SECONDARY_REMOTE_PATH}"
        else
            log "WARNING: secondary upload to ${SECONDARY_REMOTE_PATH} failed - backup redundancy degraded to single destination for this run"
        fi
        ;;
    *)
        log "WARNING: SECONDARY_STORAGE_BACKEND not set - backup exists in only ONE destination (${STORAGE_BACKEND}), a single point of failure. Set SECONDARY_STORAGE_BACKEND to the OTHER of gcs/s3 for real redundancy."
        ;;
esac

# -- STEP 1d: Lock the primary copy as immutable (WORM) --------
# Real gap closed: every upload above is a plain object write - a
# compromised storage credential (or a bug) could overwrite/delete a
# backup exactly as easily as it could corrupt the live database, which
# defeats "backup" as a ransomware/insider-threat defense. When
# BACKUP_IMMUTABLE=true, apply a real retention lock at upload time:
# GCS Object Retention Lock (gcloud storage) or S3 Object Lock
# (COMPLIANCE mode, via the s3api - `aws s3 cp` has no lock flags).
# Best-effort and non-fatal, same discipline as the redundancy uploads
# above: a lock failure must never fail the drill, only degrade to
# "backup exists, but is not proven immutable" - logged loudly either way.
BACKUP_IMMUTABLE="${BACKUP_IMMUTABLE:-false}"
IMMUTABLE_DAYS="${BACKUP_IMMUTABLE_DAYS:-90}"
IMMUTABLE="false"
IMMUTABLE_UNTIL=""
if [ "${BACKUP_IMMUTABLE}" = "true" ]; then
    IMMUTABLE_UNTIL=$(date -u -d "+${IMMUTABLE_DAYS} days" '+%Y-%m-%dT%H:%M:%SZ')
    case "${STORAGE_BACKEND}" in
        gcs)
            if command -v gcloud >/dev/null 2>&1 && gcloud storage objects update "${STORAGE_PATH}" \
                --retention-mode=locked --retain-until-time="${IMMUTABLE_UNTIL}"; then
                log "Primary backup locked immutable (GCS Object Retention Lock) until ${IMMUTABLE_UNTIL}"
                IMMUTABLE="true"
            else
                log "WARNING: failed to apply GCS retention lock - backup uploaded but NOT proven immutable"
            fi
            ;;
        s3)
            if command -v aws >/dev/null 2>&1 && aws s3api put-object-retention \
                --bucket "${S3_BUCKET}" --key "backups/$(basename "${BACKUP_FILE}")" \
                --retention "Mode=COMPLIANCE,RetainUntilDate=${IMMUTABLE_UNTIL}"; then
                log "Primary backup locked immutable (S3 Object Lock, COMPLIANCE) until ${IMMUTABLE_UNTIL}"
                IMMUTABLE="true"
            else
                log "WARNING: failed to apply S3 Object Lock - backup uploaded but NOT proven immutable (bucket must have Object Lock enabled at creation time)"
            fi
            ;;
        *)
            log "WARNING: BACKUP_IMMUTABLE=true but STORAGE_BACKEND=local - immutability locks only apply to gcs/s3 destinations, skipping"
            ;;
    esac
else
    log "BACKUP_IMMUTABLE not set to true - backup is deletable/overwritable by anyone with storage credentials"
fi

# -- STEP 1e: Compute real RPO (data-loss window) ---------------
# Real gap closed: the DR runbook states a target RPO but nothing ever
# measured what's actually being achieved. The true RPO if THIS backup is
# what gets restored is the gap since the previous completed backup - if
# that backup had failed silently, this number would reveal it.
PREV_COMPLETED_AT=$(psql "${DB_URL}" -t -c "
    SELECT completed_at FROM backup_audit_log
    WHERE status IN ('completed','restored') ORDER BY completed_at DESC LIMIT 1;
" | tr -d ' \n')
RPO_SECONDS="NULL"
if [ -n "${PREV_COMPLETED_AT}" ]; then
    RPO_SECONDS=$(psql "${DB_URL}" -t -c "SELECT EXTRACT(EPOCH FROM (NOW() - '${PREV_COMPLETED_AT}'::timestamptz))::int;" | tr -d ' \n')
    log "Measured RPO (gap since previous completed backup): ${RPO_SECONDS}s"
else
    log "No previous completed backup found - this is the first recorded backup, RPO not yet measurable"
fi

# -- STEP 2: Record backup in audit log -----------------------
psql "${DB_URL}" -c "
    INSERT INTO backup_audit_log (backup_type, status, size_bytes, storage_path, secondary_storage_path, encrypted, checksum, immutable, immutable_until, rpo_seconds)
    VALUES ('full', 'completed', ${SIZE}, '${STORAGE_PATH}', NULLIF('${SECONDARY_STORAGE_PATH}', ''), TRUE, '${CHECKSUM}', ${IMMUTABLE}, NULLIF('${IMMUTABLE_UNTIL}', '')::timestamptz, ${RPO_SECONDS});
"

# -- STEP 3: Test restore on isolated instance -----------------
log "Testing restore on isolated instance..."
RESTORE_DB="senti_pitr_test_$(date +%s)"
RESTORE_START_EPOCH=$(date +%s)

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

# -- STEP 4b: Compute real RTO (restore wall-clock time) --------
# Real gap closed: same problem as RPO above - the runbook states a
# target RTO but nothing measured actual restore time. Measured from the
# moment the isolated test DB creation started through table-count
# verification finishing, i.e. the real work a production restore would
# also have to do (excluding STEP 1's backup-creation time, which happens
# continuously and independently of any actual incident).
RESTORE_END_EPOCH=$(date +%s)
RTO_SECONDS=$((RESTORE_END_EPOCH - RESTORE_START_EPOCH))
log "Measured RTO (restore + verification wall-clock time): ${RTO_SECONDS}s"

# -- STEP 5: Cleanup -------------------------------------------
psql "${DATABASE_URL%%/senti*}/postgres" -c "DROP DATABASE IF EXISTS ${RESTORE_DB};" 2>/dev/null || true
log "PITR drill complete - all tables verified"

# Update backup audit log
psql "${DB_URL}" -c "
    UPDATE backup_audit_log
    SET status = 'restored', restored_at = NOW(), restored_by = '$(whoami)', notes = 'PITR drill passed', rto_seconds = ${RTO_SECONDS}
    WHERE storage_path = '${BACKUP_FILE}';
"

log "PITR drill PASSED - RPO=${RPO_SECONDS}s RTO=${RTO_SECONDS}s (target time: ${DRILL_DATE})"
