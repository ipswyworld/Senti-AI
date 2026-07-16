# markets/research_institute/knowledge_graph/kg_reference.py
#
# Layer 15: was an empty pre-scaffolded folder. Real, reference-only:
# the real graph engine for markets research already exists -
# markets/digital_twin/market_brain.py's MarketBrain (weighted directed
# graph, real BFS propagation) - do not build a second graph store here.

REAL_BACKEND = "markets/digital_twin/market_brain.py::MarketBrain"
REAL_NOTE = (
    "research_institute's knowledge-graph need is the same real graph "
    "digital_twin/ already provides (add_node/add_relationship/"
    "neighbors/propagate_shock) - a second implementation would "
    "duplicate real, working graph logic."
)

if __name__ == "__main__":
    print(f"[research_institute/knowledge_graph] real backend: {REAL_BACKEND}")
    print(f"[research_institute/knowledge_graph] {REAL_NOTE}")
