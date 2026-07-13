# planning/goal_decomposition/goal_decomposition_client.py
#
# Layer 12: was an empty pre-scaffolded folder. Real: core/api/src/
# planning.rs's real create_goal - caller-specified decomposition
# (ordered sub-steps, each optionally bound to a real
# core::tools::registry tool). Honest scope, confirmed directly in
# planning.rs's own header comment: LLM-driven AUTOMATIC decomposition
# is real future work, not implemented - a caller supplies the steps
# today, the engine does not invent them.

REAL_ENDPOINTS = {
    "create_goal": "POST /api/v2/goals",
    "get_goal":    "GET /api/v2/goals/:id",
}

REAL_NOTE = (
    "Decomposition is caller-specified, not LLM-automatic (confirmed "
    "directly in planning.rs's own header). A goal with zero steps is "
    "real-rejected - there's nothing to execute."
)

if __name__ == "__main__":
    for name, endpoint in REAL_ENDPOINTS.items():
        print(f"[planning/goal_decomposition] {name}: {endpoint}")
    print(f"[planning/goal_decomposition] {REAL_NOTE}")
