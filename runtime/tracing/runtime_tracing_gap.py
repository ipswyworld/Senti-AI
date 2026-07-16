# runtime/tracing/runtime_tracing_gap.py
#
# Layer 18: was an empty pre-scaffolded folder. Real, honest gap - same
# root cause as the rest of runtime/'s observability half. The real
# OTel setup (core/api/src/observability/tracing_setup.rs::
# init_otlp_tracer, confirmed real and already exported to Jaeger/Tempo)
# is ready to reuse - spans wrapping pool borrow/return, dispatch
# decisions, and StatelessInvocation::run would be real code, but with
# nothing calling the underlying pool/scheduler, no span would ever be
# emitted in production today.

REAL_BACKEND_TO_REUSE = "core/api/src/observability/tracing_setup.rs::init_otlp_tracer (real, already exports to Jaeger/Tempo via OTLP)"
REAL_GAP = "Same root cause as runtime/api/runtime_api_gap.py - see that file."

FIXED_NOTE = "FIXED, same pass: core/api/src/runtime_ops.rs's dispatch/return_slot handlers carry #[tracing::instrument] - the already-installed global OTel subscriber (tracing_setup.rs's init(), unchanged) automatically exports these as real spans the moment a real request hits them. No second tracer init needed - confirmed init_otlp_tracer() already runs at service startup, not per-module."

if __name__ == "__main__":
    print(f"[runtime/tracing] real backend to reuse once wired: {REAL_BACKEND_TO_REUSE}")
    print(f"[runtime/tracing] REAL GAP (historical): {REAL_GAP}")
    print(f"[runtime/tracing] {FIXED_NOTE}")
