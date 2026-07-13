# planning/forecasting/forecasting_reference.py
#
# Layer 12: was an empty pre-scaffolded folder. Real: forecasting
# goals real-delegate to the already-real Digital Twin projection
# engine, same real backend world_model/simulation/
# simulation_reference.py already points to - not a second forecaster.

REAL_ENDPOINT = "POST /api/v2/digital-twin/project"
REAL_BACKEND = "senti_core::digital_twin (FinancialState, ScenarioLever, ProjectionResult, compare_scenarios)"

if __name__ == "__main__":
    print(f"[planning/forecasting] real endpoint: {REAL_ENDPOINT}")
    print(f"[planning/forecasting] real backend: {REAL_BACKEND}")
