# memory/indexing/_fabric_redirect.py
#
# Layer 12: memory/CHARTER.md's explicit decision - memory indexing is
# NOT built here. Real implementation: swarms/memory_sync/src/
# indexing.rs (already real).

REAL_BACKEND = "swarms/memory_sync/src/indexing.rs"

if __name__ == "__main__":
    print(f"[memory/indexing] real implementation lives at {REAL_BACKEND} - see memory/CHARTER.md")
