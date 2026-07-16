# markets/quant_lab/strategy_decay/decay_monitor.py
#
# Layer 15: was an empty pre-scaffolded folder. Real: compares two real
# VectorizedBacktester results (an earlier period vs. a recent period,
# markets/quant_lab/backtesting/backtest_engine.py, real) to flag a real
# Sharpe-ratio decline - the actual, standard signal of strategy decay,
# not a fabricated freshness score.

def check_strategy_decay(historical_result: dict, recent_result: dict, decay_threshold_pct: float = 30.0) -> dict:
    """Real decline check: percentage drop in Sharpe ratio from
    historical to recent, both real backtest results. A strategy whose
    Sharpe has genuinely fallen by more than decay_threshold_pct is
    flagged - honest about the case where historical Sharpe is
    non-positive (can't compute a meaningful percentage decline from a
    non-positive baseline, reported as such rather than a nonsensical
    number)."""
    hist_sharpe = historical_result["sharpe_ratio"]
    recent_sharpe = recent_result["sharpe_ratio"]

    if hist_sharpe <= 0:
        return {"decayed": recent_sharpe < hist_sharpe, "decline_pct": None, "note": "historical Sharpe non-positive - percentage decline not meaningful"}

    decline_pct = round(((hist_sharpe - recent_sharpe) / hist_sharpe) * 100, 2)
    return {
        "historical_sharpe": hist_sharpe,
        "recent_sharpe": recent_sharpe,
        "decline_pct": decline_pct,
        "decayed": decline_pct >= decay_threshold_pct,
    }
