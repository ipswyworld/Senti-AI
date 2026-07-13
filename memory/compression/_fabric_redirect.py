# memory/compression/_fabric_redirect.py
#
# Layer 12: memory/CHARTER.md's explicit decision - memory compression
# is NOT built here. Real implementation: swarms/memory_sync/src/
# compression.rs (already real).

REAL_BACKEND = "swarms/memory_sync/src/compression.rs"

if __name__ == "__main__":
    print(f"[memory/compression] real implementation lives at {REAL_BACKEND} - see memory/CHARTER.md")
