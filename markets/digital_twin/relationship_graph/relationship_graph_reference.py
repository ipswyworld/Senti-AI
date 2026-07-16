# markets/digital_twin/relationship_graph/relationship_graph_reference.py
#
# Layer 15: was an empty pre-scaffolded folder. Real, reference-only:
# MarketBrain.add_relationship() + the new (this pass) .neighbors()
# read method (markets/digital_twin/market_brain.py) already own real
# weighted-directed-edge state - this leaf folder's job is documented
# here, not a second edge store.

REAL_METHODS = [
    "MarketBrain.add_relationship(from_node, to_node, weight) -> None",
    "MarketBrain.neighbors(node_id) -> list[(to_node, weight)]  (added Layer 15, for markets/portfolio/hedging/)",
]
REAL_NOTE = "weight in [-1.0, 1.0]: positive = correlated, negative = inversely correlated."

if __name__ == "__main__":
    for m in REAL_METHODS:
        print(f"[digital_twin/relationship_graph] real method: {m}")
    print(f"[digital_twin/relationship_graph] {REAL_NOTE}")
