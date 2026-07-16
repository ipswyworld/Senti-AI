# runtime/sessions/sessions_gap.py
#
# Layer 18: was an empty pre-scaffolded folder. Real, honest gap -
# confirmed by reading all 4 real runtime/src/ files directly
# (pool_manager.rs, scheduler.rs, resource_manager.rs, invocation.rs):
# none track a cross-invocation "session" concept at the fleet layer -
# each StatelessInvocation::run() is genuinely stateless and
# independent by design (per the CHARTER's own "~300ms lifetime,
# borrow->reset->clear->return" framing). A caller-facing session
# concept (e.g. "this conversation spans 5 separate stateless pool
# borrows") would need to be tracked by the CALLER (core/api's own
# conversation_id, already real elsewhere - e.g.
# omnichannel::normalizer::NormalizedEvent.conversation_id), not
# invented as new fleet-runtime state.

REAL_ADJACENT_BACKEND = "core/api's own conversation_id tracking (e.g. omnichannel::normalizer::NormalizedEvent.conversation_id, already real) - the caller's job, not the fleet layer's"

REAL_GAP = (
    "No fleet-level session concept exists, and per the CHARTER's own "
    "stateless-instantiation design, one arguably shouldn't - each "
    "borrow is independent by design. If a cross-invocation session "
    "abstraction is ever needed at the fleet layer specifically (not "
    "already covered by caller-side conversation_id tracking), it does "
    "not exist yet."
)

if __name__ == "__main__":
    print(f"[runtime/sessions] real adjacent backend: {REAL_ADJACENT_BACKEND}")
    print(f"[runtime/sessions] REAL GAP: {REAL_GAP}")
