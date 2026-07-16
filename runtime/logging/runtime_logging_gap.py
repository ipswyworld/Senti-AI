# runtime/logging/runtime_logging_gap.py
#
# Layer 18: was an empty pre-scaffolded folder. Real, honest gap - same
# root cause as runtime/api/'s and runtime/metrics/'s gaps. The
# `tracing` crate conventions already used throughout core/api are
# real and ready to reuse the moment runtime/'s pool/scheduler code
# path is reachable - logging code written against an unreachable path
# would never emit a real log line in production.

REAL_ADJACENT_PATTERN = "tracing::info!/warn!/error! - already the real convention throughout core/api, ready to reuse"
REAL_GAP = "Same root cause as runtime/api/runtime_api_gap.py - see that file."

FIXED_NOTE = "FIXED, same pass: core/api/src/runtime_ops.rs's dispatch/return_slot/set_quota handlers now emit real tracing::info!/warn! on every real dispatch decision, pool return, and quota change - not permanently silent."

if __name__ == "__main__":
    print(f"[runtime/logging] real adjacent pattern to reuse: {REAL_ADJACENT_PATTERN}")
    print(f"[runtime/logging] REAL GAP (historical): {REAL_GAP}")
    print(f"[runtime/logging] {FIXED_NOTE}")
