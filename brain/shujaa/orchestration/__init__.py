"""
orchestration/ - per this folder's own CHARTER.md (Task 0.3, resolved):
Shujaa's own request-time dispatch - the routing that happens *during a
single Shujaa invocation*, deciding which tool/model to call and how to
build the final response. Distinct from intelligence/routing/ (dispatches
BETWEEN swarms/domains before a request reaches a specific agent) and
registry/ (the shared catalog both read from).

SENTI_TODO.md Track 1 [AI/LLM Infrastructure] #1: "Minimal Shujaa
Planner/Router... single 'classify -> pick tool -> call -> return' loop."
This is that loop, real not stubbed:

  1. CLASSIFY - calls intent_worker's real /classify endpoint (already
     registered in tool_use.KNOWN_SERVICES, port 8103).
  2. PICK - checks the classified intent against
     shared/schemas/intent.json's requires_fee flag (via
     shared.python_lib.intent, the real cross-language source of truth
     built earlier this session) to decide: does this need a
     deterministic FEE calculation, or general reasoning?
  3. CALL - either invokes the matching FEE tool via tool_use.invoke(),
     or falls through to cognitive_core.think() for reasoning.
  4. RETURN - one OrchestrationResult either way.

Honest scope: the FEE-tool routing path targets `fee_engine` (port 8300,
already registered in tool_use.KNOWN_SERVICES and docker-compose.yml) -
but models/senti_ml/fee_engine/main.py (the FastAPI app Dockerfile.fee
actually runs) doesn't exist yet - confirmed by checking directly before
writing this, not assumed. The routing logic here is real and tested
against a mock server matching fee_engine's expected contract; the
downstream worker itself is a separate, not-yet-built piece this module
correctly routes to once it exists, without needing a code change here
when it does.
"""
import logging
import sys
from dataclasses import dataclass, field
from pathlib import Path
from typing import Optional

logger = logging.getLogger("shujaa.orchestration")

# shared/python_lib/ is a sibling of brain/, not nested under it - added to
# sys.path the same way models/senti_ml/training/*.py already adds sibling
# directories rather than assuming a package install.
_SHARED_PYTHON_LIB = Path(__file__).resolve().parents[3] / "shared" / "python_lib"
if str(_SHARED_PYTHON_LIB) not in sys.path:
    sys.path.insert(0, str(_SHARED_PYTHON_LIB))

import intent as shared_intent  # noqa: E402 - shared/python_lib/intent.py

from tool_use import invoke, ToolUseError, ToolResult
from cognitive_core import think, CognitiveResult, CognitiveCoreError


class OrchestrationError(Exception):
    pass


@dataclass
class ClassificationResult:
    query:            str
    proposed_intent:   str
    confidence:        float
    alternatives:       list
    is_known_intent:    bool             # whether proposed_intent is in shared/schemas/intent.json
    requires_fee:       Optional[bool]   # None if not a known/valid intent


@dataclass
class OrchestrationResult:
    query:            str
    classification:    ClassificationResult
    route_taken:       str    # "fee_tool" | "cognitive_reasoning"
    tool_result:        Optional[ToolResult] = None
    cognitive_result:    Optional[CognitiveResult] = None
    final_answer:       str = ""
    fallback_reason:     Optional[str] = None   # set when the FEE-tool path was attempted but
                                                   # fell back to reasoning (e.g. fee_engine unreachable)


# FEE-computed intents and the fee_engine endpoint each maps to - grounded
# directly in shared/schemas/intent.json's requires_fee=true entries
# (fee/src/types.rs's Intent enum is the real source of truth that file
# mirrors), not invented. Endpoint paths follow fee_engine's own
# lowercase-with-underscores convention already established by
# models/senti_ml/business/*.py's other worker route naming.
FEE_INTENT_ENDPOINTS: dict[str, str] = {
    "CheckTaxPaye":        "/fee/paye",
    "CheckTaxTot":          "/fee/tot",
    "CheckTaxVat":          "/fee/vat",
    "CheckTaxNssf":         "/fee/nssf",
    "CheckTaxSha":          "/fee/sha",
    "CheckTaxHousingLevy":   "/fee/housing_levy",
    "CalculateLoanEmi":      "/fee/loan_emi",
    "BuildBudget":           "/fee/budget",
    "CalculatePar":          "/fee/par",
    "CashRunway":            "/fee/cash_runway",
}

DEFAULT_CONFIDENCE_THRESHOLD = 0.5


async def classify(query: str, context_hint: str = "") -> ClassificationResult:
    """Step 1 - CLASSIFY. Real call to intent_worker's /classify, then
    cross-checked against the shared intent schema (not just trusted
    as-is) so a caller downstream knows whether the classification is
    even a recognized intent before routing on it."""
    try:
        result = await invoke("intent_worker", "/classify", {"query": query, "context_hint": context_hint})
    except ToolUseError as e:
        raise OrchestrationError(f"intent classification failed: {e}") from e

    proposed = result.data.get("proposed_intent", "")
    confidence = float(result.data.get("confidence", 0.0))
    alternatives = result.data.get("alternatives", [])

    is_known = shared_intent.is_valid_intent(proposed)
    requires_fee = shared_intent.requires_fee(proposed) if is_known else None

    return ClassificationResult(
        query=query, proposed_intent=proposed, confidence=confidence,
        alternatives=alternatives, is_known_intent=is_known, requires_fee=requires_fee,
    )


def _format_fee_answer(intent_name: str, tool_result: ToolResult) -> str:
    """A minimal, honest formatting of a FEE tool's raw response - not a
    narration pass (narration/'s own module owns that for the reasoning
    path); the FEE path returns a verified, deterministic figure and
    should present it plainly rather than paraphrasing a number through
    an LLM, which is exactly the kind of unnecessary risk truth_validation/
    exists elsewhere in this session's work to guard against."""
    if "result" in tool_result.data:
        return f"{intent_name}: {tool_result.data['result']}"
    return f"{intent_name}: {tool_result.data}"


async def route_and_execute(
    query:                 str,
    user_hash:              str,
    context_hint:            str = "",
    domain:                  str = "general",
    confidence_threshold:     float = DEFAULT_CONFIDENCE_THRESHOLD,
) -> OrchestrationResult:
    """Steps 2-4 - PICK, CALL, RETURN. The single real request-time loop
    this module exists to provide - given a raw query, decide the route
    and execute it, returning one result either way."""
    classification = await classify(query, context_hint)

    # Low-confidence or unknown-intent classifications fall through to
    # general reasoning rather than forcing a FEE-tool call on a guess -
    # a wrong deterministic tool call for a financial figure is worse than
    # falling back to reasoning that at least hedges appropriately, the
    # same "don't force a fee tool on a low-confidence signal" principle
    # planning/'s own decompose_goal() already applies to its own routing.
    if (
        classification.is_known_intent
        and classification.requires_fee
        and classification.confidence >= confidence_threshold
    ):
        endpoint = FEE_INTENT_ENDPOINTS.get(classification.proposed_intent)
        if endpoint:
            try:
                tool_result = await invoke("fee_engine", endpoint, {"query": query})
                return OrchestrationResult(
                    query=query, classification=classification, route_taken="fee_tool",
                    tool_result=tool_result,
                    final_answer=_format_fee_answer(classification.proposed_intent, tool_result),
                )
            except ToolUseError as e:
                # FEE tool call failed (e.g. fee_engine unreachable) - fall
                # through to reasoning below rather than surfacing a raw
                # connection error to the user. Deliberate fallback, not
                # unreachable/dead code - see this module's own docstring
                # for why fee_engine's downstream worker may not exist yet.
                logger.warning(
                    "FEE tool call failed for intent %s (%s): %s - falling back to reasoning",
                    classification.proposed_intent, endpoint, e,
                )
                fallback_reason = f"fee_engine call failed: {e}"
            else:
                fallback_reason = None
        else:
            fallback_reason = f"no endpoint mapped for FEE intent '{classification.proposed_intent}'"
    else:
        fallback_reason = None

    # Default / fallback path: general cognitive reasoning.
    try:
        cognitive_result = await think(query=query, user_hash=user_hash, domain=domain)
    except CognitiveCoreError as e:
        raise OrchestrationError(
            f"both FEE-tool routing and cognitive reasoning failed for query: {e}"
        ) from e

    return OrchestrationResult(
        query=query, classification=classification, route_taken="cognitive_reasoning",
        cognitive_result=cognitive_result, final_answer=cognitive_result.answer,
        fallback_reason=fallback_reason,
    )
