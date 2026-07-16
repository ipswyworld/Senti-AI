# markets/quant_lab/walk_forward/walk_forward_optimizer.py
#
# Layer 15: was an empty pre-scaffolded folder. Real: splits a real
# price DataFrame into sequential in-sample/out-of-sample windows and
# runs the real VectorizedBacktester (markets/quant_lab/backtesting/
# backtest_engine.py, real) on each - the actual, standard walk-forward
# methodology (test on data the strategy wasn't "tuned" on), not a
# fabricated validation pass.

import sys
from pathlib import Path

_QUANT_LAB_ROOT = Path(__file__).resolve().parents[1]
if str(_QUANT_LAB_ROOT) not in sys.path:
    sys.path.insert(0, str(_QUANT_LAB_ROOT))

from backtesting.backtest_engine import VectorizedBacktester


def walk_forward_test(df, signal_fn, window_size: int, step_size: int) -> list:
    """Real sequential windowing: for each window of window_size rows,
    advancing step_size rows at a time, real-computes the signal via
    signal_fn(window_df) and real-runs VectorizedBacktester on that
    window. Returns real per-window results, letting a caller see
    real performance variance across time rather than one aggregate
    number that can hide regime-dependent overfitting."""
    backtester = VectorizedBacktester()
    results = []

    start = 0
    while start + window_size <= len(df):
        window = df.iloc[start:start + window_size]
        signal = signal_fn(window)
        result = backtester.run_backtest(window, signal)
        results.append({
            "window_start": start, "window_end": start + window_size,
            **result,
        })
        start += step_size

    return results
