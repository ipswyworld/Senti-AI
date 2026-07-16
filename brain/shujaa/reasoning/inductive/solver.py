"""
inductive/solver.py - Inductive Reasoning Solver.
Generalizes from specific observations/examples to build patterns and confidences.
"""
from typing import Optional
import tool_use
from reasoning import ReasoningResult, ReasoningMode, ReasoningError

class InductiveSolver:
    """
    Structured solver for Inductive Reasoning.
    Generalizes from specific observations/examples. State the pattern observed and its confidence.
    """

    def __init__(self) -> None:
        self.mode = ReasoningMode.INDUCTIVE

    async def solve(
        self,
        query: str,
        context: str = "",
        domain: str = "analysis",
        timeout_secs: float = 30.0,
    ) -> ReasoningResult:
        if not query.strip():
            raise ReasoningError("Query cannot be empty for inductive reasoning.")

        # Format prompt framing
        framing = (
            "Reason inductively: generalize from specific observations/examples. "
            "State the pattern observed, the representative sample/examples considered, "
            "and identify potential outliers or exceptions."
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
            raise ReasoningError(f"rlm_worker call failed for Inductive reasoning: {e}") from e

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
