"""
abductive/solver.py - Abductive Reasoning Solver.
Finds the most plausible explanation for the observations given.
"""
from typing import Optional
import tool_use
from reasoning import ReasoningResult, ReasoningMode, ReasoningError

class AbductiveSolver:
    """
    Structured solver for Abductive Reasoning.
    Finds the most plausible explanation for the observation given. State competing explanations considered.
    """

    def __init__(self) -> None:
        self.mode = ReasoningMode.ABDUCTIVE

    async def solve(
        self,
        query: str,
        context: str = "",
        domain: str = "analysis",
        timeout_secs: float = 30.0,
    ) -> ReasoningResult:
        if not query.strip():
            raise ReasoningError("Query cannot be empty for abductive reasoning.")

        # Format prompt framing
        framing = (
            "Reason abductively: find the most plausible explanation for the observation given. "
            "List competing explanations considered and justify why the chosen one is the most likely."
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
            raise ReasoningError(f"rlm_worker call failed for Abductive reasoning: {e}") from e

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
