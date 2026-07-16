# runtime/checkpoints/checkpoints_reference.py
#
# Layer 18: was an empty pre-scaffolded folder. Real: fleet-level
# checkpointing composes agents/lifecycle::LifecycleStore's already-real,
# generic, DashMap-backed checkpoint store (task #161, wired to a real
# HTTP endpoint this same session) rather than building a second
# checkpoint mechanism scoped only to the fleet/pool layer.

REAL_BACKEND = "agents/lifecycle::store::LifecycleStore (add_checkpoint/latest_checkpoint), wired via core/api/src/agent_ops.rs"
REAL_ENDPOINT = "GET /api/v2/agents/:key/lifecycle"

if __name__ == "__main__":
    print(f"[runtime/checkpoints] real backend: {REAL_BACKEND}")
    print(f"[runtime/checkpoints] real endpoint: {REAL_ENDPOINT}")
