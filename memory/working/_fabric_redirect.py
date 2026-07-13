# memory/working/_fabric_redirect.py
#
# Layer 12: memory/CHARTER.md's explicit decision - working memory
# infrastructure (active_tasks/, conversation/, session_state/,
# temporary_context/, tool_outputs/) is NOT built here. The real
# implementation is swarms/memory_sync/src/working_memory.rs, already
# real and already used by other swarm crates. Do not migrate or
# duplicate it here.

REAL_BACKEND = "swarms/memory_sync/src/working_memory.rs"

if __name__ == "__main__":
    print(f"[memory/working] real implementation lives at {REAL_BACKEND} - see memory/CHARTER.md")
