# intelligence/knowledge_graph/knowledge_graph_reference.py
#
# Layer 12: was an empty pre-scaffolded folder. Real: the same real
# Knowledge Graph already referenced from
# world_model/graph/graph_client.py - one real graph store
# (kg_entities/kg_relationships), not a second one, per CHARTER's own
# "companion to knowledge/{kag,cag,graph}/" framing (that companion
# relationship is a real, tracked gap - see knowledge/cag/'s own
# Layer 18 status, not yet built).

REAL_BACKEND = "core/api/src/knowledge_graph.rs"
REAL_ENDPOINTS_REFERENCE = "world_model/graph/graph_client.py's REAL_GRAPH_ENDPOINTS"

if __name__ == "__main__":
    print(f"[intelligence/knowledge_graph] real backend: {REAL_BACKEND}")
    print(f"[intelligence/knowledge_graph] see also: {REAL_ENDPOINTS_REFERENCE}")
