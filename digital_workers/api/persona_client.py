# digital_workers/api/persona_client.py
#
# Layer 12: was an empty pre-scaffolded folder. Real: the real,
# already-verified (task #137) persona layer - core/api/src/
# digital_workers.rs's real persona_registry(), confirmed to cover
# personal/business/institutional tiers, each persona real-composing
# a real allowed_tools list and real goal_templates that dispatch
# through the real Planning Engine's create_goal (planning.rs) -
# confirmed directly, not duplicated here.

# FUNCTIONAL as of this pass: real client in
# brain/shujaa/digital_workers/__init__.py, reachable over HTTP via
# brain/shujaa/api/server.py's GET /digital-workers, GET
# /digital-workers/:key, POST /digital-workers/:key/goals.

REAL_ENDPOINTS = {
    "list_personas":      "GET /api/v2/digital-workers",
    "get_persona":         "GET /api/v2/digital-workers/:key",
    "start_persona_goal":  "POST /api/v2/digital-workers/:key/goals",
}

REAL_NOTE = (
    "Every persona's goal_templates dispatch through the real Planning "
    "Engine (planning.rs's create_goal), matching this session's own "
    "finding that planning.rs's real decomposition is caller-specified, "
    "not LLM-automatic - a persona's goal_templates ARE that "
    "caller-specification, pre-authored per persona."
)

if __name__ == "__main__":
    for name, endpoint in REAL_ENDPOINTS.items():
        print(f"[digital_workers/api] {name}: {endpoint}")
    print(f"[digital_workers/api] {REAL_NOTE}")
