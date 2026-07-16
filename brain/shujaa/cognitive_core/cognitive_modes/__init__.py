"""
cognitive_modes module - Provides handlers and configuration routers for
different thinking styles (creative, fast, planning, research, finance, etc.)
influencing parameters like temperature, system prompt guidelines, and token budgets.
"""
from .creative import CreativeModeHandler
from .fast import FastModeHandler
from .finance import FinanceModeHandler
from .markets import MarketsModeHandler
from .planning import PlanningModeHandler
from .research import ResearchModeHandler
from .sentinel import SentinelModeHandler
from .teaching import TeachingModeHandler
from typing import Dict, Any


class CognitiveModeSelector:
    """Manages available cognitive modes and applies their configurations to requests."""

    def __init__(self):
        self.handlers = {
            "creative": CreativeModeHandler(),
            "fast": FastModeHandler(),
            "finance": FinanceModeHandler(),
            "markets": MarketsModeHandler(),
            "planning": PlanningModeHandler(),
            "research": ResearchModeHandler(),
            "sentinel": SentinelModeHandler(),
            "teaching": TeachingModeHandler(),
        }

    def configure(self, mode: str, query: str, context: str = "") -> Dict[str, Any]:
        """Resolves the specified mode (falls back to research) and returns LLM request settings."""
        mode_key = mode.strip().lower()
        handler = self.handlers.get(mode_key)
        if not handler:
            # Safe default fallback
            handler = self.handlers["research"]
        return handler.configure_request(query, context)


__all__ = [
    "CognitiveModeSelector",
    "CreativeModeHandler",
    "FastModeHandler",
    "FinanceModeHandler",
    "MarketsModeHandler",
    "PlanningModeHandler",
    "ResearchModeHandler",
    "SentinelModeHandler",
    "TeachingModeHandler",
]
