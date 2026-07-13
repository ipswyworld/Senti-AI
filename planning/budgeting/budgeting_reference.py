# planning/budgeting/budgeting_reference.py
#
# Layer 12: was an empty pre-scaffolded folder. Real, per CHARTER.md's
# framing ("domain applications... consume the core engine, hold
# domain-specific decomposition rules"): budgeting goals real-dispatch
# to the already-real fee.budget tool via a real goal step's tool_name
# field, rather than a separate budgeting calculator.

REAL_TOOL_KEY = "fee.budget"
REAL_TOOL_DESC = "Budget Builder - Monthly income vs expenses (core/src/tools/registry.rs::register_fee_tools)"

if __name__ == "__main__":
    print(f"[planning/budgeting] a budgeting goal's step should bind tool_name={REAL_TOOL_KEY!r} ({REAL_TOOL_DESC})")
