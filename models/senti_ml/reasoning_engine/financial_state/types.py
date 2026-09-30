"""
Core data types for the Financial State Engine.

Per SENTI_REASONING_ENGINE.md ("Financial State Model" and the "Build order"
section, item 1): a first-class, tenant-scoped, versioned, period-aware
representation of one entity's financial reality. This first pass is
deliberately narrow — one entity type (a business), one set of fields (cash,
revenue, payroll, debt) — per the doc's explicit "start narrow" instruction.
Assets/liabilities/cash-flow/tax-position/employees/customers/suppliers/
markets/forecasts/obligations/risks/goals/policies are all future work, not
modeled here.

Two ideas the doc insists on, both encoded directly in the types below:

1. Period-awareness: "KES 10M revenue" is meaningless without "during
   FY2025" (doc, "What makes this proprietary", point 7). Every snapshot
   carries a `Period`, not just a value.

2. Versioning / continuity: "a persistent, versioned representation of the
   entity... so a session has continuity instead of every query starting
   from zero" (doc, point 2) and "trace backward" through financial history
   (Evidence Graph motivation, but the same principle applies to the state
   itself). Snapshots are immutable and additive — recording a new one never
   overwrites or mutates an old one, so `as_of(entity_id, date)` can always
   answer "what did we believe was true back then."

NOTE on Chronos: the doc calls for period-awareness to eventually be wired
through platform/chronos (business days, fiscal periods, day counts) rather
than plain Python dates. That integration is explicitly out of scope for
this first pass — `Period` below uses plain `datetime.date` fields. Swapping
the internals for Chronos-backed fiscal-period objects later should not
require changing the public shape of `Period` (label/start/end), just how
those fields get computed and validated.
"""

from __future__ import annotations

from dataclasses import dataclass
from datetime import date, datetime
from typing import Optional, Tuple

from ..facts import Fact, FactStatus


@dataclass(frozen=True)
class Period:
    """
    The span of time a financial value is true for.

    `label` is the human-facing fiscal period name (e.g. "FY2025", "Q1-2026")
    used in explanations and audit trails; `start`/`end` are inclusive plain
    dates used for ordering and `as_of` lookups.

    Follow-up (not this pass): replace start/end with a Chronos fiscal-period
    object so leap years, non-calendar fiscal years, and business-day-aware
    ranges are handled by platform/chronos instead of raw date arithmetic.
    """
    label: str
    start: date
    end: date

    def __post_init__(self) -> None:
        if self.end < self.start:
            raise ValueError(f"Period '{self.label}': end {self.end} is before start {self.start}")

    def contains(self, when: date) -> bool:
        return self.start <= when <= self.end


@dataclass(frozen=True)
class FinancialSnapshot:
    """
    One immutable, versioned record of an entity's financial reality for a
    given period. Narrow field set per the doc's "start narrow" instruction:

      - cash     : cash on hand at/through the period (KES)
      - revenue  : revenue recognized during the period (KES)
      - payroll  : payroll expense during the period (KES)
      - debt     : outstanding debt/liability balance at period end (KES)

    `version` is a strictly increasing integer per entity, assigned by the
    store at record time (never chosen by the caller) so ordering is
    unambiguous regardless of clock skew. `recorded_at` is the wall-clock
    time the snapshot was written (audit trail: "when did Senti learn this",
    as distinct from `period`, which is "when is this financially true").
    """
    entity_id: str
    version: int
    period: Period
    recorded_at: datetime
    cash: float
    revenue: float
    payroll: float
    debt: float

    def as_concepts(self) -> dict:
        """
        Export this snapshot's fields as a {concept_name: value} dict shaped
        to be handed straight to formula_chain_planner.plan()'s `known`
        argument (see formula_chain_planner/demo.py for the exact shape it
        expects: plain concept-name -> float).

        Concept names use the planner's existing "<Name><Currency>" style.
        `GrossSalaryKES` is included as an explicit, documented alias for
        `payroll`: the pilot formula registry (meta_registry.build_pilot_metas)
        only knows about payroll-shaped money as "GrossSalaryKES" (it derives
        TaxAmountKES / NetPayKES from it). Treating total payroll outlay as
        the gross-salary base is a simplification for this narrow pilot, not
        a claim that payroll == one employee's gross salary; a future,
        payroll-aware formula set would replace this alias rather than
        stretch it further.
        """
        return {
            "CashKES": self.cash,
            "RevenueKES": self.revenue,
            "PayrollKES": self.payroll,
            "DebtKES": self.debt,
            "GrossSalaryKES": self.payroll,
        }

    def as_facts(self, confidence: float = 1.0) -> Tuple[Fact, ...]:
        """
        Emit this snapshot as R-6 ``Fact`` objects (the M side of the shared
        L/M contract in SENTI_REASONING_ENGINE.md), one per concept in
        ``as_concepts()``, in that method's (deterministic) order.

          - time       : the period end (a plain date, consistent with
                         ``Period``; "when the value is true for")
          - source     : ``financial_state:<entity_id>``
          - provenance : snapshot id + version, period label, recorded_at
                         (an aware datetime), plus an ``alias`` marker on the
                         ``GrossSalaryKES`` fact so the payroll simplification
                         stays visible downstream
          - confidence : ``confidence`` (default 1.0). M does not score
                         trust -- V does (see validation.validate_facts).
          - status     : RAW (retrieved, not yet validated)
        """
        base = (
            f"snapshot:{self.entity_id}@v{self.version}",
            f"period:{self.period.label}",
            f"recorded_at:{self.recorded_at.isoformat()}",
        )
        facts = []
        for concept, value in self.as_concepts().items():
            provenance = base + (("alias:PayrollKES",) if concept == "GrossSalaryKES" else ())
            facts.append(Fact(
                value=value,
                concept=concept,
                time=self.period.end,
                source=f"financial_state:{self.entity_id}",
                provenance=provenance,
                confidence=confidence,
                status=FactStatus.RAW,
            ))
        return tuple(facts)


@dataclass
class EntityFinancialState:
    """
    Tenant-scoped container for one entity's full snapshot history. This is
    the "place to put the entity's financial reality" the doc's build order
    says nothing else can work without. It never overwrites history: all
    mutation goes through the store (financial_state.store), which appends
    new versions and leaves old ones untouched.
    """
    entity_id: str
    tenant_id: str
    display_name: Optional[str] = None
