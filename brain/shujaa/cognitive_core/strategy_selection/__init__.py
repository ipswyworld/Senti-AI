"""
strategy_selection flat folder package - Resolves the execution strategy for cognitive runs.
"""
from typing import Dict, Any, List


class StrategySelector:
    """Selects reasoning frameworks (ReAct, Chain of Thought, Direct) based on inputs."""

    def select_strategy(self, query: str, active_tools: List[str]) -> Dict[str, Any]:
        """Resolves the best reasoning strategy based on query traits and tools."""
        query_lower = query.lower()
        
        # Determine strategy
        if not active_tools:
            # No tools: direct zero-shot or chain-of-thought
            if len(query) > 100 or "?" in query:
                strategy = "chain_of_thought"
            else:
                strategy = "direct"
        elif "calculate" in query_lower or "budget" in query_lower or "forecast" in query_lower:
            # Mathematical or multi-step needs ReAct
            strategy = "react"
        elif "explain" in query_lower or "why" in query_lower:
            strategy = "chain_of_thought"
        else:
            strategy = "direct_tool_call"

        # Determine number of maximum reasoning loops
        max_loops = 5
        if strategy == "react":
            max_loops = 8
        elif strategy == "direct":
            max_loops = 1

        return {
            "strategy": strategy,
            "max_reasoning_loops": max_loops,
            "require_validation": strategy in ("react", "chain_of_thought"),
            "description": f"Using {strategy.replace('_', ' ')} reasoning strategy."
        }
