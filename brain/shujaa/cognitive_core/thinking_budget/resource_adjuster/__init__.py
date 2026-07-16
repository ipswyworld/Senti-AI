"""
thinking_budget/resource_adjuster/ - Adjusts active budgets mid-flight.
"""
from typing import Dict, Any


class DynamicBudgetAdjuster:
    """Updates active limits dynamically based on mid-flight task progress."""

    def adjust_budget(
        self,
        current_budget: Dict[str, Any],
        tasks_remaining: int,
        complexity_delta: float  # e.g., +0.2 for increased complexity, -0.1 for simpler
    ) -> Dict[str, Any]:
        """Modifies time and step parameters based on remaining tasks and complexity variance."""
        adjusted = current_budget.copy()

        # Increase budget if complexity rises or remaining tasks are high
        if complexity_delta > 0:
            adjusted["max_time_secs"] = round(adjusted["max_time_secs"] * (1.0 + complexity_delta), 2)
            adjusted["max_steps"] = int(adjusted["max_steps"] + (tasks_remaining * complexity_delta))
        elif complexity_delta < 0:
            # Decrease budget if complexity drops
            adjusted["max_time_secs"] = round(adjusted["max_time_secs"] * (1.0 + complexity_delta), 2)
            adjusted["max_steps"] = max(2, int(adjusted["max_steps"] + (tasks_remaining * complexity_delta)))

        return adjusted
