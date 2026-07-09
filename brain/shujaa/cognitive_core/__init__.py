"""
cognitive_core/ - per the brain/shujaa/ architecture: "Coordinates the
overall thinking cycle by orchestrating perception, planning, reasoning,
memory, tools, reflection, narration, and action into a single cognitive
loop."

This is the one module in Phase 1-3 that's actually an orchestrator, not a
facade over one thing - it's real integration code wiring together every
module built so far: perception (normalize input) -> memory_bridge (recall
relevant history) -> reasoning (analyze) -> narration (produce the
user-facing answer) -> truth_validation (check the answer's numbers against
its sources) -> reflection (self-critique) -> memory_bridge again (store
the interaction). planning/ and tool_use/ aren't wired into think() below -
they're for multi-step/tool-invoking flows, which is a distinct entry point
(see PLANNED below) rather than folding every capability into one function
signature.

Degradation policy, stated explicitly rather than left implicit: memory
recall/store failures are non-fatal (an empty memory is a normal state,
per memory_bridge's own docstring) - the loop continues without them and
records that they were skipped. reasoning and narration failures ARE
fatal - there's no answer to return without them, so those propagate as
CognitiveCoreError.
"""
from dataclasses import dataclass, field
from typing import Optional

import memory_bridge
import narration
import perception
import reasoning
import reflection
import truth_validation
from reasoning import ReasoningMode


class CognitiveCoreError(Exception):
    pass


@dataclass
class CognitiveResult:
    answer:            str
    confidence:         float
    should_revise:      bool
    reasoning_mode:      ReasoningMode
    numeric_consistency: truth_validation.ValidationResult
    reflection_issues:   list[str] = field(default_factory=list)
    memory_recalled:      int = 0
    degraded_steps:        list[str] = field(default_factory=list)


async def think(
    query:             str,
    user_hash:         str,
    self_description:  Optional[str] = None,
    domain:            str = "general",
    mode:              ReasoningMode = ReasoningMode.EXPLAINABILITY,
    fee_result:        Optional[str] = None,
    store_interaction: bool = True,
    timeout_secs:      float = 30.0,
) -> CognitiveResult:
    """The cognitive loop. Raises CognitiveCoreError only if a step with
    no safe fallback fails (reasoning, narration); memory failures are
    absorbed and reported via degraded_steps instead of raised, since a
    down memory backend shouldn't prevent Shujaa from answering at all."""
    degraded: list[str] = []

    # 1. PERCEPTION - normalize the raw query
    perceived = perception.normalize_text(query)

    # 2. MEMORY (recall) - best-effort, never fatal
    memory_context = ""
    recalled_count = 0
    try:
        memories = await memory_bridge.semantic_search(user_hash, perceived.text, top_k=3, timeout_secs=timeout_secs)
        recalled_count = len(memories)
        if memories:
            memory_context = "\n".join(f"- Q: {m.query}\n  A: {m.response}" for m in memories)
    except memory_bridge.MemoryBridgeError:
        degraded.append("memory_recall")

    # 3. REASONING - the core analysis. Fatal if it fails: there's nothing
    # downstream can meaningfully produce without it.
    try:
        reasoning_result = await reasoning.reason(
            query=perceived.text, mode=mode, domain=domain,
            context=memory_context, fee_result=fee_result, timeout_secs=timeout_secs,
        )
    except reasoning.ReasoningError as e:
        raise CognitiveCoreError(f"reasoning step failed: {e}") from e

    # 4. NARRATION - turn the analysis into the actual user-facing answer.
    # Also fatal: reasoning_result alone isn't a response.
    reasoning_context = f"{memory_context}\n\nAnalysis: {reasoning_result.decision_draft}\nJustification: {reasoning_result.justification}".strip()
    try:
        narration_result = await narration.narrate(
            query=perceived.text, context=reasoning_context, fee_results=fee_result,
            self_description=self_description, timeout_secs=timeout_secs,
        )
    except narration.NarrationError as e:
        raise CognitiveCoreError(f"narration step failed: {e}") from e

    # 5. TRUTH VALIDATION - deterministic, always runs, never fails (pure
    # regex/set logic, no network call - see truth_validation's own module
    # docstring for why this is deliberately NOT another LLM call).
    validation_source = "\n".join(filter(None, [fee_result, memory_context]))
    validation = truth_validation.check_numeric_consistency(narration_result.text, validation_source)

    # 6. REFLECTION - self-critique the narrated answer. Non-fatal: a
    # reflection failure means "couldn't self-check", not "no answer" -
    # degrade to should_revise=False (can't recommend revision without a
    # working critique step) rather than blocking the response.
    reflection_confidence = reasoning_result.confidence
    reflection_issues: list[str] = []
    should_revise = not validation.is_consistent
    try:
        reflection_result = await reflection.review(
            query=perceived.text, draft_answer=narration_result.text,
            context=reasoning_context, domain=domain, timeout_secs=timeout_secs,
        )
        reflection_confidence = reflection_result.confidence
        reflection_issues = reflection_result.issues_found
        should_revise = should_revise or reflection_result.should_revise
    except reflection.ReflectionError:
        degraded.append("reflection")

    # 7. MEMORY (store) - best-effort, never fatal
    if store_interaction:
        try:
            await memory_bridge.semantic_store(
                user_hash=user_hash, text=perceived.text, response=narration_result.text,
                intent=domain, timeout_secs=timeout_secs,
            )
        except memory_bridge.MemoryBridgeError:
            degraded.append("memory_store")

    return CognitiveResult(
        answer=narration_result.text,
        confidence=reflection_confidence,
        should_revise=should_revise,
        reasoning_mode=mode,
        numeric_consistency=validation,
        reflection_issues=reflection_issues,
        memory_recalled=recalled_count,
        degraded_steps=degraded,
    )
