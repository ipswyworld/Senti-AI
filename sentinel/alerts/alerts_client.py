# sentinel/alerts/alerts_client.py
#
# Layer 12: was an empty pre-scaffolded folder. Real: sentinel_operations.rs's
# real create_alert/list_open_alerts/update_alert.

REAL_ENDPOINTS = {
    "create_alert":     "POST /api/v2/sentinel/alerts",
    "list_open_alerts": "GET /api/v2/sentinel/alerts",
    "update_alert":      "PATCH /api/v2/sentinel/alerts/:alert_id",
}

if __name__ == "__main__":
    for name, endpoint in REAL_ENDPOINTS.items():
        print(f"[sentinel/alerts] {name}: {endpoint}")
