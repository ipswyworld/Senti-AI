# markets/trading_intelligence/trade_plans/plan_builder.py
#
# Layer 15: was an empty pre-scaffolded folder. Real, thin composition:
# delegates directly to the already-real
# models/senti_ml/markets/intelligence/trade_planner.py's
# TradePlanGenerator.generate() (entry zone, ATR-based stops, risk/reward,
# regime fit, narrative) - no trade-plan logic reimplemented here.

import sys
from pathlib import Path

_REPO_ROOT = Path(__file__).resolve().parents[3]
if str(_REPO_ROOT / "models" / "senti_ml") not in sys.path:
    sys.path.insert(0, str(_REPO_ROOT / "models" / "senti_ml"))

from markets.intelligence.trade_planner import TradePlanGenerator, TradePlan


def build_trade_plan(symbol: str, timeframe: str, direction: str, tech_suite, regime_state, **kwargs) -> TradePlan:
    """Direct pass-through to the real TradePlanGenerator - this
    folder's real job is being the markets/ entry point callers reach
    for a trade plan, not a second implementation."""
    generator = TradePlanGenerator()
    return generator.generate(symbol, timeframe, direction, tech_suite, regime_state, **kwargs)
