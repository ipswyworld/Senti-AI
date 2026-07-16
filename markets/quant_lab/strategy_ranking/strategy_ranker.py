# markets/quant_lab/strategy_ranking/strategy_ranker.py
#
# Layer 15: was an empty pre-scaffolded folder. Real: ranks strategies by
# the real Sharpe ratio VectorizedBacktester.run_backtest() already
# computes (markets/quant_lab/backtesting/backtest_engine.py, real) - no
# second scoring metric invented.

def rank_backtest_results(results_by_strategy: dict) -> list:
    """results_by_strategy: {strategy_name: real run_backtest() result
    dict}. Ranks by real sharpe_ratio, tie-broken by real
    total_return_pct - both already-real fields from the backtester,
    nothing recomputed."""
    ranked = sorted(
        results_by_strategy.items(),
        key=lambda kv: (kv[1]["sharpe_ratio"], kv[1]["total_return_pct"]),
        reverse=True,
    )
    return [
        {"strategy": name, "sharpe_ratio": r["sharpe_ratio"], "total_return_pct": r["total_return_pct"], "max_drawdown_pct": r["max_drawdown_pct"]}
        for name, r in ranked
    ]
