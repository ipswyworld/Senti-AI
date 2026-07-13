-- Layer 13 (task #165 fix): evidence_vault existed real since
-- migrations/20250100000008_enterprise.sql (evidence_id, user_hash,
-- tenant_id, doc_type, storage_path, hash_sha256, uploaded_by, verified,
-- expires_at, created_at) and is real-read from
-- core/api/src/api/admin.rs::list_evidence_vault - but no case_id column
-- ever existed to link an evidence record to the compliance_cases table
-- (migrations/20250101000024_cdd_edd_case_management.sql), and no upload
-- endpoint existed anywhere - compliance/evidence.rs was a 3-line stub
-- while compliance/CHARTER.md falsely claimed it was "built". This
-- migration is the schema half of the real fix; core/api/src/compliance/
-- evidence.rs (same commit) is the endpoint half.

ALTER TABLE evidence_vault
    ADD COLUMN IF NOT EXISTS case_id UUID REFERENCES compliance_cases(case_id);

CREATE INDEX IF NOT EXISTS idx_evidence_vault_case ON evidence_vault(case_id) WHERE case_id IS NOT NULL;
CREATE INDEX IF NOT EXISTS idx_evidence_vault_tenant ON evidence_vault(tenant_id, created_at);
