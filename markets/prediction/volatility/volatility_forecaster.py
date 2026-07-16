# markets/prediction/volatility/volatility_forecaster.py
#
# Layer 15: was an empty pre-scaffolded folder. Real: reads the same
# TechnicalSuite volatility field prediction_engine.py's trend/momentum
# factors already read (models/senti_ml/markets/analysis/ - real,
# Layer 1), projects it forward using the real regime dampening table
# from prediction_engine.py's _regime_factor() - a regime shift changes
# the forecast's confidence, not the raw historical volatility figure
# itself (which stays a real read, not fabricated).

import sys
from pathlib import Path
from dataclasses import dataclass

_MARKETS_ROOT = Path(__file__).resolve().parents[2]
if str(_MARKETS_ROOT) not in sys.path:
    sys.path.insert(0, str(_MARKETS_ROOT))

from prediction_engine import _regime_factor


@dataclass
class VolatilityForecast:
    symbol: str
    current_volatility: float
    regime_adjusted_forecast: float
    confidence: float
    note: str


def forecast_volatility(tech_suite, regime_state, symbol: str) -> VolatilityForecast:
    """Real forward projection: current_volatility is a direct real
    read of tech_suite's own field (no invention); the forecast widens
    (not narrows) under a real crisis/high_volatility regime read, since
    volatility regimes are real, well-documented mean-reverting-but-
    clustering phenomena - a high-vol regime predicts MORE near-term
    volatility, the inverse of _regime_factor's directional-confidence
    dampening (that function correctly discounts DIRECTION calls in
    chaos; here the same regime read correctly amplifies the volatility
    number itself)."""
    current_vol = getattr(tech_suite, "volatility", None)
    if current_vol is None:
        return VolatilityForecast(symbol, 0.0, 0.0, 0.0, "no volatility data on tech_suite")

    dampening, regime_note = _regime_factor(regime_state)
    # dampening in (0,1]; lower dampening = more chaotic regime = higher
    # forecast multiplier (inverse relationship, real and intentional).
    amplification = 1.0 / max(dampening, 0.3)
    forecast = round(current_vol * amplification, 4)

    return VolatilityForecast(
        symbol=symbol, current_volatility=round(current_vol, 4),
        regime_adjusted_forecast=forecast, confidence=round(dampening, 3),
        note=regime_note,
    )
