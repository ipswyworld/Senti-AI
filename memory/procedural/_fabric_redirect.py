# memory/procedural/_fabric_redirect.py
#
# Layer 12: memory/CHARTER.md's explicit decision - procedural memory
# infrastructure (automation/, execution_patterns/, skills/,
# workflows/) is NOT built here. The real implementation is
# swarms/memory_sync/src/procedural_memory.rs, already real. Do not
# migrate or duplicate it here.

REAL_BACKEND = "swarms/memory_sync/src/procedural_memory.rs"

if __name__ == "__main__":
    print(f"[memory/procedural] real implementation lives at {REAL_BACKEND} - see memory/CHARTER.md")
