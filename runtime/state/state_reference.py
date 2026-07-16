# runtime/state/state_reference.py
#
# Layer 18: was an empty pre-scaffolded folder. Real: the fleet-level
# state surface already exists, split across the real types
# runtime/src/ already defines - PoolStats (capacity/in_use/available/
# high_water_mark/total_borrows per agent_role), DispatchDecision (the
# real per-request outcome), TenantQuota (per-tenant in_use/limit). No
# separate "state" module needed - these real structs already are the
# fleet's queryable state.

REAL_STATE_TYPES = {
    "pool_state": "runtime::pool_manager::PoolStats",
    "dispatch_state": "runtime::scheduler::DispatchDecision",
    "quota_state": "runtime::resource_manager::TenantQuota",
}

FIXED_NOTE = "FIXED: all three real state types are now serialized over real endpoints - pool_state via GET /api/v2/runtime/pool/:agent_role/stats, quota_state via GET /api/v2/runtime/quota/:tenant_id, dispatch_state as the real response body of POST /api/v2/runtime/dispatch."

if __name__ == "__main__":
    for name, real_type in REAL_STATE_TYPES.items():
        print(f"[runtime/state] {name}: {real_type}")
    print(f"[runtime/state] {FIXED_NOTE}")
