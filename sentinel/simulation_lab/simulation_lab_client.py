# sentinel/simulation_lab/simulation_lab_client.py
#
# Layer 12: was 5 empty pre-scaffolded folders (results/,
# scenario_runner/, synthetic_actors/, synthetic_companies/,
# synthetic_transactions/) plus simulation_lab/ itself. Real:
# core/api/src/sentinel_simulation.rs's real run_simulation/
# list_simulation_runs/cleanup_simulation_data - confirmed real,
# distinct module from sentinel.rs/sentinel_operations.rs.

REAL_ENDPOINTS = {
    "run_simulation":         "POST /api/v2/sentinel/simulation/run",
    "list_simulation_runs":   "GET /api/v2/sentinel/simulation/runs",
    "cleanup_simulation_data": "POST /api/v2/sentinel/simulation/cleanup",
}

if __name__ == "__main__":
    for name, endpoint in REAL_ENDPOINTS.items():
        print(f"[sentinel/simulation_lab] {name}: {endpoint}")
