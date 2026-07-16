"""
explanations/solver.py - Explanation/Explainability Solver.
Formats prompt framing for explainability, checking prior conclusions, and tracing inference steps.
"""
from typing import Optional
import tool_use
from reasoning import ReasoningResult, ReasoningMode, ReasoningError

class ExplanationSolver:
    """
    Structured solver for explainability.
    Explains the reasoning behind a prior conclusion: make the inference chain explicit and cite evidence.
    """

    def __init__(self) -> None:
        self.mode = ReasoningMode.EXPLAINABILITY

    async def solve(
        self,
        query: str,
        context: str = "",
        domain: str = "analysis",
        timeout_secs: float = 30.0,
    ) -> ReasoningResult:
        if not query.strip():
            raise ReasoningError("Query cannot be empty for explainability reasoning.")

        # Format prompt framing
        framing = (
            "Explain the reasoning behind a prior conclusion: make the inference chain explicit, "
            "cite the specific evidence each step relies on, and detail why alternative paths were not taken."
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
            raise ReasoningError(f"rlm_worker call failed for Explainability reasoning: {e}") from e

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
