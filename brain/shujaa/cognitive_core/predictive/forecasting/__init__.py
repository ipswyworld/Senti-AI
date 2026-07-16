"""
predictive/forecasting/ - Forecasts metric trends based on historical values.
"""
from typing import List, Dict, Any


class MetricForecaster:
    """Projects future metrics (revenues, budgets, tax liability) using historical data series."""

    def project_linear_trend(self, history: List[float], steps: int = 3) -> List[float]:
        """Calculates a simple linear trend projection for subsequent steps."""
        if not history:
            return [0.0] * steps
        if len(history) == 1:
            return [history[0]] * steps

        # Simple average difference trend
        diffs = [history[i] - history[i - 1] for i in range(1, len(history))]
        avg_diff = sum(diffs) / len(diffs)

        projections = []
        last = history[-1]
        for _ in range(steps):
            next_val = last + avg_diff
            projections.append(round(next_val, 2))
            last = next_val

        return projections

    def forecast_budget_burn(self, expense_history: List[float], remaining_budget: float) -> Dict[str, Any]:
        """Predicts the remaining cycles before the allocated budget is fully consumed."""
        if not expense_history:
            return {"burn_rate_avg": 0.0, "remaining_periods": float("inf")}
        
        avg_burn = sum(expense_history) / len(expense_history)
        if avg_burn <= 0:
            return {"burn_rate_avg": avg_burn, "remaining_periods": float("inf")}

        periods = remaining_budget / avg_burn
        return {
            "burn_rate_avg": round(avg_burn, 2),
            "remaining_periods": round(periods, 2),
            "exhaustion_imminent": periods < 3.0
        }
