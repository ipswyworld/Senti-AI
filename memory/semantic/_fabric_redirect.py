# memory/semantic/_fabric_redirect.py
#
# Layer 12: memory/CHARTER.md's explicit decision - semantic memory
# infrastructure (concepts/, embeddings/, entities/, facts/,
# relationships/) is NOT built here. The real implementation is
# swarms/memory_sync/src/semantic_memory.rs, already real. Do not
# migrate or duplicate it here. Note the naming overlap with
# world_model/entities and world_model/relationships is real but
# distinct - swarms/memory_sync's semantic memory is per-agent/
# per-conversation recall, world_model's entity graph is the
# structured, validated, cross-conversation reality model.

REAL_BACKEND = "swarms/memory_sync/src/semantic_memory.rs"

if __name__ == "__main__":
    print(f"[memory/semantic] real implementation lives at {REAL_BACKEND} - see memory/CHARTER.md")
