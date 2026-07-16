# runtime/queues/queues_reference.py
#
# Layer 18: was an empty pre-scaffolded folder. Real: FleetScheduler
# (runtime/src/scheduler.rs) already owns one real priority queue per
# agent_role - reuses senti_agent_runtime::AgentScheduler's own real
# ScheduledTask/TaskPriority queue as the backing store for requests
# that must wait, per that file's own explicit comment: "rather than
# inventing a second queue type."

REAL_BACKEND = "runtime/src/scheduler.rs::FleetScheduler.role_queues (HashMap<String, senti_agent_runtime::AgentScheduler>)"
REAL_NOTE = "One real AgentScheduler priority queue per agent_role - not a second queue implementation."

FIXED_NOTE = "FIXED: reached for real whenever POST /api/v2/runtime/dispatch's pool is at capacity (core/api/src/runtime_ops.rs)."

if __name__ == "__main__":
    print(f"[runtime/queues] real backend: {REAL_BACKEND}")
    print(f"[runtime/queues] {REAL_NOTE}")
    print(f"[runtime/queues] {FIXED_NOTE}")
