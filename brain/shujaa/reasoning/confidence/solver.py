"""
confidence/solver.py - Confidence Evaluation and Calibration.
Analyzes draft decisions, justifications, and evidence to calibrate confidence scores.
"""
from typing import Optional
import tool_use
from reasoning import ReasoningResult, ReasoningMode, ReasoningError

class ConfidenceSolver:
    """
    Structured solver to evaluate and calibrate confidence of reasoning inputs.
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
            raise ReasoningError("Query cannot be empty for confidence evaluation.")

        # Format prompt framing
        framing = (
            "Evaluate confidence: assess the logical consistency, check for gaps in justification, "
            "quantify the evidence support, and produce a calibrated confidence score between 0.0 and 1.0."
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
            raise ReasoningError(f"rlm_worker call failed for Confidence evaluation: {e}") from e

        data = result.data
        try:
            return ReasoningResult(
                mode=ReasoningMode.EXPLAINABILITY,  # Maps back to explainability/prior conclusion review
                decision_draft=data["decision_draft"],
                justification=data["justification"],
                confidence=data["confidence"],
                evidence=data.get("evidence", []),
                model_version=data.get("model_version", "unknown"),
            )
        except KeyError as e:
            raise ReasoningError(f"rlm_worker response missing expected field: {e}") from e
