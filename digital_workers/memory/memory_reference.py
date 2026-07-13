# digital_workers/memory/memory_reference.py
#
# Layer 12: was an empty pre-scaffolded folder. Real: per SENTI_TODO's
# own framing ("shared plumbing... over the same agent runtime/tool-
# binding/memory infra already being built - not a second agent
# system"), persona memory is the real swarms/memory_sync fabric
# (user_memory.rs/business_memory.rs/institutional_memory.rs match the
# three real tiers exactly) - not a separate persona-memory system.

REAL_BACKENDS_BY_TIER = {
    "personal":      "swarms/memory_sync/src/user_memory.rs",
    "business":      "swarms/memory_sync/src/business_memory.rs",
    "institutional": "swarms/memory_sync/src/institutional_memory.rs",
}

if __name__ == "__main__":
    for tier, backend in REAL_BACKENDS_BY_TIER.items():
        print(f"[digital_workers/memory] {tier}: {backend}")
