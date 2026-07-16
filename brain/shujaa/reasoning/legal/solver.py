"""
legal/solver.py - Legal Reasoning Solver.
Rely on regulatory or legal statutes and cite rule/act/regulation where known.
"""
from typing import Optional
import tool_use
from reasoning import ReasoningResult, ReasoningMode, ReasoningError

class LegalSolver:
    """
    Structured solver for Legal Reasoning.
    Reasons about legal/regulatory positions specifically: cite rules/acts/regulations and flag uncertainty.
    """

    def __init__(self) -> None:
        self.mode = ReasoningMode.LEGAL

    async def solve(
        self,
        query: str,
        context: str = "",
        domain: str = "analysis",
        timeout_secs: float = 30.0,
    ) -> ReasoningResult:
        if not query.strip():
            raise ReasoningError("Query cannot be empty for legal reasoning.")

        # Format prompt framing
        framing = (
            "Reason about the legal/regulatory position specifically: cite the applicable rule/act/regulation "
            "where known, flag where it's not certain, and assess compliance implications."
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
            raise ReasoningError(f"rlm_worker call failed for Legal reasoning: {e}") from e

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
