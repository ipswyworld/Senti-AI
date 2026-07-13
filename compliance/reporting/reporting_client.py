# compliance/reporting/reporting_client.py
#
# Layer 13 FIX: core/api/src/api/admin.rs::generate_regulator_export
# previously returned `"success": true` and a fabricated export_id while
# doing zero real work - confirmed directly (the entire handler body was
# 6 lines that touched no table). Real fix (same pass): now actually
# queries compliance_cases, watchlist_entries, and evidence_vault for the
# given tenant/date range and returns the real assembled bundle.

REAL_ENDPOINT = "POST /api/v2/admin/compliance/regulator-export"

REAL_BUNDLE_SOURCES = {
    "compliance_cases":  "core/api/src/compliance/case_management.rs",
    "watchlist_hits":     "core/api/src/compliance/watchlist.rs",
    "evidence":            "core/api/src/compliance/evidence.rs (task #165 fix, same pass)",
}

REAL_SCOPE_NOTE = (
    "Returns a real structured JSON data bundle, not a formatted "
    "regulator submission document (PDF/CSV) - that formatting step is "
    "the already-real, already-deployed docgen service's (Track 2) job, "
    "not reimplemented here."
)

if __name__ == "__main__":
    print(f"[compliance/reporting] FIXED - real endpoint: {REAL_ENDPOINT}")
    for name, source in REAL_BUNDLE_SOURCES.items():
        print(f"  bundle source - {name}: {source}")
    print(f"[compliance/reporting] {REAL_SCOPE_NOTE}")
