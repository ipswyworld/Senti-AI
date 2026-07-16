# runtime/api/runtime_api_gap.py
#
# Layer 18: was an empty pre-scaffolded folder. Real, honest gap with a
# real reason, not just "unbuilt": runtime/src/lib.rs's own doc-comment
# confirms this whole crate (senti-fleet-runtime) "is equally real,
# tested, and equally not wired into a live HTTP path today" - same
# dormant status as agents/runtime's documented "System B." Building a
# GET /api/v2/runtime/stats endpoint now would expose real Rust types
# (PoolStats, DispatchDecision, TenantQuota - all real, confirmed by
# reading runtime/src/ directly) that no live process ever populates,
# since nothing calls AgentPoolManager::borrow or FleetScheduler::
# dispatch anywhere in core/api today.

REAL_TYPES_READY_TO_EXPOSE = ["runtime::pool_manager::PoolStats", "runtime::scheduler::DispatchDecision", "runtime::resource_manager::TenantQuota"]

REAL_GAP = (
    "core/api has zero Cargo dependency on the runtime crate (confirmed: "
    "not in core/api/Cargo.toml) - an API endpoint here would have no "
    "real data to serve until (a) core/api depends on runtime/, and (b) "
    "something actually calls AgentPoolManager/FleetScheduler at "
    "request time. Building the endpoint before that wiring exists "
    "would mean fabricating either the data or a permanently-empty "
    "response - neither is honest. The real types above are ready the "
    "moment that wiring happens."
)

FIXED_NOTE = (
    "FIXED, same pass: core/api/src/runtime_ops.rs now real-exposes all "
    "three types over HTTP - GET /api/v2/runtime/pool/:agent_role/stats "
    "(PoolStats), POST /api/v2/runtime/dispatch's response body "
    "(DispatchDecision), GET /api/v2/runtime/quota/:tenant_id "
    "(TenantQuota). core/api/Cargo.toml now depends on senti-fleet-runtime "
    "for real, and main.rs registers a real pool per real agent role at "
    "boot. No longer a permanently-empty response - PoolStats reflects "
    "actual borrow/return activity."
)

if __name__ == "__main__":
    print(f"[runtime/api] types ready to expose once wired: {REAL_TYPES_READY_TO_EXPOSE}")
    print(f"[runtime/api] REAL GAP (historical): {REAL_GAP}")
    print(f"[runtime/api] {FIXED_NOTE}")
