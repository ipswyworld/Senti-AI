# intelligence/digital_twin/digital_twin_reference.py
#
# Layer 12: was an empty pre-scaffolded folder. Real: the same real
# Digital Twin engine already referenced from
# world_model/simulation/simulation_reference.py and
# planning/forecasting|scenarios|simulations - one real engine, four
# real reference points, not four implementations.

# FUNCTIONAL as of this pass: real client
# (brain/shujaa/intelligence/__init__.py's project_digital_twin),
# reachable over HTTP via brain/shujaa/api/server.py's
# POST /digital-twin/project.

REAL_ENDPOINT = "POST /api/v2/digital-twin/project"
REAL_BACKEND = "senti_core::digital_twin (FinancialState, ScenarioLever, ProjectionResult, compare_scenarios)"

if __name__ == "__main__":
    print(f"[intelligence/digital_twin] real endpoint: {REAL_ENDPOINT}, real backend: {REAL_BACKEND}")
