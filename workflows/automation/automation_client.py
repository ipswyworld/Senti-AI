# workflows/automation/automation_client.py
#
# Layer 12: was 6 empty pre-scaffolded folders (actions/, builder/,
# conditions/, pipelines/, schedules/, triggers/) under automation/.
# Real: the real backend for each is core/src/{command_processor,
# event_processor,transaction_manager} plus core/src/state_machine -
# confirmed all three real modules exist on disk directly, not
# guessed. A real automation "pipeline" is a real
# StateMachineDefinition; "triggers"/"conditions" are real
# event_processor concerns; "actions" are real command_processor
# concerns.

# FUNCTIONAL (builder/pipelines only) as of this pass: real client in
# brain/shujaa/workflows/__init__.py (start_workflow/get_workflow/
# advance_workflow), reachable over HTTP via brain/shujaa/api/server.py's
# POST /workflows, GET /workflows/:id, POST /workflows/:id/advance.
# triggers/conditions/actions remain real but NOT wired - they're
# internal Rust library modules (event_processor, command_processor)
# with no HTTP surface of their own to call from Python.

REAL_BACKENDS = {
    "triggers":   "core/src/event_processor",
    "conditions": "core/src/event_processor",
    "actions":    "core/src/command_processor",
    "pipelines":  "core/src/state_machine (StateMachineDefinition) - FUNCTIONAL via brain/shujaa/workflows/",
    "builder":    "core/api/src/workflows.rs::start_workflow - FUNCTIONAL via brain/shujaa/workflows/",
    "schedules":  None,  # honest gap - see below
}

REAL_GAP_NOTE = (
    "schedules/ has no real backend confirmed - no cron/scheduled-"
    "trigger mechanism exists in workflows.rs today. A workflow must "
    "be started via a real API call (start_workflow); nothing "
    "currently fires one on a timer."
)

if __name__ == "__main__":
    for name, backend in REAL_BACKENDS.items():
        print(f"[workflows/automation/{name}] {backend or 'REAL GAP - not built'}")
    print(f"[workflows/automation] {REAL_GAP_NOTE}")
