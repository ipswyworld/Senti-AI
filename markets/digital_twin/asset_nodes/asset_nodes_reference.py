# markets/digital_twin/asset_nodes/asset_nodes_reference.py
#
# Layer 15: was an empty pre-scaffolded folder. Real, reference-only per
# this pass's plan: MarketBrain (markets/digital_twin/market_brain.py,
# real) already owns real node state - add_node()/AssetNode - this leaf
# folder's job is documented here, not a second node representation.

REAL_METHOD = "MarketBrain.add_node(node_id, node_type) -> AssetNode"
REAL_TYPES = ["equity", "sector", "country", "macro_indicator", "crypto", "commodity"]

if __name__ == "__main__":
    print(f"[digital_twin/asset_nodes] real method: {REAL_METHOD}")
    print(f"[digital_twin/asset_nodes] real node types: {REAL_TYPES}")
