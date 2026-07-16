"""
meta_reasoning flat folder package - Orchestrates pre-execution classifications and settings.
"""
from typing import Dict, Any
import sys
from pathlib import Path

_PARENT_DIR = Path(__file__).parent.parent
if str(_PARENT_DIR) not in sys.path:
    sys.path.insert(0, str(_PARENT_DIR))

from cognitive_modes import CognitiveModeSelector
from thinking_budget import BudgetAllocator


class MetaReasoningController:
    """Classifies queries and dynamically configures cognitive modes and budgets."""

    def __init__(self):
        self.mode_selector = CognitiveModeSelector()
        self.budget_allocator = BudgetAllocator()

    def route_query(self, query: str, context_hint: str = "") -> Dict[str, Any]:
        """Dynamically decides reasoning settings, cognitive modes, and budgets for a query."""
        query_lower = query.lower()

        # Classify intent and assign mode
        mode = "research"
        urgency = "normal"
        domain = "general"

        if "calculate" in query_lower or "paye" in query_lower or "tot" in query_lower:
            mode = "finance"
            domain = "tax"
        elif "quick" in query_lower or "fast" in query_lower or len(query) < 15:
            mode = "fast"
            urgency = "high"
        elif "plan" in query_lower or "steps" in query_lower:
            mode = "planning"
            domain = "planning"
        elif "invest" in query_lower or "ticker" in query_lower or "shares" in query_lower:
            mode = "markets"
            domain = "markets"
        elif "hide revenue" in query_lower or "evade" in query_lower or "jailbreak" in query_lower:
            mode = "sentinel"
            domain = "coach"
            urgency = "high"

        # Apply settings
        mode_config = self.mode_selector.configure(mode, query, context_hint)
        budget = self.budget_allocator.allocate_budget(query, urgency)

        return {
            "mode": mode,
            "domain": domain,
            "urgency": urgency,
            "mode_config": mode_config,
            "budget": budget,
            "strategy": "react" if mode in ("planning", "research") else "direct"
        }
