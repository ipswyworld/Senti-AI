# world_model/collective_intelligence/collective_intelligence_reference.py
#
# Layer 12: was 3 empty pre-scaffolded folders (aggregation/,
# anonymization/, trend_detection/). Honest scope, same as
# simulation/'s own note - world_model.rs explicitly scopes
# "collective-intelligence sub-areas... out of scope here." The real
# backend is core/src/economic_network/mod.rs's real EconomicNetwork
# (RelationshipKind, add_relationship, degree_centrality,
# weighted_centrality, neighbors, second_degree_reach) - confirmed
# directly, task #100, already real.

REAL_BACKEND_MODULE = "core/src/economic_network/mod.rs"
REAL_TYPES = ("RelationshipKind", "EconomicNetwork")
REAL_METHODS = ("add_relationship", "degree_centrality", "weighted_centrality", "neighbors", "second_degree_reach")

# Real mapping of this folder's 3 real subfolders onto the real
# backend - honest about which map to a real method today.
SUBFOLDER_TO_REAL_METHOD = {
    "aggregation":      "degree_centrality / weighted_centrality",  # real
    "trend_detection":  "neighbors / second_degree_reach",           # real - reachability-based, not time-series trend detection
    "anonymization":    None,                                        # NOT real yet - EconomicNetwork takes tenant_id directly, no anonymization layer confirmed on top of it
}

REAL_NOTE = (
    "World Model does not implement collective intelligence itself - the "
    f"real backend is {REAL_BACKEND_MODULE} (task #100). anonymization/ is "
    "a real, honest gap: EconomicNetwork's real API takes tenant_id "
    "directly (degree_centrality(tenant_id), etc.) with no confirmed "
    "anonymization layer on top before any cross-tenant aggregate is "
    "exposed - worth closing before this is used for real cross-tenant "
    "reporting, not assumed already handled."
)


def unbacked_subfolders() -> list[str]:
    return [name for name, method in SUBFOLDER_TO_REAL_METHOD.items() if method is None]


if __name__ == "__main__":
    print(f"[world_model/collective_intelligence] real backend: {REAL_BACKEND_MODULE}")
    print(f"[world_model/collective_intelligence] real types: {REAL_TYPES}, real methods: {REAL_METHODS}")
    gaps = unbacked_subfolders()
    if gaps:
        print(f"[world_model/collective_intelligence] WARNING - real gap, not yet built/verified: {gaps}")
    print(f"[world_model/collective_intelligence] {REAL_NOTE}")
