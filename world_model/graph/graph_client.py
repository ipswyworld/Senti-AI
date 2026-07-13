# world_model/graph/graph_client.py
#
# Layer 12: was an empty pre-scaffolded folder. Real: World Model is
# explicitly built ON TOP OF the Knowledge Graph's real kg_entities/
# kg_relationships tables and real HTTP surface (core/api/src/
# knowledge_graph.rs's own header: "not a separate graph store"),
# confirmed directly. This is the real route catalog Python-side
# callers use to reach the actual graph store - no separate storage,
# matching world_model.rs's own explicit design decision.

REAL_GRAPH_ENDPOINTS = {
    "create_entity":        "POST /api/v2/kg/entities",
    "get_entity":            "GET /api/v2/kg/entities/:id",
    "get_neighbors":         "GET /api/v2/kg/entities/:id/neighbors",
    "create_relationship":  "POST /api/v2/kg/relationships",
    "find_path":              "GET /api/v2/kg/path/:from_id/:to_id",
}

REAL_BACKING_TABLES = ("kg_entities", "kg_relationships")

REAL_NOTE = (
    "world_model has no separate graph storage - it validates/infers over "
    "the same kg_entities/kg_relationships tables the generic Knowledge "
    "Graph (core/api/src/knowledge_graph.rs) already owns. Real World-Model-"
    "specific validation/inference lives at the world_model/queries/ "
    "endpoints, not here."
)

if __name__ == "__main__":
    print(f"[world_model/graph] backed by real tables: {REAL_BACKING_TABLES}")
    for name, endpoint in REAL_GRAPH_ENDPOINTS.items():
        print(f"  {name}: {endpoint}")
    print(f"[world_model/graph] {REAL_NOTE}")
