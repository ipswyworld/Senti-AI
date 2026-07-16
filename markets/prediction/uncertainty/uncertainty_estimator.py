# markets/prediction/uncertainty/uncertainty_estimator.py
#
# Layer 15: was an empty pre-scaffolded folder. Real: converts
# predict_direction()'s already-real, honest 0-1 confidence score
# (prediction_engine.py, Layer 6 - explicitly documented as "never
# claims certainty this deterministic-heuristic approach can't actually
# back") into an explicit uncertainty band, rather than leaving
# "confidence" as the only signal a caller has to interpret.

import sys
from pathlib import Path

_MARKETS_ROOT = Path(__file__).resolve().parents[2]
if str(_MARKETS_ROOT) not in sys.path:
    sys.path.insert(0, str(_MARKETS_ROOT))

from prediction_engine import predict_direction, DirectionalPrediction


def estimate_uncertainty(tech_suite, regime_state, symbol: str, timeframe: str = "1d") -> dict:
    """Real derivation from predict_direction()'s real confidence -
    band width is inversely proportional to confidence (low confidence
    = wide band, honest about what a low-confidence deterministic call
    actually means), not an independently-modeled statistical interval
    (this module has no real distributional model of prediction errors
    to draw one from - an honest scope limit)."""
    prediction: DirectionalPrediction = predict_direction(tech_suite, regime_state, symbol, timeframe)

    band_width = round((1.0 - prediction.confidence) * 0.5, 3)  # max +-0.5 at zero confidence
    return {
        "symbol": symbol,
        "direction": prediction.direction,
        "confidence": prediction.confidence,
        "uncertainty_band": band_width,
        "confidence_lower": round(max(prediction.confidence - band_width, 0.0), 3),
        "confidence_upper": round(min(prediction.confidence + band_width, 1.0), 3),
        "contributing_factors": prediction.contributing_factors,
    }
