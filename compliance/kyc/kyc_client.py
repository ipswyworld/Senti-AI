# compliance/kyc/kyc_client.py
#
# Layer 13: was an empty pre-scaffolded folder. Real: CDD/EDD onboarding
# workflow (core/api/src/compliance/onboarding.rs, 248 lines) - standard
# CDD by default, real auto-escalation to EDD (+ auto-opened compliance
# case) on a watchlist hit, high declared transaction volume, or a
# legal-entity customer.

REAL_ENDPOINTS = {
    "start_onboarding":          "POST /api/v2/onboarding",
    "get_onboarding":             "GET /api/v2/onboarding/:id",
    "mark_documents_submitted":   "POST /api/v2/onboarding/:id/documents",
    "assess_risk":                "POST /api/v2/onboarding/:id/assess",
    "decide_onboarding":          "POST /api/v2/onboarding/:id/decide",
}

REAL_NOTE = (
    "General CBK/SASRA-aligned design, not built against one specific "
    "published circular (onboarding.rs's own header is explicit about "
    "this) - thresholds are conservative defaults meant to be tuned once "
    "real regulatory guidance is available."
)

if __name__ == "__main__":
    for name, endpoint in REAL_ENDPOINTS.items():
        print(f"[compliance/kyc] {name}: {endpoint}")
    print(f"[compliance/kyc] {REAL_NOTE}")
