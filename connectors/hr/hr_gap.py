# connectors/hr/hr_gap.py
#
# Layer 19, Part 3: was an empty pre-scaffolded folder. Real, honest
# gap - no third-party HRIS connector (BambooHR, Workday, etc.) exists.
# Distinct from the real, internal payroll formulas in fee::registry's
# "payroll" category (see server/payroll_mcp/mod.rs) and real internal
# digital_workers/ persona layer - neither of those talks to an
# external HR system of record, which is what this folder is for.

REAL_ADJACENT = ["fee::registry payroll category (internal payroll math, not an HRIS connector)", "digital_workers/ (internal persona layer, not external HR system)"]
REAL_GAP = "No connector to an external HRIS (BambooHR, Workday, etc.) exists. Internal payroll math and persona layers are real but don't sync employee records with a third-party system of record."

if __name__ == "__main__":
    print(f"[connectors/hr] real adjacent (not a substitute): {REAL_ADJACENT}")
    print(f"[connectors/hr] REAL GAP: {REAL_GAP}")
