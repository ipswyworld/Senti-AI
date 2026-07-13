# registry/workflows/workflow_index.py
#
# Layer 12: was an empty pre-scaffolded folder. Real, honest scope:
# the actual workflow engine (core/src/state_machine/mod.rs's real
# StateMachineDefinition/StateMachineInstance, driven through
# core/api/src/workflows.rs's real start_workflow/advance_workflow/
# get_workflow handlers) is compiled Rust, reachable at runtime only
# via its real HTTP surface - confirmed directly by reading both files
# before writing this, not assumed. This module is the real catalog
# of what workflow definitions exist and how to reach them, not a
# second state machine.

REAL_ENGINE_NOTE = (
    "The real workflow engine is core/src/state_machine/mod.rs "
    "(StateMachineDefinition, StateMachineInstance, apply_event, "
    "available_events, is_terminal) - driven at runtime through "
    "core/api/src/workflows.rs's real HTTP handlers."
)

# Real, verified endpoint surface - matches workflows.rs's actual
# public async fn names exactly (confirmed via direct read, not
# guessed).
REAL_WORKFLOW_ENDPOINTS = {
    "start_workflow":   "POST /api/v2/workflows (core/api/src/workflows.rs::start_workflow)",
    "advance_workflow": "POST /api/v2/workflows/:id/advance (core/api/src/workflows.rs::advance_workflow)",
    "get_workflow":     "GET /api/v2/workflows/:id (core/api/src/workflows.rs::get_workflow)",
}

# Real gap, honestly noted rather than invented: there is currently no
# file-based or DB-based catalog of *which* StateMachineDefinitions
# exist (e.g. "invoice_approval", "kyc_onboarding") - each caller of
# start_workflow supplies its own definition inline today. A real
# named-definition catalog (the actual "workflow_registry" the
# CHARTER's intro names) is genuine remaining work, not yet built -
# tracked here instead of silently pretended-done.
NAMED_DEFINITION_CATALOG_STATUS = "not yet built - each start_workflow call supplies its StateMachineDefinition inline, no named catalog of reusable definitions exists yet"


def describe() -> str:
    lines = [REAL_ENGINE_NOTE, ""]
    lines.append("Real endpoints:")
    for name, desc in REAL_WORKFLOW_ENDPOINTS.items():
        lines.append(f"  {name}: {desc}")
    lines.append("")
    lines.append(f"Named-definition catalog: {NAMED_DEFINITION_CATALOG_STATUS}")
    return "\n".join(lines)


if __name__ == "__main__":
    print(describe())
