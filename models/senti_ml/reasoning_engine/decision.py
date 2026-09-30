"""
R-8: the decision layer D, returning ``Answer | Refused``.

``decide`` is an adapter over the existing Formula Chain Planner
(``tools/formula_chain_planner``). The planner itself is unchanged, so every
existing caller and test keeps working; ``decide`` adds what the planner
alone cannot express:

    facts + goal concept  ->  Answer(value, confidence)  or  Refused(reason, code)

Refusals (fail closed; a refusal never carries a value):

  NO_PLAN         no formula in the hypergraph produces the goal (or the only
                  producers form a cycle that known facts cannot enter).
  HARD_GATED      the goal is only produced by a confirmed fake/buggy formula
                  (``auto_tag.EXCLUDED_FORMULAS``: vat_input_deduction,
                  extra_payment_calculator, prepayment_penalty). Such a
                  formula is never planned through, even if a caller put it in
                  ``metas`` by hand.
  MISSING_INPUTS  a route to the goal exists but some leaf inputs are not among
                  the known facts. ``details`` lists the missing concepts.
                  With alternative routes this is the union of leaves any
                  route needs, i.e. "here is everything not yet supplied".
  LOW_CONFIDENCE  a value was computed, but gamma = exp(-total_cost) is below
                  ``min_confidence``. The value is deliberately withheld.
  EXECUTION_ERROR a planned formula raised or produced a non-finite/non-number.

Confidence is the design doc's gamma = e^(-sum k_i), k_i = -log(conf_i),
summed over each fact actually used and each formula actually used. That is
exactly ``exp(-Plan.total_cost)`` because ``Plan.total_cost`` is already that
sum with shared facts counted once. Independence is assumed, as the doc states.

Determinism: identical (facts, goal, metas, min_confidence) -> identical
result. When several facts state the same concept, the winner is chosen by a
fixed key (highest confidence, then most recent time, then source, then value)
and never by input order.
"""

from __future__ import annotations

import math
from numbers import Real
from typing import Dict, Iterable, Mapping, Optional, Tuple

from ..tools.formula_chain_planner.auto_tag import EXCLUDED_FORMULAS
from ..tools.formula_chain_planner.executor import execute
from ..tools.formula_chain_planner.planner import backward_prune, plan
from ..tools.formula_chain_planner.types import FormulaMeta, build_hyperedges, cost_from_confidence
from .facts import Fact, time_as_utc_datetime
from .result import Answer, Refused, RefusalCode, Result

# A conclusion less likely than a coin flip to be right is not offered as an
# answer. Callers may tighten or loosen this per call.
DEFAULT_MIN_CONFIDENCE = 0.5
_EPS = 1e-9


def select_facts(facts: Iterable[Fact]) -> Dict[str, Fact]:
    """One winning usable fact per concept (deterministic, order-independent)."""
    best: Dict[str, Fact] = {}

    def key(f: Fact):
        return (-f.confidence, -time_as_utc_datetime(f.time).timestamp(), f.source, f.value)

    for f in facts:
        if not f.usable:
            continue
        cur = best.get(f.concept)
        if cur is None or key(f) < key(cur):
            best[f.concept] = f
    return best


def _hard_gated_goal(goal: str) -> Optional[str]:
    """The gated formula a goal concept belongs to, if any.

    Formula-scoped concepts are named "<formula>.<field>", so the prefix
    identifies the producing formula; a bare formula name is also caught.
    """
    prefix = goal.split(".", 1)[0]
    return prefix if prefix in EXCLUDED_FORMULAS else None


def decide(
    goal: str,
    facts: Iterable[Fact],
    metas: Optional[Mapping[str, FormulaMeta]] = None,
    min_confidence: float = DEFAULT_MIN_CONFIDENCE,
) -> Result:
    """Compute ``goal`` from ``facts`` via the Formula Chain Planner.

    ``metas`` defaults to the full Tax/Loan registry
    (``full_registry.build_full_metas``, imported lazily).
    """
    if isinstance(min_confidence, bool) or not isinstance(min_confidence, Real) \
            or not 0.0 <= min_confidence <= 1.0:
        raise ValueError(f"min_confidence must be in [0, 1], got {min_confidence!r}")
    if not isinstance(goal, str) or not goal.strip():
        return Refused("No goal concept was given.", RefusalCode.NO_PLAN)

    gated = _hard_gated_goal(goal)
    if gated is not None:
        return Refused(
            f"'{goal}' comes from formula '{gated}', which is hard-gated as confirmed fake or buggy; "
            f"Senti will not compute it.",
            RefusalCode.HARD_GATED, (gated,),
        )

    if metas is None:
        from ..tools.formula_chain_planner.full_registry import build_full_metas
        metas = build_full_metas()

    # Defense in depth: even if a caller hand-built metas containing a gated
    # formula, it is removed from the search space, not merely penalised.
    usable_metas = {n: m for n, m in metas.items() if n not in EXCLUDED_FORMULAS}
    gated_producers = sorted(
        n for n, m in metas.items() if n in EXCLUDED_FORMULAS and goal in m.outputs.values()
    )

    chosen = select_facts(facts)
    known_values = {c: f.value for c, f in chosen.items()}
    known_costs = {c: cost_from_confidence(f.confidence) for c, f in chosen.items()}

    edges = build_hyperedges(usable_metas)
    result_plan = plan(edges, known_costs, goal)

    if result_plan.unresolved:
        return _explain_unresolved(goal, edges, known_costs, gated_producers)

    try:
        values = execute(result_plan, usable_metas, known_values)
        raw = values[goal]
    except Exception as exc:  # planned formula failed; fail closed with the cause
        return Refused(f"Computing '{goal}' failed: {type(exc).__name__}: {exc}",
                       RefusalCode.EXECUTION_ERROR)
    if isinstance(raw, bool) or not isinstance(raw, Real) or not math.isfinite(float(raw)):
        return Refused(f"Computing '{goal}' produced a non-numeric result: {raw!r}",
                       RefusalCode.EXECUTION_ERROR)

    gamma = min(1.0, max(0.0, math.exp(-result_plan.total_cost)))
    if gamma + _EPS < min_confidence:
        return Refused(
            f"Confidence {gamma:.3f} in '{goal}' is below the required {min_confidence:.3f}; "
            f"the computed value is withheld.",
            RefusalCode.LOW_CONFIDENCE,
        )
    return Answer(value=float(raw), confidence=gamma, goal=goal,
                  formulas=tuple(s.formula for s in result_plan.steps))


def _explain_unresolved(goal, edges, known_costs, gated_producers) -> Refused:
    relevant = backward_prune(edges, goal)
    if not relevant:
        if gated_producers:
            return Refused(
                f"'{goal}' is only produced by hard-gated formula(s) {gated_producers}; "
                f"Senti will not compute it.",
                RefusalCode.HARD_GATED, tuple(gated_producers),
            )
        return Refused(f"No formula produces '{goal}'.", RefusalCode.NO_PLAN)

    produced = {e.head for e in relevant}
    leaves = {t for e in relevant for t in e.tails} - produced
    missing = tuple(sorted(c for c in leaves if c not in known_costs))
    if missing:
        return Refused(
            f"Cannot compute '{goal}': missing inputs {list(missing)}.",
            RefusalCode.MISSING_INPUTS, missing,
        )
    return Refused(f"No formula chain reaches '{goal}' from the known facts.", RefusalCode.NO_PLAN)
