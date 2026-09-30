"""
In-memory repository for EntityFinancialState / FinancialSnapshot.

No database integration in this first pass (per the task's scope) — this is
a dict-backed store so the versioning and "trace backward" behavior can be
built and proven correctly before deciding on persistence. Swapping the
internals for a real datastore later should not require changing this
class's public method signatures, only what backs `_states`/`_snapshots`.

Concurrency: not addressed here (single-process, in-memory, first pass).
"""

from __future__ import annotations

from datetime import date, datetime, timezone
from typing import Dict, Iterable, List, Optional, Tuple

from ..facts import Fact, USABLE_STATUSES
from .types import EntityFinancialState, FinancialSnapshot, Period


class UnknownEntityError(KeyError):
    pass


class NoSnapshotError(RuntimeError):
    pass


class FinancialStateStore:
    """
    Repository supporting:
      - create_entity(...)              register a new tenant-scoped entity
      - record_snapshot(...)            append a new versioned snapshot
      - current(entity_id)               latest snapshot
      - as_of(entity_id, when)          latest snapshot true at a past date
                                          (the "trace backward" capability)
      - history(entity_id)               full version history, oldest first
    """

    def __init__(self) -> None:
        self._states: Dict[str, EntityFinancialState] = {}
        self._snapshots: Dict[str, List[FinancialSnapshot]] = {}

    # -- entity lifecycle ---------------------------------------------------

    def create_entity(
        self,
        entity_id: str,
        tenant_id: str,
        display_name: Optional[str] = None,
    ) -> EntityFinancialState:
        if entity_id in self._states:
            raise ValueError(f"Entity '{entity_id}' already exists")
        state = EntityFinancialState(entity_id=entity_id, tenant_id=tenant_id, display_name=display_name)
        self._states[entity_id] = state
        self._snapshots[entity_id] = []
        return state

    def get_entity(self, entity_id: str) -> EntityFinancialState:
        try:
            return self._states[entity_id]
        except KeyError:
            raise UnknownEntityError(entity_id) from None

    # -- snapshot lifecycle ---------------------------------------------------

    def record_snapshot(
        self,
        entity_id: str,
        period: Period,
        cash: float,
        revenue: float,
        payroll: float,
        debt: float,
        recorded_at: Optional[datetime] = None,
    ) -> FinancialSnapshot:
        """
        Append a new versioned snapshot for `entity_id`. Never overwrites an
        existing snapshot — this is the "continuity of financial reality"
        behavior the design doc calls for: every call adds a new version,
        the old ones remain retrievable via as_of()/history().
        """
        if entity_id not in self._states:
            raise UnknownEntityError(entity_id)

        existing = self._snapshots[entity_id]
        next_version = existing[-1].version + 1 if existing else 1
        snapshot = FinancialSnapshot(
            entity_id=entity_id,
            version=next_version,
            period=period,
            recorded_at=recorded_at or datetime.now(timezone.utc),
            cash=cash,
            revenue=revenue,
            payroll=payroll,
            debt=debt,
        )
        existing.append(snapshot)
        return snapshot

    def current(self, entity_id: str) -> FinancialSnapshot:
        """Most recently recorded snapshot (highest version)."""
        if entity_id not in self._states:
            raise UnknownEntityError(entity_id)
        snapshots = self._snapshots[entity_id]
        if not snapshots:
            raise NoSnapshotError(f"Entity '{entity_id}' has no recorded snapshots")
        return snapshots[-1]

    def as_of(self, entity_id: str, when: date) -> FinancialSnapshot:
        """
        The "trace backward" capability: return the snapshot whose period
        was in effect on `when`, or if none matches exactly, the latest
        snapshot whose period ended on or before `when` (the most recent
        financial reality believed true at that date). Raises NoSnapshotError
        if no snapshot exists at or before `when`.
        """
        if entity_id not in self._states:
            raise UnknownEntityError(entity_id)
        snapshots = self._snapshots[entity_id]

        exact = [s for s in snapshots if s.period.contains(when)]
        if exact:
            return max(exact, key=lambda s: s.version)

        eligible = [s for s in snapshots if s.period.end <= when]
        if not eligible:
            raise NoSnapshotError(
                f"Entity '{entity_id}' has no snapshot in effect on or before {when}"
            )
        return max(eligible, key=lambda s: s.version)

    def history(self, entity_id: str) -> List[FinancialSnapshot]:
        """Full version history, oldest first."""
        if entity_id not in self._states:
            raise UnknownEntityError(entity_id)
        return list(self._snapshots[entity_id])

    # -- Fact (R-6) integration ---------------------------------------------

    def facts_current(self, entity_id: str) -> Tuple[Fact, ...]:
        """The current snapshot emitted as RAW ``Fact`` objects."""
        return self.current(entity_id).as_facts()

    def facts_as_of(self, entity_id: str, when: date) -> Tuple[Fact, ...]:
        """The snapshot in effect on ``when`` (see as_of) emitted as facts."""
        return self.as_of(entity_id, when).as_facts()

    def record_snapshot_from_facts(
        self,
        entity_id: str,
        period: Period,
        facts: Iterable[Fact],
        recorded_at: Optional[datetime] = None,
    ) -> FinancialSnapshot:
        """
        Hold facts in the state: build and append a new snapshot from Facts.

        Strict on purpose -- a snapshot is a fixed-shape record, so this never
        guesses. It raises ValueError if any of CashKES / RevenueKES /
        PayrollKES / DebtKES is missing or given twice, if a fact carries a
        concept the snapshot cannot hold, or if a fact is not usable
        (REJECTED / SUPERSEDED). The derived ``GrossSalaryKES`` alias is
        accepted only if it equals PayrollKES, then ignored (it is recomputed
        by ``as_concepts``).
        """
        fields = {"CashKES": "cash", "RevenueKES": "revenue",
                  "PayrollKES": "payroll", "DebtKES": "debt"}
        found: Dict[str, float] = {}
        alias: Optional[float] = None
        for f in facts:
            if f.status not in USABLE_STATUSES:
                raise ValueError(f"fact for '{f.concept}' has unusable status {f.status.value!r}")
            if f.concept == "GrossSalaryKES":
                if alias is not None:
                    raise ValueError("duplicate fact for 'GrossSalaryKES'")
                alias = f.value
            elif f.concept in fields:
                if f.concept in found:
                    raise ValueError(f"duplicate fact for '{f.concept}'")
                found[f.concept] = f.value
            else:
                raise ValueError(f"concept '{f.concept}' cannot be held by a FinancialSnapshot")
        missing = sorted(set(fields) - set(found))
        if missing:
            raise ValueError(f"missing facts for: {missing}")
        if alias is not None and alias != found["PayrollKES"]:
            raise ValueError("GrossSalaryKES fact disagrees with PayrollKES")
        return self.record_snapshot(
            entity_id, period,
            recorded_at=recorded_at,
            **{attr: found[concept] for concept, attr in fields.items()},
        )
