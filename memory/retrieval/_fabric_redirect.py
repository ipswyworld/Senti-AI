# memory/retrieval/_fabric_redirect.py
#
# Layer 12: memory/CHARTER.md's explicit decision - memory retrieval
# is NOT built here. Real implementation: swarms/memory_sync/src/
# retrieval.rs (already real).

REAL_BACKEND = "swarms/memory_sync/src/retrieval.rs"

if __name__ == "__main__":
    print(f"[memory/retrieval] real implementation lives at {REAL_BACKEND} - see memory/CHARTER.md")
