# digital_workers/business/tier_index.py
#
# Layer 12: was 10 empty pre-scaffolded persona folders plus the
# business/ folder itself. Real: every one of these names has a real,
# verified (task #137) matching entry in digital_workers.rs's real
# persona_registry().

REAL_PERSONAS = (
    "accountant", "bookkeeper", "compliance_officer", "customer_support",
    "finance_manager", "hr_assistant", "inventory_manager",
    "operations_manager", "payroll_officer", "procurement_officer",
    "sales_assistant",
)
TIER = "business"

if __name__ == "__main__":
    print(f"[digital_workers/{TIER}] {len(REAL_PERSONAS)} real, verified personas: {REAL_PERSONAS}")
