# sentinel/domains/domains_status.py
#
# Layer 12: was 10 empty pre-scaffolded domain folders (aml/,
# anti_bribery/, crypto_intelligence/, cyber/, fraud/, insider_risk/,
# market_abuse/, operational_risk/, sanctions/, tax_evasion/,
# trade_finance/) plus domains/ itself. Real, honest per-domain status
# - confirmed against sentinel_operations.rs's real detector functions
# directly, not assumed uniform.

REAL_DETECTOR_COVERAGE = {
    "cyber":         "real - sentinel_operations::detect_cyber_risk_rapid_sessions",
    "insider_risk":  "real - sentinel_operations::detect_insider_risk_bulk_admin_actions",
    "aml":           "partial - real compliance/AML infra exists elsewhere (core/api/src/compliance), no dedicated Sentinel-domain detector confirmed",
    "sanctions":     "partial - real PEP/sanctions screening exists in compliance onboarding (task #47), no dedicated Sentinel-domain detector confirmed",
    "fraud":         None,  # real gap - no dedicated detector confirmed
    "anti_bribery":  None,  # real gap
    "crypto_intelligence": None,  # real gap
    "market_abuse":  None,  # real gap
    "operational_risk": None,  # real gap
    "tax_evasion":   None,  # real gap
    "trade_finance": None,  # real gap
}

if __name__ == "__main__":
    for domain, status in REAL_DETECTOR_COVERAGE.items():
        print(f"[sentinel/domains/{domain}] {status or 'REAL GAP - no dedicated detector confirmed'}")
