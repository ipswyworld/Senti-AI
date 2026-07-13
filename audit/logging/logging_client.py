# audit/logging/logging_client.py
#
# Layer 13: was an empty pre-scaffolded folder. Real: the Decision Log
# aggregation layer this whole audit/ folder is chartered around -
# core/api/src/api/decision_log.rs (task #73, already real, already
# wired) - list_aggregated_decisions merges manual decision-log entries
# with genuine state-transition events pulled live from
# continuous_learning.rs and sentinel_operations.rs.

REAL_ENDPOINTS = {
    "list_decisions":            "GET /api/v2/decisions",
    "create_decision":            "POST /api/v2/decisions",
    "list_aggregated_decisions":   "GET /api/v2/decisions/aggregated",
    "get_decision_detail":          "GET /api/v2/decisions/:source/:id",
}

REAL_WRITERS_NOTE = (
    "Raw audit-event WRITERS already exist and are built elsewhere - "
    "agents/base/audit.rs and swarms/governance/audit.rs - per audit/"
    "CHARTER.md, this folder does not replace them, it's the aggregation/"
    "query layer on top of what they already write."
)

if __name__ == "__main__":
    for name, endpoint in REAL_ENDPOINTS.items():
        print(f"[audit/logging] {name}: {endpoint}")
    print(f"[audit/logging] {REAL_WRITERS_NOTE}")
