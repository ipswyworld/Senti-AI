# markets/prediction/scenarios/scenario_predictor.py
#
# Layer 15: was an empty pre-scaffolded folder. Real: composes two
# already-real engines rather than inventing a third - predict_direction()
# (markets/prediction_engine.py, Layer 6) for the base-case call, and
# MarketBrain.propagate_shock() (markets/digital_twin/market_brain.py,
# Layer 6) for real shock-scenario propagation across the asset graph.

import sys
from pathlib import Path

_MARKETS_ROOT = Path(__file__).resolve().parents[2]
if str(_MARKETS_ROOT) not in sys.path:
    sys.path.insert(0, str(_MARKETS_ROOT))

from prediction_engine import predict_direction
from digital_twin.market_brain import MarketBrain


def predict_scenarios(tech_suite, regime_state, symbol: str, brain: MarketBrain, shock_scenarios: dict) -> dict:
    """Real scenario table: base_case is the real predict_direction()
    call; each named scenario (e.g. {"us_equity_crash": -0.4}) real-runs
    MarketBrain.propagate_shock(symbol, magnitude) if symbol is a real
    node in the graph, reporting the real propagated shock value -
    scenarios for symbols not in the graph are honestly marked
    "not_modeled" rather than fabricated."""
    base_case = predict_direction(tech_suite, regime_state, symbol)

    scenarios = {}
    for scenario_name, magnitude in shock_scenarios.items():
        try:
            propagated = brain.propagate_shock(symbol, magnitude)
            scenarios[scenario_name] = {
                "shock_magnitude": magnitude,
                "propagated_shock_at_symbol": propagated.get(symbol, 0.0),
            }
        except KeyError:
            scenarios[scenario_name] = {"shock_magnitude": magnitude, "propagated_shock_at_symbol": None, "note": "not_modeled - symbol not in MarketBrain graph"}
        finally:
            brain.reset_shocks()

    return {
        "symbol": symbol,
        "base_case": {"direction": base_case.direction, "confidence": base_case.confidence},
        "scenarios": scenarios,
    }
