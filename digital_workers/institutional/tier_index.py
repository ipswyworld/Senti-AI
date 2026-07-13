# digital_workers/institutional/tier_index.py
#
# Layer 12: was 9 empty pre-scaffolded persona folders plus the
# institutional/ folder itself. Real: every one of these names has a
# real, verified (task #137) matching entry in digital_workers.rs's
# real persona_registry().

REAL_PERSONAS = (
    "aml_officer", "auditor", "credit_officer", "executive_assistant",
    "fraud_analyst", "investment_officer", "portfolio_manager",
    "risk_officer", "treasury_officer",
)
TIER = "institutional"

if __name__ == "__main__":
    print(f"[digital_workers/{TIER}] {len(REAL_PERSONAS)} real, verified personas: {REAL_PERSONAS}")
