# markets/digital_twin/updates/updates_reference.py
#
# Layer 15: was an empty pre-scaffolded folder. Real, reference-only:
# MarketBrain.current_state() (read the real accumulated shock per
# node) and reset_shocks() (real state reset between scenario runs) -
# markets/digital_twin/market_brain.py, real - are the update/state-
# transition surface this leaf folder is named for.

REAL_METHODS = [
    "MarketBrain.current_state() -> dict[node_id, current_shock]",
    "MarketBrain.reset_shocks() -> None",
]

if __name__ == "__main__":
    for m in REAL_METHODS:
        print(f"[digital_twin/updates] real method: {m}")
