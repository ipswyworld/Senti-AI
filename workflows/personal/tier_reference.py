# workflows/personal/tier_reference.py
#
# Layer 12: was an empty pre-scaffolded folder (one of 3 tier-specific
# application folders: personal/, business/, institutional/). Real:
# workflows.rs's engine is tier-agnostic (any caller with a real
# Claims/tenant_id can start a workflow) - tier-specific behavior
# should real-compose the same tier-ranking already established in
# swarms/customer_swarm::CustomerSwarmPermissions (personal < business
# < institutional < internal, Layer 10) rather than a fourth tier
# system.

REAL_TIER_RANKING_REFERENCE = "swarms/customer_swarm::CustomerSwarmPermissions::tier_satisfies (Layer 10)"
TIER = "personal"

if __name__ == "__main__":
    print(f"[workflows/{TIER}] real tier-ranking reference: {REAL_TIER_RANKING_REFERENCE}")
