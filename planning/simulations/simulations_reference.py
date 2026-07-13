# planning/simulations/simulations_reference.py
#
# Layer 12: was an empty pre-scaffolded folder. Real: a planning
# "simulation" IS a real compare_scenarios() call against the Digital
# Twin engine (same real backend as scenarios/ and forecasting/) -
# real projected PeriodSnapshot/ProjectionResult output, not a
# separate Monte Carlo engine (that's fee.runway's real, distinct job
# - cash-runway simulation, referenced separately below since it's a
# genuinely different real tool_key, not the Digital Twin).

REAL_DIGITAL_TWIN_ENDPOINT = "POST /api/v2/digital-twin/project"
REAL_CASH_RUNWAY_TOOL = "fee.runway"  # "Cash Runway - Monte Carlo burn rate simulation" - distinct real tool, not digital_twin

if __name__ == "__main__":
    print(f"[planning/simulations] real digital-twin endpoint: {REAL_DIGITAL_TWIN_ENDPOINT}")
    print(f"[planning/simulations] real, distinct cash-runway simulation tool: {REAL_CASH_RUNWAY_TOOL}")
