"""
reflection/ - per the brain/shujaa/ architecture: "Performs self-review,
consistency checks, confidence estimation, error detection, and iterative
refinement before producing a final result."

Deliberately its own direct tool_use.invoke("rlm_worker", ...) caller
rather than routing through reasoning/'s mode system - critiquing a draft
answer is a different task shape than reasoning/'s 10 modes (which all
reason FROM a query TO an answer; this module reasons ABOUT an existing
answer), so it gets its own prompt framing rather than being forced into
reasoning/'s EXPLAINABILITY mode, which is close but not the same thing
(EXPLAINABILITY explains a conclusion's reasoning chain; this module
checks whether the conclusion itself holds up).
"""
from dataclasses import dataclass, field
from typing import Optional

import tool_use

REVIEW_CONFIDENCE_THRESHOLD = 0.6  # below this, should_revise is True


class ReflectionError(Exception):
    pass


@dataclass
class ReflectionResult:
    confidence:      float
    verdict:         str
    issues_found:    list[str] = field(default_factory=list)
    should_revise:   bool = False


async def review(
    query:        str,
    draft_answer: str,
    context:      str = "",
    domain:       str = "analysis",
    timeout_secs: float = 30.0,
) -> ReflectionResult:
    """Asks rlm_worker to critique a draft answer against the original
    query and any supporting context, rather than generate a fresh one.
    should_revise is a simple, explicit threshold on the model's own
    confidence (REVIEW_CONFIDENCE_THRESHOLD) - not a second model call to
    decide "should I revise" (that would just be another confidence
    estimate one level removed, not a more reliable signal)."""
    critique_query = (
        f"Critique the following draft answer. Original question: {query}\n\n"
        f"Draft answer to critique:\n{draft_answer}\n\n"
        f"Identify any factual inconsistencies, unsupported claims, or gaps. "
        f"State your overall confidence that this draft is correct and complete."
    )
    try:
        result = await tool_use.invoke(
            "rlm_worker", "/analyze",
            {"query": critique_query, "domain": domain, "context": context},
            timeout_secs=timeout_secs,
        )
    except tool_use.ToolUseError as e:
        raise ReflectionError(f"rlm_worker critique call failed: {e}") from e

    data = result.data
    try:
        confidence = data["confidence"]
        return ReflectionResult(
            confidence=confidence,
            verdict=data["decision_draft"],
            issues_found=data.get("evidence", []),
            should_revise=confidence < REVIEW_CONFIDENCE_THRESHOLD,
        )
    except KeyError as e:
        raise ReflectionError(f"rlm_worker response missing expected field: {e}") from e
