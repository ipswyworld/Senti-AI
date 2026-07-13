# sentinel/investigations/investigations_client.py
#
# Layer 12: was an empty pre-scaffolded folder. Real: the real minimal
# case management for AML/compliance investigations (task #48,
# completed) - core/api/src/compliance/case_management.rs. This is
# also the real backend for sentinel/case_manager/ (same real system,
# not a second one).

REAL_BACKEND = "core/api/src/compliance/case_management.rs (task #48)"

if __name__ == "__main__":
    print(f"[sentinel/investigations] real backend: {REAL_BACKEND}")
