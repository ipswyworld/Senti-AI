"""
deductive/solver.py - Deductive Reasoning Solver.
Applies general rules and premises to reach a certain conclusion.
"""
from typing import Optional
import tool_use
from reasoning import ReasoningResult, ReasoningMode, ReasoningError

class DeductiveSolver:
    """
    Structured solver for Deductive Reasoning.
    Applies general rules/premises to reach a certain conclusion.
    """

    def __init__(self) -> None:
        self.mode = ReasoningMode.DEDUCTIVE

    async def solve(
        self,
        query: str,
        context: str = "",
        domain: str = "analysis",
        timeout_secs: float = 30.0,
    ) -> ReasoningResult:
        if not query.strip():
            raise ReasoningError("Query cannot be empty for deductive reasoning.")

        # Format prompt framing
        framing = (
            "Reason deductively: apply general rules/premises to reach a certain conclusion. "
            "State the rule(s) and premise(s) used explicitly. Verify logical validity step-by-step."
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
            raise ReasoningError(f"rlm_worker call failed for Deductive reasoning: {e}") from e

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
