# runtime/pipeline/pipeline_reference.py
#
# Layer 18: was an empty pre-scaffolded folder. Real: the "pipeline"
# runtime/CHARTER.md describes (stateless instantiation: request ->
# load context/memory/policies -> execute -> save -> destroy, ~300ms
# lifetime) is exactly what runtime/src/invocation.rs's
# StatelessInvocation::run<F>() already implements, composed with
# runtime/src/pool_manager.rs's real borrow/reset_and_return - the real
# pipeline is the composition of these two already-real pieces, not a
# third module.

REAL_BACKEND = "runtime/src/invocation.rs::StatelessInvocation::run<F>() composed with runtime/src/pool_manager.rs::AgentPoolManager::borrow/reset_and_return"
REAL_LIFECYCLE = "request -> borrow (pool_manager) -> execute (run<F>) -> reset_and_return (pool_manager), ~300ms target"

FIXED_NOTE = "FIXED: the borrow half is real and live (POST /api/v2/runtime/dispatch); the return half is real and live (POST /api/v2/runtime/pool/:agent_role/return/:slot_id) - see runtime/executor/executor_reference.py for the honest note on how this two-endpoint HTTP shape differs from StatelessInvocation::run<F>()'s single-call-stack guarantee."

if __name__ == "__main__":
    print(f"[runtime/pipeline] real backend: {REAL_BACKEND}")
    print(f"[runtime/pipeline] real lifecycle: {REAL_LIFECYCLE}")
    print(f"[runtime/pipeline] {FIXED_NOTE}")
