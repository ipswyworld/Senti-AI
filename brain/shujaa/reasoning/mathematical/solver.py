"""
mathematical/solver.py - Mathematical/Quantitative Reasoning Solver.
Verbatim use of pre-computed values, focus on quantitative structures.
"""
from typing import Optional
import tool_use
from reasoning import ReasoningResult, ReasoningMode, ReasoningError

class MathematicalSolver:
    """
    Structured solver for Mathematical Reasoning.
    Reasons about mathematical/quantitative structure. Use pre-computed figures verbatim; do not invent arithmetic.
    """

    def __init__(self) -> None:
        self.mode = ReasoningMode.MATHEMATICAL

    async def solve(
        self,
        query: str,
        context: str = "",
        fee_result: Optional[str] = None,
        domain: str = "analysis",
        timeout_secs: float = 30.0,
    ) -> ReasoningResult:
        if not query.strip():
            raise ReasoningError("Query cannot be empty for mathematical reasoning.")

        # Format prompt framing
        framing = (
            "Reason about the mathematical/quantitative structure specifically. "
            "Use any pre-computed figures given verbatim; do not invent new arithmetic or estimate loosely."
        )
        full_context = f"[{framing}]\n{context}".strip()
        if fee_result:
            full_context = f"{full_context}\n[Verified figures - use these, do not recompute]\n{fee_result}"

        try:
            result = await tool_use.invoke(
                "rlm_worker",
                "/analyze",
                {"query": query, "domain": domain, "context": full_context},
                timeout_secs=timeout_secs,
            )
        except tool_use.ToolUseError as e:
            raise ReasoningError(f"rlm_worker call failed for Mathematical reasoning: {e}") from e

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
