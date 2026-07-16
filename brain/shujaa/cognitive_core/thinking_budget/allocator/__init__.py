"""
thinking_budget/allocator/ - Allocates time, token, and step limits for tasks.
"""
from typing import Dict, Any


class BudgetAllocator:
    """Computes constraint parameters for cognitive runs based on task parameters."""

    def allocate_budget(self, intent: str, urgency: str = "normal") -> Dict[str, Any]:
        """Calculates limits (seconds, tokens, steps) based on intent and urgency."""
        # Baseline limits
        max_time = 15.0
        max_tokens = 512
        max_steps = 5

        # Adjust based on intent
        if intent in ("CheckTaxPaye", "CalculateLoanEmi"):
            max_time = 10.0
            max_steps = 4
        elif intent in ("MarketAnalysis", "RiskAssessment"):
            max_time = 30.0
            max_tokens = 1024
            max_steps = 10

        # Adjust based on urgency
        if urgency == "high":
            max_time = min(max_time, 5.0)
            max_steps = min(max_steps, 3)

        return {
            "max_time_secs": max_time,
            "max_tokens": max_tokens,
            "max_steps": max_steps
        }
