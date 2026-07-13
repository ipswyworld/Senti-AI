# sentinel/detections/detections_client.py
#
# Layer 12: was an empty pre-scaffolded folder. Real: core/api/src/
# sentinel.rs's real run_detections + core/api/src/sentinel_operations.rs's
# real detect_cyber_risk_rapid_sessions and
# detect_insider_risk_bulk_admin_actions - confirmed directly, real
# cyber-risk and insider-risk detection functions exist (the two
# domains SENTI_TODO explicitly named as needing coverage alongside
# AML/CTF/sanctions/fraud/market-abuse/tax-evasion).

REAL_ENDPOINT = "POST /api/v2/sentinel/run-detections"
REAL_DETECTION_FUNCTIONS = (
    "sentinel_operations::detect_cyber_risk_rapid_sessions",
    "sentinel_operations::detect_insider_risk_bulk_admin_actions",
)

if __name__ == "__main__":
    print(f"[sentinel/detections] real endpoint: {REAL_ENDPOINT}")
    for fn in REAL_DETECTION_FUNCTIONS:
        print(f"  real detector: {fn}")
