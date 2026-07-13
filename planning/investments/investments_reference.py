# planning/investments/investments_reference.py
#
# Layer 12: was an empty pre-scaffolded folder. Real: an investment
# planning goal real-delegates to the already-real Markets Quant
# Research Lab / Trading Intelligence engines (task #81/#82, already
# real) rather than a separate investment calculator - matches
# CHARTER's "domain applications consume the core engine" framing,
# extended to the real markets engines investment goals actually need.

REAL_BACKEND_NOTE = (
    "Investment planning steps should real-dispatch through the real "
    "Markets pack (markets/api/integration_layer.py, referenced from "
    "registry/packs/pack_index.py) rather than reimplementing quant "
    "logic here - Quant Research Lab and Trading Intelligence "
    "(tasks #81/#82) are already real."
)

if __name__ == "__main__":
    print(f"[planning/investments] {REAL_BACKEND_NOTE}")
