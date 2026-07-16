# markets/digital_twin/propagation/propagation_reference.py
#
# Layer 15: was an empty pre-scaffolded folder. Real, reference-only:
# MarketBrain.propagate_shock() (markets/digital_twin/market_brain.py,
# real) already does real BFS shock propagation with per-hop decay -
# this leaf folder's job is documented here, not a second propagation
# engine.

REAL_METHOD = "MarketBrain.propagate_shock(origin_node, magnitude) -> dict"
REAL_ALGORITHM = "Real BFS, per-hop decay (edge_weight * magnitude * decay_per_hop^hop), hop-bounded by max_hops"

if __name__ == "__main__":
    print(f"[digital_twin/propagation] real method: {REAL_METHOD}")
    print(f"[digital_twin/propagation] real algorithm: {REAL_ALGORITHM}")
