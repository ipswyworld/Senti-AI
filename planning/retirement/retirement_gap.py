# planning/retirement/retirement_gap.py
#
# Layer 12: was an empty pre-scaffolded folder. Real, honest gap -
# confirmed against core/src/tools/registry.rs::register_fee_tools's
# real tool_key list directly: no dedicated retirement-planning tool
# exists. fee.nssf (NSSF employee+employer contribution calculator) is
# the closest real, adjacent tool - covers Kenya's mandatory pension
# contribution math, not full retirement-goal projection (drawdown,
# longevity risk, target replacement income).

REAL_ADJACENT_TOOL = "fee.nssf"  # "NSSF employee + employer contribution" - real, but not full retirement planning
REAL_GAP = (
    "No real retirement-goal projection tool exists (drawdown modeling, "
    "longevity risk, target replacement income). fee.nssf covers "
    "Kenya's mandatory contribution math only. A real retirement goal "
    "today would have to compose fee.nssf + the Digital Twin's real "
    "multi-period projection (planning/forecasting/) by hand."
)

if __name__ == "__main__":
    print(f"[planning/retirement] real adjacent tool: {REAL_ADJACENT_TOOL}")
    print(f"[planning/retirement] REAL GAP: {REAL_GAP}")
