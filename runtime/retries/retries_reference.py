# runtime/retries/retries_reference.py
#
# Layer 18: was an empty pre-scaffolded folder. Real, same backend as
# runtime/recovery/ - agents/lifecycle::store::LifecycleStore's real
# recovery_attempts counter IS the real retry count (a retry, in this
# codebase's real model, is one more recovery attempt on the same
# agent instance) - not a second, independently-tracked retry counter.

REAL_BACKEND = "agents/lifecycle::store::LifecycleStore.recovery_attempts (same real counter runtime/recovery/ references)"

if __name__ == "__main__":
    print(f"[runtime/retries] real backend: {REAL_BACKEND}")
