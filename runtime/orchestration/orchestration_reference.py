# runtime/orchestration/orchestration_reference.py
#
# Layer 18: was an empty pre-scaffolded folder. Real: the real fleet-
# level orchestrator, composing everything runtime/src/ provides, is
# swarms/control_plane::SentiAgentSystem (task #161, real, now actually
# booted from core/api/src/main.rs) - it owns the real AgentRegistry,
# TeamSwarm, PlatformSwarm, and active_customer_swarms map.
# runtime/src/{pool_manager,scheduler,resource_manager,invocation}.rs
# is the stateless-pool-instance layer SentiAgentSystem's swarms could
# draw from once wired together - that wiring itself doesn't exist yet
# (an honest, separate gap from orchestration existing at all).

REAL_BACKEND = "swarms/control_plane::SentiAgentSystem (task #161, real, booted from core/api/src/main.rs)"

REAL_GAP_NOTE = (
    "SentiAgentSystem and runtime/'s pool/scheduler/resource_manager "
    "are both real but not wired to each other - TeamSwarm/PlatformSwarm "
    "hydrate agents directly (see swarms/team_swarm/src/loader.rs), they "
    "do not currently borrow pooled instances through runtime/src/"
    "pool_manager.rs. Composing them is real, separate future work."
)

STILL_OPEN_NOTE = "Still open: SentiAgentSystem's TeamSwarm/PlatformSwarm still hydrate agents directly, not through runtime/'s pool. The pool (registered per real agent role from swarm_system.registry, core/api/src/main.rs) is now real and live, but is a second real capability alongside TeamSwarm/PlatformSwarm, not yet composed with them."

if __name__ == "__main__":
    print(f"[runtime/orchestration] real backend: {REAL_BACKEND}")
    print(f"[runtime/orchestration] {REAL_GAP_NOTE}")
    print(f"[runtime/orchestration] {STILL_OPEN_NOTE}")
