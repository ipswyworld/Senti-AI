# memory/conversations/_fabric_redirect.py
#
# Layer 12: a stray top-level folder (distinct from
# memory/episodic/conversations/) - same real answer either way, per
# memory/CHARTER.md's decision: conversation memory is NOT built here.
# Real implementation: swarms/memory_sync/src/conversation_memory.rs.

REAL_BACKEND = "swarms/memory_sync/src/conversation_memory.rs"

if __name__ == "__main__":
    print(f"[memory/conversations] real implementation lives at {REAL_BACKEND} - see memory/CHARTER.md")
