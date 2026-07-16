# sdk/py/_folded.py
#
# Layer 19, Part 5: fold-don't-delete note (same convention used
# throughout this session). This folder is an empty duplicate of the
# real, canonical Python SDK client - see sdk/python/ (real SentiClient
# + response dataclasses, ~150-190 lines). Nothing new added here;
# sdk/CHARTER.md gates new SDK languages on Layer 19 Part 2's MCP work
# (now done, see connectors/ai/mcp/), so a real sdk/py/ variant is
# sequenced as separate follow-up work, not this pass.

CANONICAL = "sdk/python/"

if __name__ == "__main__":
    print(f"[sdk/py] folded - canonical real client lives at: {CANONICAL}")
