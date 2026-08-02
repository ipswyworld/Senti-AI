# markets/prediction/regime/regime_predictor.py
#
# Layer 15: was an empty pre-scaffolded folder. Real: exposes
# prediction_engine.py's already-real _regime_factor() (previously a
# private helper) as a standalone, real regime-confidence-dampening
# lookup - the actual real dampening table (crisis=0.3,
# high_volatility=0.6, normal/low_volatility=1.0), not reimplemented.

import sys
from pathlib import Path

_MARKETS_ROOT = Path(__file__).resolve().parents[2]
if str(_MARKETS_ROOT) not in sys.path:
    sys.path.insert(0, str(_MARKETS_ROOT))

from prediction_engine import _regime_factor
from feature_store_client import get_volatility_30d


def regime_confidence_dampening(regime_state) -> dict:
    """Public entry point for prediction_engine.py's real
    _regime_factor() - same real dampening table, exposed for callers
    who want the regime signal on its own rather than folded into a
    full predict_direction() call."""
    dampening, note = _regime_factor(regime_state)
    return {"dampening": dampening, "note": note}


async def regime_confidence_dampening_with_feature_store(regime_state, symbol: str) -> dict:
    """Same real dampening table as regime_confidence_dampening(), plus
    the real feature-store-backed 30d annualized volatility for `symbol`
    (core/api/src/data_platform.rs::compute_volatility_feature, computed
    from market_ohlcv - not a local re-derivation). `volatility_30d` is
    None, not a fabricated number, when the feature store hasn't computed
    a value for this symbol yet (e.g. insufficient price history) -
    callers should treat None as "no cross-checked signal available",
    not as zero volatility."""
    dampening, note = _regime_factor(regime_state)
    volatility_30d = await get_volatility_30d(symbol)
    return {"dampening": dampening, "note": note, "volatility_30d": volatility_30d}
