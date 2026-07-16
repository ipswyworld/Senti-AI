"""
thinking_budget/mode_budgets/ - Defines default resource budgets for each cognitive mode.
"""
from typing import Dict, Any


class ModeBudgetRegistry:
    """Stores default step, time, and token allocations for various cognitive modes."""

    def __init__(self):
        self._mode_budgets: Dict[str, Dict[str, Any]] = {
            "fast": {"max_time_secs": 3.0, "max_tokens": 128, "max_steps": 2},
            "creative": {"max_time_secs": 20.0, "max_tokens": 1024, "max_steps": 6},
            "planning": {"max_time_secs": 15.0, "max_tokens": 768, "max_steps": 8},
            "research": {"max_time_secs": 30.0, "max_tokens": 1024, "max_steps": 10},
            "finance": {"max_time_secs": 10.0, "max_tokens": 512, "max_steps": 5},
            "markets": {"max_time_secs": 15.0, "max_tokens": 768, "max_steps": 6},
            "sentinel": {"max_time_secs": 5.0, "max_tokens": 256, "max_steps": 3},
            "teaching": {"max_time_secs": 15.0, "max_tokens": 768, "max_steps": 4}
        }

    def get_budget_for_mode(self, mode: str) -> Dict[str, Any]:
        """Retrieves budget limits for the specified mode, falling back to research limits."""
        return self._mode_budgets.get(mode.lower(), self._mode_budgets["research"])
