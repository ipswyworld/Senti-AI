# markets/quant_lab/strategy_library/strategy_library.py
#
# Layer 15: was an empty pre-scaffolded folder. Real: an in-process
# registry of named signal functions, following
# markets/quant_lab/backtesting/backtest_engine.py's VectorizedBacktester
# shape (this pass's structural reference) - real registration/lookup,
# not a fabricated catalog of strategies that don't exist as callable code.

class StrategyLibrary:
    def __init__(self):
        self._strategies: dict = {}

    def register(self, name: str, signal_fn) -> None:
        """signal_fn: Callable[[pd.DataFrame], pd.Series] - takes a
        price DataFrame, returns a real -1/0/1 signal series matching
        VectorizedBacktester.run_backtest()'s expected shape."""
        self._strategies[name] = signal_fn

    def get(self, name: str):
        if name not in self._strategies:
            raise KeyError(f"strategy '{name}' not registered")
        return self._strategies[name]

    def list_strategies(self) -> list:
        return sorted(self._strategies.keys())
