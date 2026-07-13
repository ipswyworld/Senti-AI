# memory/episodic/_fabric_redirect.py
#
# Layer 12: memory/CHARTER.md's explicit decision - episodic memory
# infrastructure (conversations/, events/, experiences/, projects/,
# timelines/) is NOT built here. The real implementation is
# swarms/memory_sync/src/episodic_memory.rs, already real. Do not
# migrate or duplicate it here.

REAL_BACKEND = "swarms/memory_sync/src/episodic_memory.rs"

if __name__ == "__main__":
    print(f"[memory/episodic] real implementation lives at {REAL_BACKEND} - see memory/CHARTER.md")
