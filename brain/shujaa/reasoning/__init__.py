"""
reasoning/ - per the brain/shujaa/ architecture: "Owns the reasoning
process itself, including deductive, inductive, abductive, causal,
probabilistic, financial, legal, mathematical, temporal, and graph
reasoning. It may invoke one or more LLM workers but is not itself an LLM
caller." (Matches SENTI_TODO.md Track 4's named reasoning-mode list plus
'explainability', which core/src/brain/explainability.rs already partially
covers in Rust for hallucination-risk heuristics - not duplicated here.)

"Not itself an LLM caller" is taken literally: every mode below dispatches
through tool_use.invoke("rlm_worker", ...) rather than calling
adapters.get_backend() directly - reasoning/ decides WHAT to ask and HOW to
frame it per mode, ml_workers/rlm_worker.py still owns the actual model
call, exactly like the module docstring says.

Two honest, checked-not-guessed gaps:
  - TEMPORAL mode should defer to platform/chronos (a real, deep Rust
    crate - business_day.rs, holidays/ per-country, day_counts.rs,
    fiscal.rs, ~20 files) for anything date-arithmetic, per SENTI_TODO's
    own explicit rule ("reason about time, never be the source of 'now' -
    that's Chronos's job"). Checked directly: nothing exposes chronos's
    calendar logic over HTTP today (only /api/v2/chronos/org-time-policy
    and /user-time-profile exist, and those are preference storage, not a
    calendar/business-day computation endpoint). TEMPORAL mode below uses
    Python's own datetime as an honest placeholder for "what is now" -
    NOT a reimplementation of Chronos's holiday/business-day logic, which
    would be a real duplicate-effort trap. Swap this for a real HTTP call
    the day Chronos gets one.
  - MATHEMATICAL/FINANCIAL modes accept an optional pre-computed
    fee_result so a caller who already has a verified fee_engine output
    can pass it through for reasoning to explain rather than recompute -
    matching the "FEE numbers only from fee_engine, never invented"
    principle already enforced in ml_workers/llm_worker.py's system
    prompt. If no fee_result is given, these modes still work (RLM will
    reason in prose, same as any other mode) but the caller is on notice
    via the docstring that unverified numeric claims are then possible.
"""
from dataclasses import dataclass, field
from enum import Enum
from typing import Optional

import tool_use


class ReasoningMode(str, Enum):
    DEDUCTIVE      = "deductive"
    INDUCTIVE      = "inductive"
    ABDUCTIVE      = "abductive"
    CAUSAL         = "causal"
    FINANCIAL      = "financial"
    LEGAL          = "legal"
    MATHEMATICAL   = "mathematical"
    TEMPORAL       = "temporal"
    GRAPH          = "graph"
    EXPLAINABILITY = "explainability"


_MODE_FRAMING: dict[ReasoningMode, str] = {
    ReasoningMode.DEDUCTIVE:      "Reason deductively: apply general rules/premises to reach a certain conclusion. State the rule(s) used.",
    ReasoningMode.INDUCTIVE:      "Reason inductively: generalize from specific observations/examples. State the pattern observed and its confidence.",
    ReasoningMode.ABDUCTIVE:      "Reason abductively: find the most plausible explanation for the observation given. State competing explanations considered.",
    ReasoningMode.CAUSAL:         "Reason causally: identify cause-and-effect relationships, not just correlation. State the causal mechanism.",
    ReasoningMode.FINANCIAL:      "Reason about the financial mechanics specifically: cash flow, risk, return, cost - grounded in any pre-computed figures given, never inventing new ones.",
    ReasoningMode.LEGAL:          "Reason about the legal/regulatory position specifically: cite the applicable rule/act/regulation where known, flag where it's not certain.",
    ReasoningMode.MATHEMATICAL:   "Reason about the mathematical/quantitative structure specifically. Use any pre-computed figures given verbatim; do not invent new arithmetic.",
    ReasoningMode.TEMPORAL:       "Reason about time: durations, ordering, deadlines, recurrence. Use the reference 'current time' given; never assert a different current date/time.",
    ReasoningMode.GRAPH:          "Reason about entities and their relationships (ownership, employment, debt, supply chains) as a structured graph, not just prose facts.",
    ReasoningMode.EXPLAINABILITY: "Explain the reasoning behind a prior conclusion: make the inference chain explicit, cite the specific evidence each step relies on.",
}


class ReasoningError(Exception):
    pass


@dataclass
class ReasoningResult:
    mode:           ReasoningMode
    decision_draft: str
    justification:  str
    confidence:     float
    evidence:       list[str] = field(default_factory=list)
    model_version:  str = ""


async def reason(
    query:       str,
    mode:        ReasoningMode,
    domain:      str = "analysis",
    context:     str = "",
    fee_result:  Optional[str] = None,
    timeout_secs: float = 30.0,
) -> ReasoningResult:
    """Dispatches to dedicated mode-specific solvers under reasoning/."""
    try:
        if mode == ReasoningMode.DEDUCTIVE:
            from .deductive.solver import DeductiveSolver
            return await DeductiveSolver().solve(query, context, domain, timeout_secs)
        elif mode == ReasoningMode.INDUCTIVE:
            from .inductive.solver import InductiveSolver
            return await InductiveSolver().solve(query, context, domain, timeout_secs)
        elif mode == ReasoningMode.ABDUCTIVE:
            from .abductive.solver import AbductiveSolver
            return await AbductiveSolver().solve(query, context, domain, timeout_secs)
        elif mode == ReasoningMode.CAUSAL:
            from .causal.solver import CausalSolver
            return await CausalSolver().solve(query, context, domain, timeout_secs)
        elif mode == ReasoningMode.FINANCIAL:
            from .financial.solver import FinancialSolver
            return await FinancialSolver().solve(query, context, fee_result, domain, timeout_secs)
        elif mode == ReasoningMode.LEGAL:
            from .legal.solver import LegalSolver
            return await LegalSolver().solve(query, context, domain, timeout_secs)
        elif mode == ReasoningMode.MATHEMATICAL:
            from .mathematical.solver import MathematicalSolver
            return await MathematicalSolver().solve(query, context, fee_result, domain, timeout_secs)
        elif mode == ReasoningMode.TEMPORAL:
            from .temporal.solver import TemporalSolver
            return await TemporalSolver().solve(query, context, domain, timeout_secs)
        elif mode == ReasoningMode.GRAPH:
            from .graph.solver import GraphSolver
            return await GraphSolver().solve(query, context, domain, timeout_secs)
        elif mode == ReasoningMode.EXPLAINABILITY:
            from .explanations.solver import ExplanationSolver
            return await ExplanationSolver().solve(query, context, domain, timeout_secs)
        else:
            raise ReasoningError(f"Unsupported reasoning mode: {mode}")
    except Exception as e:
        if isinstance(e, ReasoningError):
            raise e
        raise ReasoningError(f"Reasoning solver failed for mode={mode.value}: {e}") from e
