"""
The minimal V (validation) step between Financial State (M) and the Formula
Chain Planner (D).

Why this exists: until now, every fact coming out of FinancialSnapshot.
as_concepts() was injected into the planner at cost=0.0 (confidence=1.0) —
unconditional trust, with no validation step in between. That's the
"retrieve and trust" reading of M that quietly violates the M-then-V
ordering in SENTI_REASONING_ENGINE.md's S(x,c) = D∘V∘M∘A∘L composition (see
that doc's operator-contract discussion for the full argument).

This module is deliberately the MINIMAL fix, not a general validation
engine or an Evidence Graph:

  - The only validation dimension implemented is temporal freshness — how
    long ago a snapshot's period ended. This is exactly the
    confidence_temporal = e^(-λ · age) term already specified in
    SENTI_REASONING_ENGINE.md's Formula Chain Planner cost model. We are
    applying math that already exists in this codebase to a new kind of
    input (facts, not formulas), not inventing a second confidence system.
  - Source-quality validation, contradiction-checking against other facts,
    and full provenance (where did this number actually come from) are
    explicitly out of scope. FinancialSnapshot doesn't carry that
    information yet — building this out further needs the Evidence Graph
    the design doc describes, which is still just a design.

The result: facts now enter the planner with a real, decaying cost instead
of a flat 0.0 — the M→D handoff this file closes is the same handoff
demo.py used to skip entirely.
"""

from __future__ import annotations

from datetime import date, datetime, timezone
from math import exp, log
from typing import Dict, Iterable, Tuple

from ...tools.formula_chain_planner.types import cost_from_confidence
from ..facts import Fact, FactStatus
from .types import FinancialSnapshot

# Half-life: how many days until a snapshot's temporal confidence decays to
# 50%. 180 days (~6 months) is a starting default, not a derived constant —
# a snapshot six months past its period end is treated as half as
# trustworthy as one from today, because real cash/revenue/debt figures
# move over that horizon. Expose it as a parameter rather than burying it,
# per the audit's own complaint about unparameterized magic numbers.
DEFAULT_HALF_LIFE_DAYS = 180.0


def temporal_confidence(
    snapshot: FinancialSnapshot,
    as_of: date,
    half_life_days: float = DEFAULT_HALF_LIFE_DAYS,
) -> float:
    """
    confidence = e^(-λ · age), where age = days since the snapshot's period
    ended and λ = ln(2) / half_life_days (so confidence is exactly 0.5 at
    one half-life). A snapshot whose period end is in the future (or is
    `as_of` itself) is treated as fully current: age is clamped to >= 0.
    """
    age_days = max(0, (as_of - snapshot.period.end).days)
    decay_rate = log(2) / half_life_days
    return exp(-decay_rate * age_days)


def validate(
    snapshot: FinancialSnapshot,
    as_of: date,
    half_life_days: float = DEFAULT_HALF_LIFE_DAYS,
) -> Dict[str, Tuple[float, float]]:
    """
    The V step itself: turns a raw FinancialSnapshot (M's output) into
    {concept: (value, confidence)} — validated facts, not merely retrieved
    ones. Every concept from the same snapshot currently shares one
    confidence (the snapshot's overall freshness) since FinancialSnapshot
    doesn't yet track per-field provenance/timestamps separately; that's a
    natural extension once the Evidence Graph exists.
    """
    confidence = temporal_confidence(snapshot, as_of, half_life_days)
    return {concept: (value, confidence) for concept, value in snapshot.as_concepts().items()}


def as_known_costs(
    snapshot: FinancialSnapshot,
    as_of: date,
    half_life_days: float = DEFAULT_HALF_LIFE_DAYS,
) -> Dict[str, float]:
    """
    Converts validated facts into the {concept: cost} shape
    formula_chain_planner.planner.plan() expects for its `known` argument —
    cost = -log(confidence), the exact function the planner already uses
    for its own formulas (formula_chain_planner/types.py). This is the
    actual fix for the M->D gap: facts now enter the planner with a real,
    freshness-derived cost instead of an unconditional 0.0.
    """
    validated = validate(snapshot, as_of, half_life_days)
    return {concept: cost_from_confidence(confidence) for concept, (value, confidence) in validated.items()}


def validate_facts(
    facts: Iterable[Fact],
    as_of: date,
    half_life_days: float = DEFAULT_HALF_LIFE_DAYS,
) -> Tuple[Fact, ...]:
    """
    V over R-6 Facts: the same temporal decay as ``validate``, but on the
    shared Fact type, so it applies equally to facts from M and from L.

    Each usable fact's confidence is multiplied by e^(-lambda * age), where age
    is whole days from the fact's ``time`` to ``as_of`` (clamped at 0; an aware
    datetime is read in UTC), and its status becomes VALIDATED. REJECTED and
    SUPERSEDED facts pass through unchanged. Inputs are never mutated.
    """
    decay_rate = log(2) / half_life_days
    out = []
    for f in facts:
        if not f.usable:
            out.append(f)
            continue
        when = f.time.astimezone(timezone.utc).date() if isinstance(f.time, datetime) else f.time
        age_days = max(0, (as_of - when).days)
        out.append(f.replace(confidence=f.confidence * exp(-decay_rate * age_days),
                             status=FactStatus.VALIDATED))
    return tuple(out)
