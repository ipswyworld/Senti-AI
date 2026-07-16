"""
validation/solver.py - Reasoning Validation Solver.
Validates the logic, premises, compliance, and consistency of reasoning results.
"""
from typing import Optional
import tool_use
from reasoning import ReasoningResult, ReasoningMode, ReasoningError

class ValidationSolver:
    """
    Structured solver for validating reasoning results and inputs.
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
            raise ReasoningError("Query cannot be empty for validation.")

        # Format prompt framing
        framing = (
            "Validate reasoning: analyze the query and the context for logical fallacies, check factual "
            "consistency, verify that claims are supported by evidence, and flag any hallucination risks."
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
            raise ReasoningError(f"rlm_worker call failed for Reasoning validation: {e}") from e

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
