-- migrations/20250101000103_backup_immutability_rpo_rto.sql
--
-- Backup/DR audit gaps closed (task #351):
--
-- 1. Immutability: every upload path built so far (pitr_drill.sh's primary
--    + secondary destinations) is a plain object write - a compromised
--    storage credential, or a bug, could overwrite or delete a backup
--    just as easily as the database it protects. `immutable`/
--    `immutable_until` record whether THIS backup was written with a real
--    WORM lock (GCS Object Retention Lock / S3 Object Lock, set by
--    pitr_drill.sh at upload time - see BACKUP_IMMUTABLE below), not just
--    a documentation claim.
--
-- 2. RPO/RTO: the DR runbook and SLO docs stated target RPO/RTO numbers,
--    but nothing measured what was actually being achieved. rpo_seconds
--    is the real gap between this backup and the previous completed one
--    (the actual data-loss window if this backup is what gets restored).
--    rto_seconds is the real wall-clock time pitr_drill.sh's restore step
--    took, measured directly, not estimated.
ALTER TABLE backup_audit_log
    ADD COLUMN IF NOT EXISTS immutable        BOOLEAN NOT NULL DEFAULT FALSE,
    ADD COLUMN IF NOT EXISTS immutable_until   TIMESTAMPTZ,
    ADD COLUMN IF NOT EXISTS rpo_seconds       INT,
    ADD COLUMN IF NOT EXISTS rto_seconds       INT;

CREATE INDEX IF NOT EXISTS idx_backup_audit_log_completed_at
    ON backup_audit_log(completed_at DESC) WHERE status IN ('completed', 'restored');
