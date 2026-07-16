"""
graph/solver.py - Graph Reasoning Solver.
Analyzes relationships (ownership, employment, debt, supply chains) as a structured graph.
"""
from typing import Optional
import tool_use
from reasoning import ReasoningResult, ReasoningMode, ReasoningError

class GraphSolver:
    """
    Structured solver for Graph-based Reasoning.
    Reasons about entities and their relationships (ownership, employment, debt, supply chains) as a structured graph.
    """

    def __init__(self) -> None:
        self.mode = ReasoningMode.GRAPH

    async def solve(
        self,
        query: str,
        context: str = "",
        domain: str = "analysis",
        timeout_secs: float = 30.0,
    ) -> ReasoningResult:
        if not query.strip():
            raise ReasoningError("Query cannot be empty for graph reasoning.")

        # Format prompt framing
        framing = (
            "Reason about entities and their relationships (ownership, employment, debt, supply chains) "
            "as a structured graph, not just prose facts. Trace paths, identify hubs, and note connectivity."
        )
        full_context = f"[{framing}]\n{context}".strip()

        try:
            result = await tool_use.invoke(
                "rlm_worker",
                "/analyze",
                {"query": query, "domain": domain, "context": full_context},
                timeout_secs=timeout_secs,
            )
        except tool_use.ToolUseError as e:
            raise ReasoningError(f"rlm_worker call failed for Graph reasoning: {e}") from e

        data = result.data
        try:
            return ReasoningResult(
                mode=self.mode,
                decision_draft=data["decision_draft"],
                justification=data["justification"],
                confidence=data["confidence"],
                evidence=data.get("evidence", []),
                model_version=data.get("model_version", "unknown"),
            )
        except KeyError as e:
            raise ReasoningError(f"rlm_worker response missing expected field: {e}") from e
