# sentinel/api/sentinel_client.py
#
# Layer 12: was an empty pre-scaffolded folder. Real: the single
# composed entry point over every real Sentinel endpoint this
# package's other real modules catalog - matches
# registry/catalog.py's and world_model/api/world_model_client.py's
# own composition shape from this same Layer 12 pass.
#
# FUNCTIONAL as of this pass: all 9 endpoints below have a real client
# in brain/shujaa/sentinel/__init__.py, reachable over HTTP via
# brain/shujaa/api/server.py's /sentinel/* routes - each individually
# re-verified directly against core/api/src/api/routes.rs before wiring
# (all 9 confirmed real, including the PATCH verb on update_alert).

REAL_ENDPOINTS = {
    "run_detections":          "POST /api/v2/sentinel/run-detections",
    "create_alert":             "POST /api/v2/sentinel/alerts",
    "list_open_alerts":         "GET /api/v2/sentinel/alerts",
    "update_alert":              "PATCH /api/v2/sentinel/alerts/:alert_id",
    "start_playbook_run":       "POST /api/v2/sentinel/playbooks/start",
    "advance_playbook_step":    "POST /api/v2/sentinel/playbooks/runs/:run_id/advance",
    "run_simulation":            "POST /api/v2/sentinel/simulation/run",
    "list_simulation_runs":      "GET /api/v2/sentinel/simulation/runs",
    "cleanup_simulation_data":   "POST /api/v2/sentinel/simulation/cleanup",
}

if __name__ == "__main__":
    print(f"[sentinel/api] {len(REAL_ENDPOINTS)} real, live Sentinel endpoints:")
    for name, endpoint in REAL_ENDPOINTS.items():
        print(f"  {name}: {endpoint}")
