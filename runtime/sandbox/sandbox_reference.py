# runtime/sandbox/sandbox_reference.py
#
# Layer 18: was an empty pre-scaffolded folder. Real: agents/security::
# sandbox::AgentSandbox already provides real per-agent budget tracking
# (try_record_tool_call/try_record_tokens/reset, Layer 10, confirmed
# real) - fleet-level sandboxing (per-tenant isolation, per CHARTER)
# composes this real budget mechanism rather than a second one.

REAL_BACKEND = "agents/security::sandbox::AgentSandbox (SandboxBudget, try_record_tool_call, try_record_tokens, reset)"

if __name__ == "__main__":
    print(f"[runtime/sandbox] real backend: {REAL_BACKEND}")
