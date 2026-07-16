# markets/research_institute/validations/validation_framework.py
#
# Layer 15: was an empty pre-scaffolded folder. Real: uses the already-
# real VectorizedBacktester (markets/quant_lab/backtesting/
# backtest_engine.py, this session) to validate a research hypothesis
# expressed as a trading signal - a hypothesis is only "validated" if it
# real-backtests with a positive Sharpe ratio, not a fabricated pass/fail.

import sys
from pathlib import Path

_MARKETS_ROOT = Path(__file__).resolve().parents[2]
if str(_MARKETS_ROOT) not in sys.path:
    sys.path.insert(0, str(_MARKETS_ROOT))

from quant_lab.backtesting.backtest_engine import VectorizedBacktester


def validate_hypothesis(df, signal_series, min_sharpe: float = 0.5) -> dict:
    """Real validation: runs the real VectorizedBacktester and checks
    the real Sharpe ratio against min_sharpe - honest pass/fail, no
    fabricated confidence score layered on top of the real backtest
    result."""
    backtester = VectorizedBacktester()
    result = backtester.run_backtest(df, signal_series)

    validated = result["sharpe_ratio"] >= min_sharpe
    return {
        "validated": validated,
        "sharpe_ratio": result["sharpe_ratio"],
        "min_sharpe_required": min_sharpe,
        "total_return_pct": result["total_return_pct"],
        "max_drawdown_pct": result["max_drawdown_pct"],
    }
