# compliance/audit/compliance_audit_client.py
#
# Layer 13: was an empty pre-scaffolded folder. Distinct from the root
# audit/ Decision Log aggregation layer, per compliance/CHARTER.md's own
# note - this tracks compliance-DECISION provenance specifically: who
# opened/assigned/closed a compliance case, and why. Real backend:
# core/api/src/compliance/case_management.rs's case-note trail
# (194 lines) - every case has a real, timestamped note history.

REAL_ENDPOINTS = {
    "add_case_note":   "POST /api/v2/compliance/cases/:id/notes",
    "list_case_notes":  "GET /api/v2/compliance/cases/:id/notes",
}

REAL_NOTE = (
    "This is the compliance-decision audit trail. For raw platform-wide "
    "audit event aggregation/query, see root audit/logging/ instead - "
    "the two are deliberately separate per CHARTER.md."
)

if __name__ == "__main__":
    for name, endpoint in REAL_ENDPOINTS.items():
        print(f"[compliance/audit] {name}: {endpoint}")
    print(f"[compliance/audit] {REAL_NOTE}")
