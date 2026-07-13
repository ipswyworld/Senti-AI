# planning/dependency_graph/dependency_graph_gap.py
#
# FIXED — Layer 13 (task #164), superseding this file's original Layer
# 12 gap report (kept below for the historical record of what was
# found and why).
#
# planning.rs now real-delegates to swarms_missions::DependencyGraph
# exactly as planning/CHARTER.md always specified: create_goal builds
# a real DependencyGraph from each GoalStepInput's real `depends_on`
# indices, real-rejects any payload whose dependencies form a cycle
# (via topological_order()'s real Err(CycleDetected)) before writing
# anything to the DB, and uses the real topological order — not raw
# payload order — as the goal's real sequence_order.
#
# CLOSED THE LOOP (this pass): the fix above landed in planning.rs but
# its one live Python caller, brain/shujaa/planning/__init__.py
# (imported by brain/shujaa/api/, the real public entry point), still
# built its POST /api/v2/goals payload without a depends_on field -
# meaning the real Rust fix was unreachable from the one live process
# that actually calls create_goal. Fixed: DecomposedStep now carries
# depends_on: list[int], create_and_track_goal sends it per step, and a
# new get_goal_checkpoints() wraps the #164 checkpoints endpoint. This
# is the difference between "fixed in Rust" and "actually functional" -
# tracked separately because they are not the same claim.

REAL_ENDPOINT = "POST /api/v2/goals (CreateGoalPayload.steps[].depends_on)"
REAL_BACKEND = "swarms_missions::DependencyGraph (real cycle detection + topological_order())"

REAL_REMAINING_SCOPE_NOTE = (
    "Independent branches (steps with no dependency relationship to "
    "each other) are still executed strictly sequentially by "
    "execute_next_step - DependencyGraph validates and real-orders the "
    "DAG, it does not make execute_next_step itself run steps in "
    "parallel. That's a distinct, still-open scope question, not part "
    "of this fix."
)

# --- Original Layer 12 finding, for the record ---
ORIGINAL_GAP = (
    "planning.rs had no dependency-graph concept - goals were a flat "
    "ordered list (sequence_order), executed strictly in order. "
    "swarms/missions::DependencyGraph existed real and unwired, "
    "contradicting planning/CHARTER.md's own delegation decision."
)

if __name__ == "__main__":
    print(f"[planning/dependency_graph] FIXED - real endpoint: {REAL_ENDPOINT}")
    print(f"[planning/dependency_graph] real backend: {REAL_BACKEND}")
    print(f"[planning/dependency_graph] {REAL_REMAINING_SCOPE_NOTE}")
    print(f"[planning/dependency_graph] original finding: {ORIGINAL_GAP}")
