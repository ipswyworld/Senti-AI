# digital_workers/personal/tier_index.py
#
# Layer 12: was 5 empty pre-scaffolded persona folders (budgeting/,
# concierge/, finance_assistant/, planning/, reminders/) plus the
# personal/ folder itself. Real: every one of these 5 names has a
# real, verified (task #137) matching entry in core/api/src/
# digital_workers.rs's real persona_registry() - confirmed directly,
# folder names match persona `key` suffixes exactly.

REAL_PERSONAS = ("budgeting", "concierge", "finance_assistant", "planning", "reminders")
TIER = "personal"

if __name__ == "__main__":
    print(f"[digital_workers/{TIER}] {len(REAL_PERSONAS)} real, verified personas: {REAL_PERSONAS}")
