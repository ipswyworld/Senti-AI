# planning/execution_engine/execution_engine_client.py
#
# Layer 12: was an empty pre-scaffolded folder. Real: core/api/src/
# planning.rs's real execute_next_step - sequential step execution
# over a real goal's ordered steps, each step optionally dispatching a
# real tool via senti_core::tools::executor::ToolExecutor.

REAL_ENDPOINT = "POST /api/v2/goals/:id/execute-next"
REAL_TOOL_DISPATCH = "senti_core::tools::executor::ToolExecutor (same real executor agent_bridge.rs's ExecutorToolPort wraps)"

REAL_NOTE = (
    "Execution is real and sequential - one step at a time, via "
    f"{REAL_ENDPOINT}. Not DAG-parallel (see "
    "planning/dependency_graph/'s own note on why that matters)."
)

if __name__ == "__main__":
    print(f"[planning/execution_engine] real endpoint: {REAL_ENDPOINT}")
    print(f"[planning/execution_engine] real tool dispatch: {REAL_TOOL_DISPATCH}")
    print(f"[planning/execution_engine] {REAL_NOTE}")
