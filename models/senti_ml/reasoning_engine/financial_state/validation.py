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

  - For snapshots the only validation dimension is temporal freshness — how
    long ago a snapshot's period ended. This is exactly the
    confidence_temporal = e^(-λ · age) term already specified in
    SENTI_REASONING_ENGINE.md's Formula Chain Planner cost model. We are
    applying math that already exists in this codebase to a new kind of
    input (facts, not formulas), not inventing a second confidence system.
  - Facts (validate_facts) carry their source and time, so they are also
    checked for source quality and for contradiction with each other. Full
    provenance tracing still needs the Evidence Graph the design doc
    describes, which is still just a design.

The result: facts now enter the planner with a real, decaying cost instead
of a flat 0.0 — the M→D handoff this file closes is the same handoff
demo.py used to skip entirely.
"""

from __future__ import annotations

from datetime import date, datetime, timezone
from math import exp, log
from typing import Dict, Iterable, Mapping, Optional, Tuple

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


def _when(f: Fact) -> date:
    return f.time.astimezone(timezone.utc).date() if isinstance(f.time, datetime) else f.time


def _source_quality(source: str, table: Optional[Mapping[str, float]]) -> float:
    """The caller's rating for this source: exact name first, then the part before ':' ("financial_state:acme")."""
    if not table:
        return 1.0
    quality = table.get(source, table.get(source.split(":", 1)[0], 1.0))
    if not 0.0 <= quality <= 1.0:
        raise ValueError(f"source quality for {source!r} must be between 0 and 1, got {quality!r}")
    return quality


def _agreement(a: float, b: float) -> float:
    """1.0 when equal, the smaller over the larger otherwise, 0.0 when the signs differ or only one is zero."""
    if a == b:
        return 1.0
    if a * b <= 0:
        return 0.0
    return min(abs(a), abs(b)) / max(abs(a), abs(b))


def validate_facts(
    facts: Iterable[Fact],
    as_of: date,
    half_life_days: float = DEFAULT_HALF_LIFE_DAYS,
    source_quality: Optional[Mapping[str, float]] = None,
) -> Tuple[Fact, ...]:
    """
    V over R-6 Facts, for facts from M and from L alike. Each usable fact's
    confidence is multiplied by three terms and its status becomes VALIDATED:

      freshness      e^(-lambda * age), age in whole days from the fact's
                     ``time`` to ``as_of`` (clamped at 0; an aware datetime is
                     read in UTC);
      source quality the caller's rating of the source, 1.0 when not rated;
      agreement      how close it is to the usable fact from another source
                     that disagrees most about the same concept on the same
                     day (100 against 80 gives 0.8). Neither side is
                     presumed right, so both lose confidence.

    REJECTED and SUPERSEDED facts pass through unchanged and contradict
    nothing. Inputs are never mutated.
    """
    facts = tuple(facts)
    decay_rate = log(2) / half_life_days
    peers: Dict[Tuple[str, date], list] = {}
    for f in facts:
        if f.usable:
            peers.setdefault((f.concept, _when(f)), []).append(f)
    out = []
    for f in facts:
        if not f.usable:
            out.append(f)
            continue
        when = _when(f)
        freshness = exp(-decay_rate * max(0, (as_of - when).days))
        agreement = min((_agreement(f.value, other.value) for other in peers[(f.concept, when)]
                         if other.source != f.source), default=1.0)
        out.append(f.replace(confidence=f.confidence * freshness * _source_quality(f.source, source_quality) * agreement,
                             status=FactStatus.VALIDATED))
    return tuple(out)
