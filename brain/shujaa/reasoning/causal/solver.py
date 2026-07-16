"""
causal/solver.py - Causal Reasoning Solver.
Identifies cause-and-effect relationships and mechanisms rather than simple correlations.
"""
from typing import Optional
import tool_use
from reasoning import ReasoningResult, ReasoningMode, ReasoningError

class CausalSolver:
    """
    Structured solver for Causal Reasoning.
    Identifies cause-and-effect relationships, not just correlation. State the causal mechanism.
    """

    def __init__(self) -> None:
        self.mode = ReasoningMode.CAUSAL

    async def solve(
        self,
        query: str,
        context: str = "",
        domain: str = "analysis",
        timeout_secs: float = 30.0,
    ) -> ReasoningResult:
        if not query.strip():
            raise ReasoningError("Query cannot be empty for causal reasoning.")

        # Format prompt framing
        framing = (
            "Reason causally: identify cause-and-effect relationships, not just correlation. "
            "Explicate the causal mechanism, identify potential confounding variables, and state the direction of cause."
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
            raise ReasoningError(f"rlm_worker call failed for Causal reasoning: {e}") from e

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
