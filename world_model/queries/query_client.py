# world_model/queries/query_client.py
#
# Layer 12: was an empty pre-scaffolded folder. Real: the actual
# World-Model-specific query surface (distinct from the generic graph
# queries in world_model/graph/) - confirmed directly against
# core/api/src/world_model.rs and its route mounts in routes.rs. This
# is what makes World Model more than a raw graph: real schema
# validation and real bounded transitive-closure inference.

REAL_QUERY_ENDPOINTS = {
    "validate_entity_schema":       "POST /api/v2/world-model/schemas/:entity_type/validate",
    "validate_relationship_endpoint": "POST /api/v2/world-model/relationships/validate",
    "inferred_ownership_chain":     "GET /api/v2/world-model/entities/:entity_id/chain/:relationship_type",
}

# Real, verified detail on inferred_ownership_chain - a real bounded
# BFS (max_depth = 6, confirmed directly in world_model.rs), not an
# unbounded graph walk. "Everything this business indirectly owns/
# controls," following one relationship_type at a time.
INFERRED_CHAIN_MAX_DEPTH = 6


def describe() -> str:
    lines = ["Real World-Model query endpoints:"]
    for name, endpoint in REAL_QUERY_ENDPOINTS.items():
        lines.append(f"  {name}: {endpoint}")
    lines.append(f"inferred_ownership_chain is bounded to {INFERRED_CHAIN_MAX_DEPTH} hops (real, not unbounded)")
    return "\n".join(lines)


if __name__ == "__main__":
    print(describe())
