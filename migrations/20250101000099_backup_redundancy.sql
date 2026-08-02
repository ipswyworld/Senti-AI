-- migrations/20250101000099_backup_redundancy.sql
--
-- Real gap closed: backups only ever had one upload destination
-- (pitr_drill.sh's single STORAGE_BACKEND case, one bucket/region) - a
-- single provider outage or a compromised/misconfigured bucket takes out
-- every backup at once, defeating the point of having one. This adds
-- the column pitr_drill.sh's new second, independent upload writes to.
ALTER TABLE backup_audit_log
    ADD COLUMN IF NOT EXISTS secondary_storage_path TEXT;
