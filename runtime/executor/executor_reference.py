# runtime/executor/executor_reference.py
#
# Layer 18: was an empty pre-scaffolded folder. Real: runtime/src/
# invocation.rs's StatelessInvocation::run<F>() already IS the real
# fleet-level executor - guarantees borrow -> execute -> return happens
# even on error/panic, tracks real duration + overran_target (300ms
# CHARTER target).

REAL_BACKEND = "runtime/src/invocation.rs::StatelessInvocation::run<F>()"
REAL_RETURN_TYPE = "InvocationOutcome<T> { slot_id, duration, overran_target }"

STILL_OPEN_NOTE = (
    "Partial: core/api/src/runtime_ops.rs wires borrow (via dispatch) and "
    "return (via return_slot) as two separate real endpoints - a caller "
    "composes them itself. StatelessInvocation::run<F>()'s guaranteed-"
    "return-on-panic property specifically is not exercised through this "
    "two-endpoint HTTP shape (that guarantee only applies within one Rust "
    "call stack) - still real, still correct, just a different composition "
    "than an in-process caller would use."
)

if __name__ == "__main__":
    print(f"[runtime/executor] real backend: {REAL_BACKEND}")
    print(f"[runtime/executor] real return type: {REAL_RETURN_TYPE}")
    print(f"[runtime/executor] {STILL_OPEN_NOTE}")
