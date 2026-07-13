# compliance/evidence/evidence_client.py
#
# Layer 13 (task #165 FIX): compliance/CHARTER.md previously claimed
# this was "built: evidence.rs evidence vault" - confirmed false, it was
# a 3-line stub. Real fix (same pass): evidence_vault (a real table
# since migrations/20250100000008_enterprise.sql) never had a write
# path - core/api/src/compliance/evidence.rs now has one, plus verify
# and case-linkage (migrations/20250101000056_evidence_vault_case_link.sql
# adds the case_id column that never existed).

REAL_ENDPOINTS = {
    "upload_evidence":         "POST /api/v2/compliance/evidence",
    "verify_evidence":          "POST /api/v2/compliance/evidence/:id/verify",
    "list_case_evidence":        "GET /api/v2/compliance/cases/:id/evidence",
    "list_expiring_evidence":     "GET /api/v2/compliance/evidence/expiring?within_days=30",
    "list_evidence_vault (admin)": "GET /api/v2/admin/compliance/evidence",
}

REAL_HASH_NOTE = (
    "hash_sha256 is computed server-side from the actual decoded upload "
    "content, never trusted from the caller - real tamper-evidence for "
    "what's in Postgres. Re-verifying that bytes at storage_path still "
    "match that hash is an object-storage-client capability this crate "
    "does not have, and is not claimed here."
)

# --- Original Layer 12 finding, for the record ---
ORIGINAL_GAP = (
    "compliance/CHARTER.md claimed evidence.rs was built; it was "
    "pub fn stub() {} - a 3-line no-op never wired into mod.rs's "
    "re-exports, never called from anywhere. Logged as task #165."
)

if __name__ == "__main__":
    print("[compliance/evidence] FIXED - was a false CHARTER claim, now real:")
    for name, endpoint in REAL_ENDPOINTS.items():
        print(f"  {name}: {endpoint}")
    print(f"[compliance/evidence] {REAL_HASH_NOTE}")
    print(f"[compliance/evidence] original finding: {ORIGINAL_GAP}")
