# compliance/watchlist/watchlist_client.py
#
# Layer 13: was an empty pre-scaffolded folder. Real: PEP/sanctions
# fuzzy-matching (core/api/src/compliance/watchlist.rs, 133 lines,
# auto-flag >0.85 / manual review 0.7-0.85), confirmed real screening
# logic, not a stub.

REAL_ENDPOINTS = {
    "list_watchlist_hits":     "GET /api/v2/admin/watchlist",
    "resolve_watchlist_hit":    "POST /api/v2/admin/watchlist/:id",
    "export_regulator_package": "POST /api/v2/admin/export/regulator",
}

REAL_NOTE = (
    "screen_user (the real fuzzy-match entry point) is called internally "
    "by onboarding.rs and case_management.rs, not exposed as a standalone "
    "HTTP route - a watchlist screen always happens as part of a real "
    "onboarding or case flow, never as a bare, disconnected check."
)

if __name__ == "__main__":
    for name, endpoint in REAL_ENDPOINTS.items():
        print(f"[compliance/watchlist] {name}: {endpoint}")
    print(f"[compliance/watchlist] {REAL_NOTE}")
