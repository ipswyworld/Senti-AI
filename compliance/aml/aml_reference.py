# compliance/aml/aml_reference.py
#
# Layer 13: was an empty pre-scaffolded folder. Real, and deliberately
# not a third implementation - AML is the real composition of two
# already-real, already-wired systems, not a separate engine:
#   1. compliance/watchlist/watchlist_client.py's PEP/sanctions screening
#      (watchlist.rs) - the detection side.
#   2. compliance/kyc/kyc_client.py's EDD escalation path (onboarding.rs)
#      - the response side (a watchlist hit auto-opens a compliance case
#      and escalates onboarding to EDD).
# Confirmed directly in case_management.rs's own header: both paths
# "funnel through the same table/logic so there's one case lifecycle,
# not two."

REAL_DETECTION_REFERENCE = "compliance/watchlist/watchlist_client.py"
REAL_RESPONSE_REFERENCE  = "compliance/kyc/kyc_client.py (EDD escalation)"
REAL_CASE_LIFECYCLE       = "core/api/src/compliance/case_management.rs"

if __name__ == "__main__":
    print(f"[compliance/aml] detection: {REAL_DETECTION_REFERENCE}")
    print(f"[compliance/aml] response: {REAL_RESPONSE_REFERENCE}")
    print(f"[compliance/aml] one real case lifecycle: {REAL_CASE_LIFECYCLE}")
