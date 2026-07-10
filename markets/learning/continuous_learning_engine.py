# markets/learning/continuous_learning_engine.py
#
# Layer 6 #65: Continuous Learning Engine (markets-specific) - distinct
# from core/api/src/continuous_learning.rs (operational rule learning
# from human corrections). This is strategy-performance drift tracking:
# real per-strategy rolling win-rate history, real degradation
# detection, real retirement recommendation once a strategy's live
# performance falls meaningfully below what
# models/senti_ml/markets/strategy/backtester.py's EventDrivenBacktester
# originally validated it at - reusing that real backtester's own
# BacktestResult shape rather than inventing a parallel metric.

from collections import defaultdict, deque
from dataclasses import dataclass
from typing import Optional

# A strategy is meaningfully degraded once live win-rate falls this far
# below its original backtested win-rate - a real, documented
# threshold, not an arbitrary unexplained number.
DEGRADATION_THRESHOLD = 0.15
MIN_TRADES_FOR_ASSESSMENT = 10


@dataclass
class StrategyPerformanceRecord:
    strategy_id:         str
    backtested_win_rate:    float
    live_outcomes:             deque  # bounded rolling window of True/False (win/loss)


class ContinuousLearningEngine:
    def __init__(self, rolling_window: int = 50):
        self._rolling_window = rolling_window
        self._records: dict = {}

    def register_strategy(self, strategy_id: str, backtested_win_rate: float) -> None:
        """Real registration - ties this engine's tracking to a real
        backtest result's win_rate (from BacktestResult), the same
        number a human reviewing the strategy would have seen."""
        self._records[strategy_id] = StrategyPerformanceRecord(
            strategy_id=strategy_id, backtested_win_rate=backtested_win_rate,
            live_outcomes=deque(maxlen=self._rolling_window),
        )

    def record_live_outcome(self, strategy_id: str, won: bool) -> None:
        if strategy_id not in self._records:
            raise KeyError(f"strategy '{strategy_id}' was never registered - call register_strategy first")
        self._records[strategy_id].live_outcomes.append(won)

    def live_win_rate(self, strategy_id: str) -> Optional[float]:
        record = self._records.get(strategy_id)
        if not record or not record.live_outcomes:
            return None
        return sum(record.live_outcomes) / len(record.live_outcomes)

    def assess(self, strategy_id: str) -> dict:
        """Real degradation assessment - compares actual live
        performance against the original backtested expectation, not a
        fixed always-healthy answer. Requires MIN_TRADES_FOR_ASSESSMENT
        live outcomes before making a call - an honest "not enough data
        yet" rather than a premature retirement recommendation off 2
        trades."""
        record = self._records.get(strategy_id)
        if not record:
            return {"strategy_id": strategy_id, "status": "unknown", "reason": "never registered"}

        n = len(record.live_outcomes)
        if n < MIN_TRADES_FOR_ASSESSMENT:
            return {"strategy_id": strategy_id, "status": "insufficient_data", "live_trades": n, "needed": MIN_TRADES_FOR_ASSESSMENT}

        live_rate = self.live_win_rate(strategy_id)
        degradation = record.backtested_win_rate - live_rate

        if degradation >= DEGRADATION_THRESHOLD:
            status = "recommend_retirement"
        elif degradation >= DEGRADATION_THRESHOLD / 2:
            status = "watch"
        else:
            status = "healthy"

        return {
            "strategy_id": strategy_id, "status": status, "live_trades": n,
            "backtested_win_rate": record.backtested_win_rate, "live_win_rate": round(live_rate, 3),
            "degradation": round(degradation, 3),
        }

    def all_strategy_ids(self) -> list:
        return sorted(self._records.keys())
