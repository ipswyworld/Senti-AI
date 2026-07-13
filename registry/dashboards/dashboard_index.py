# registry/dashboards/dashboard_index.py
#
# Layer 12: was an empty pre-scaffolded folder. Real: catalogs the
# real dashboard-producing endpoints already live in core/api/src/api/
# routes.rs (confirmed directly against that file's real route table,
# not guessed) - decision_log, knowledge_hub, work_inbox, my_day,
# activity_timeline, command_palette all already serve real
# dashboard-shaped data today; this just makes them discoverable in
# one place instead of only findable by reading routes.rs directly.

# Real, verified against core/api/src/api/routes.rs's actual route
# table - every entry here corresponds to a real, already-live GET
# route.
REAL_DASHBOARD_ENDPOINTS = {
    "workspace_compose":  "GET /api/v2/workspace/compose",
    "my_day":             "GET /api/v2/my-day",
    "work_inbox":         "GET /api/v2/work-inbox",
    "decisions":          "GET /api/v2/decisions",
    "decisions_aggregated": "GET /api/v2/decisions/aggregated",
    "knowledge_hub":      "GET /api/v2/knowledge",
    "activity_timeline":  "GET /api/v2/timeline",
    "command_palette":    "GET /api/v2/command-palette/search",
    "universal_search":   "GET /api/v2/search/universal",
}


def real_dashboard_names() -> list[str]:
    return sorted(REAL_DASHBOARD_ENDPOINTS.keys())


def endpoint_for(name: str) -> str | None:
    return REAL_DASHBOARD_ENDPOINTS.get(name)


if __name__ == "__main__":
    print(f"[registry/dashboards] {len(REAL_DASHBOARD_ENDPOINTS)} real, live dashboard endpoints:")
    for name, endpoint in REAL_DASHBOARD_ENDPOINTS.items():
        print(f"  {name}: {endpoint}")
