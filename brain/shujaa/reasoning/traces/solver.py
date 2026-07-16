"""
traces/solver.py - Reasoning Trace Generation.
Tracks and constructs step-by-step execution/thought traces.
"""
from typing import Optional
import tool_use
from reasoning import ReasoningResult, ReasoningMode, ReasoningError

class TraceSolver:
    """
    Structured solver to generate and format a logical thought/execution trace.
    """

    def __init__(self) -> None:
        pass

    async def solve(
        self,
        query: str,
        context: str = "",
        domain: str = "analysis",
        timeout_secs: float = 30.0,
    ) -> ReasoningResult:
        if not query.strip():
            raise ReasoningError("Query cannot be empty for reasoning trace generation.")

        # Format prompt framing
        framing = (
            "Reasoning trace: lay out the execution trace step-by-step. Show all intermediate thoughts, "
            "branching decisions, assumptions, and validation check outcomes in sequential order."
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
            raise ReasoningError(f"rlm_worker call failed for Trace generation: {e}") from e

        data = result.data
        try:
            return ReasoningResult(
                mode=ReasoningMode.EXPLAINABILITY,
                decision_draft=data["decision_draft"],
                justification=data["justification"],
                confidence=data["confidence"],
                evidence=data.get("evidence", []),
                model_version=data.get("model_version", "unknown"),
            )
        except KeyError as e:
            raise ReasoningError(f"rlm_worker response missing expected field: {e}") from e
