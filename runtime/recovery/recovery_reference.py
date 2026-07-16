# runtime/recovery/recovery_reference.py
#
# Layer 18: was an empty pre-scaffolded folder. Real: agents/lifecycle::
# LifecycleStore already tracks real recovery attempts
# (increment_recovery_attempts/reset_recovery_attempts, task #10/#161)
# and the real Suspended -> Recovering -> Executing state-machine
# transitions (agents/lifecycle::state_machine::LifecycleManager,
# already real and tested) - fleet-level recovery composes this rather
# than duplicating recovery-attempt tracking at the pool layer too.

REAL_BACKEND = "agents/lifecycle::store::LifecycleStore (increment_recovery_attempts/reset_recovery_attempts) + state_machine::LifecycleManager (Suspended->Recovering->Executing)"
REAL_ENDPOINT = "POST /api/v2/agents/:key/lifecycle/transition"

if __name__ == "__main__":
    print(f"[runtime/recovery] real backend: {REAL_BACKEND}")
    print(f"[runtime/recovery] real endpoint: {REAL_ENDPOINT}")
