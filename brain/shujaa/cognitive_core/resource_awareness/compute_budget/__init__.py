"""
resource_awareness/compute_budget/ - Tracks API cost, tokens, and execution bounds.
"""
from typing import Dict, Any


class ComputeBudgetTracker:
    """Monitors token usage, billing rates, and remaining budget allocation."""

    def __init__(self, overall_budget_limit: float = 10.0):
        self.overall_budget_limit = overall_budget_limit
        self.total_cost_spent = 0.0
        self.total_tokens_consumed = 0
        
        # Pricing per 1k tokens
        self._pricing = {
            "input": 0.0015,
            "output": 0.0020
        }

    def record_usage(self, prompt_tokens: int, completion_tokens: int, model_name: str = "general") -> Dict[str, Any]:
        """Calculates token costs and accumulates overall consumption metrics."""
        input_cost = (prompt_tokens / 1000.0) * self._pricing["input"]
        output_cost = (completion_tokens / 1000.0) * self._pricing["output"]
        cost = input_cost + output_cost

        self.total_tokens_consumed += (prompt_tokens + completion_tokens)
        self.total_cost_spent += cost

        remaining = self.overall_budget_limit - self.total_cost_spent
        return {
            "cost_spent": round(cost, 6),
            "accumulated_cost": round(self.total_cost_spent, 6),
            "remaining_budget": round(remaining, 6),
            "exhausted": remaining <= 0.0
        }

    def get_summary(self) -> Dict[str, Any]:
        """Exposes aggregate consumption statistics."""
        return {
            "total_tokens": self.total_tokens_consumed,
            "total_cost": round(self.total_cost_spent, 6),
            "budget_limit": self.overall_budget_limit,
            "is_exhausted": self.total_cost_spent >= self.overall_budget_limit
        }
