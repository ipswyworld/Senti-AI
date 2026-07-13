# world_model/simulation/simulation_reference.py
#
# Layer 12: was an empty pre-scaffolded folder. Honest scope, confirmed
# directly against world_model.rs's own header comment: "Simulation/
# collective-intelligence sub-areas are explicitly out of scope here."
# The real simulation engine already exists as its own system -
# senti_core::digital_twin (FinancialState, ScenarioLever,
# ProjectionResult, compare_scenarios), reachable at
# POST /api/v2/digital-twin/project (core/api/src/digital_twin.rs).
# This is a real reference into that engine, not a second one.

REAL_ENDPOINT = "POST /api/v2/digital-twin/project"
REAL_BACKEND = "senti_core::digital_twin (FinancialState, ScenarioLever, ProjectionResult, compare_scenarios)"
REAL_PERIOD_CAP = 120  # months - confirmed real clamp in digital_twin.rs, matches fee::monte_carlo's own cap

REAL_NOTE = (
    "World Model does not run its own simulations - CHARTER.md names "
    "simulation/ as feeding INTO the real Simulation Engine / Digital "
    "Twin, not implementing one. Real projections go through "
    f"{REAL_ENDPOINT}, stateless (no DB dependency), real-capped at "
    f"{REAL_PERIOD_CAP} periods."
)

if __name__ == "__main__":
    print(f"[world_model/simulation] real backend: {REAL_BACKEND}")
    print(f"[world_model/simulation] real endpoint: {REAL_ENDPOINT}")
    print(f"[world_model/simulation] {REAL_NOTE}")
