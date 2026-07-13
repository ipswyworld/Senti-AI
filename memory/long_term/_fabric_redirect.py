# memory/long_term/_fabric_redirect.py
#
# Layer 12: memory/CHARTER.md's explicit decision - long-term/durable
# memory is NOT built here. Real implementations, closest matches in
# swarms/memory_sync: institutional_memory.rs (org-level durable
# memory) and business_memory.rs (tenant-level durable memory) - no
# single "long_term_memory.rs" file exists because the fabric already
# splits durability by scope (business/institutional/user/mission)
# rather than by a generic "long term" bucket.

REAL_BACKENDS = ("swarms/memory_sync/src/institutional_memory.rs", "swarms/memory_sync/src/business_memory.rs")

if __name__ == "__main__":
    print(f"[memory/long_term] closest real implementations: {REAL_BACKENDS} - see memory/CHARTER.md")
