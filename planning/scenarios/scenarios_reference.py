# planning/scenarios/scenarios_reference.py
#
# Layer 12: was an empty pre-scaffolded folder. Real: a planning
# "scenario" is a real senti_core::digital_twin::ScenarioLever - real
# income_delta_pct/expense_delta_pct style what-if levers, not a new
# scenario type. Same real backend as planning/forecasting/ and
# planning/simulations/ - all three domain folders converge on the
# one real digital_twin engine, per CHARTER's "don't duplicate the
# core" framing.

REAL_TYPE = "senti_core::digital_twin::ScenarioLever"
REAL_ENDPOINT = "POST /api/v2/digital-twin/project"

if __name__ == "__main__":
    print(f"[planning/scenarios] real type: {REAL_TYPE}, real endpoint: {REAL_ENDPOINT}")
