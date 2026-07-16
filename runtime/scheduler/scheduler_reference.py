# runtime/scheduler/scheduler_reference.py
#
# Layer 18: was an empty pre-scaffolded folder. Real: runtime/src/
# scheduler.rs's FleetScheduler already IS the fleet-level scheduler
# this folder is named for - real dispatch(), backed by
# AgentPoolManager + FleetResourceManager + one senti_agent_runtime::
# AgentScheduler priority queue per agent_role. Confirmed directly by
# reading the file: not wired into runtime/src/lib.rs a second time
# here, and no second scheduler built - referencing the real one.

REAL_BACKEND = "runtime/src/scheduler.rs::FleetScheduler"
REAL_METHOD = "FleetScheduler::dispatch(DispatchRequest) -> Result<DispatchDecision, PoolError>"

FIXED_NOTE = (
    "FIXED (same pass as this dormancy note was originally written): "
    "core/api/src/runtime_ops.rs now real-calls FleetScheduler::dispatch() "
    "via POST /api/v2/runtime/dispatch, with a real pool registered per "
    "real agent role (core/api/src/main.rs, from swarm_system.registry) "
    "at boot. No longer dormant."
)
REAL_ENDPOINT = "POST /api/v2/runtime/dispatch"

if __name__ == "__main__":
    print(f"[runtime/scheduler] real backend: {REAL_BACKEND}")
    print(f"[runtime/scheduler] real method: {REAL_METHOD}")
    print(f"[runtime/scheduler] real endpoint: {REAL_ENDPOINT}")
    print(f"[runtime/scheduler] {FIXED_NOTE}")
