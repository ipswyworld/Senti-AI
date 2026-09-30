"""
R-6: the shared Fact schema.

SENTI_REASONING_ENGINE.md defines one shared contract between the language
step L and the memory step M:

    Fact = (value, concept, time, source, provenance, confidence, status)

Both operators must emit facts in this shape so that V (validation) has
exactly one input type regardless of where a number came from. Without it, a
number typed into a query and a number pulled from a verified accounting
snapshot would be indistinguishable once inside the system.

Design choices (each enforced by validation in ``__post_init__``):

* Immutable. ``Fact`` is a frozen dataclass and ``provenance`` is a tuple, so a
  fact can be shared across operators without defensive copying. Use
  :meth:`Fact.replace` to derive a modified copy (e.g. V re-scoring
  confidence); the original is never mutated.
* ``time`` is consistent with the Financial State package: either a plain
  ``datetime.date`` (what ``financial_state.Period`` uses) or a
  timezone-aware ``datetime`` (what ``FinancialSnapshot.recorded_at`` uses).
  A *naive* ``datetime`` is rejected, because it has no defined instant and
  would silently compare wrongly against aware values.
* ``confidence`` is in [0, 1] and finite. ``value`` is a finite real number
  (booleans and NaN/inf are rejected).
* ``status`` is a :class:`FactStatus`, matching the operator vocabulary in the
  design doc: ``GIVEN`` (L output), ``RAW`` (M output), ``VALIDATED`` (V
  output), plus the terminal states ``REJECTED`` and ``SUPERSEDED``.
* Serialization is a lossless round trip (:meth:`Fact.to_dict` /
  :meth:`Fact.from_dict`, and JSON wrappers). ``from_dict`` is strict: missing
  or unknown keys are errors, never silently defaulted.

This module is a leaf: it imports nothing from the rest of the package, so
any operator can depend on it without import cycles.
"""

from __future__ import annotations

import json
import math
from dataclasses import dataclass, replace as _dc_replace
from datetime import date, datetime, timezone
from enum import Enum
from numbers import Real
from typing import Any, Dict, Iterable, Tuple, Union

FactTime = Union[date, datetime]


class FactValidationError(ValueError):
    """Raised when a Fact (or its serialized form) violates the schema."""


class FactStatus(str, Enum):
    GIVEN = "given"            # stated by the user; emitted by L
    RAW = "raw"                # retrieved from state; emitted by M, not yet validated
    VALIDATED = "validated"    # passed through V
    REJECTED = "rejected"      # V (or a human) ruled it out; must not feed D
    SUPERSEDED = "superseded"  # replaced by a newer fact; kept for the audit trail


# Statuses a decision step may compute from. REJECTED / SUPERSEDED facts are
# kept for tracing backward but must never become inputs to a formula.
USABLE_STATUSES = frozenset({FactStatus.GIVEN, FactStatus.RAW, FactStatus.VALIDATED})

_FIELDS = ("value", "concept", "time", "time_kind", "source",
           "provenance", "confidence", "status")


def _is_aware(dt: datetime) -> bool:
    return dt.tzinfo is not None and dt.tzinfo.utcoffset(dt) is not None


def time_as_utc_datetime(when: FactTime) -> datetime:
    """A total-order key for mixed date / aware-datetime fact times.

    A plain date is read as midnight UTC of that day. Used only for ordering
    (e.g. "most recent fact wins"); it never rewrites the stored ``time``.
    """
    if isinstance(when, datetime):
        return when.astimezone(timezone.utc)
    return datetime(when.year, when.month, when.day, tzinfo=timezone.utc)


@dataclass(frozen=True)
class Fact:
    value: float
    concept: str
    time: FactTime
    source: str
    provenance: Tuple[str, ...]
    confidence: float
    status: FactStatus

    def __post_init__(self) -> None:
        # value: finite real number, not a bool. Normalized to float so that
        # int 36 and float 36.0 are the same fact after a round trip.
        v = self.value
        if isinstance(v, bool) or not isinstance(v, Real):
            raise FactValidationError(f"value must be a real number, got {type(v).__name__}")
        v = float(v)
        if not math.isfinite(v):
            raise FactValidationError(f"value must be finite, got {v!r}")
        object.__setattr__(self, "value", v)

        # concept / source: non-empty strings.
        for name in ("concept", "source"):
            s = getattr(self, name)
            if not isinstance(s, str) or not s.strip():
                raise FactValidationError(f"{name} must be a non-empty string")

        # time: plain date or timezone-aware datetime (datetime is a subclass
        # of date, so test it first).
        t = self.time
        if isinstance(t, datetime):
            if not _is_aware(t):
                raise FactValidationError(
                    "time must be a plain date or a timezone-aware datetime; got a naive datetime"
                )
        elif not isinstance(t, date):
            raise FactValidationError(f"time must be a date or datetime, got {type(t).__name__}")

        # provenance: tuple of non-empty strings. A single str or any iterable
        # of str is accepted at construction and frozen into a tuple.
        p = self.provenance
        if isinstance(p, str):
            p = (p,)
        else:
            try:
                p = tuple(p)
            except TypeError:
                raise FactValidationError("provenance must be a string or an iterable of strings") from None
        if not all(isinstance(x, str) and x.strip() for x in p):
            raise FactValidationError("provenance entries must be non-empty strings")
        object.__setattr__(self, "provenance", p)

        # confidence: finite float in [0, 1], not a bool.
        c = self.confidence
        if isinstance(c, bool) or not isinstance(c, Real):
            raise FactValidationError(f"confidence must be a real number, got {type(c).__name__}")
        c = float(c)
        if not math.isfinite(c) or not 0.0 <= c <= 1.0:
            raise FactValidationError(f"confidence must be in [0, 1], got {c!r}")
        object.__setattr__(self, "confidence", c)

        # status: enum member; a matching string value is accepted and coerced.
        s = self.status
        if not isinstance(s, FactStatus):
            try:
                s = FactStatus(s)
            except ValueError:
                raise FactValidationError(
                    f"status must be one of {[m.value for m in FactStatus]}, got {s!r}"
                ) from None
        object.__setattr__(self, "status", s)

    # -- derivation ---------------------------------------------------------

    def replace(self, **changes: Any) -> "Fact":
        """A modified copy (re-validated). The original is never mutated."""
        return _dc_replace(self, **changes)

    @property
    def usable(self) -> bool:
        return self.status in USABLE_STATUSES

    # -- serialization ------------------------------------------------------

    def to_dict(self) -> Dict[str, Any]:
        """JSON-safe dict. ``time_kind`` records whether ``time`` was a date
        or an aware datetime so :meth:`from_dict` restores the exact type."""
        is_dt = isinstance(self.time, datetime)
        return {
            "value": self.value,
            "concept": self.concept,
            "time": self.time.isoformat(),
            "time_kind": "datetime" if is_dt else "date",
            "source": self.source,
            "provenance": list(self.provenance),
            "confidence": self.confidence,
            "status": self.status.value,
        }

    @classmethod
    def from_dict(cls, data: Dict[str, Any]) -> "Fact":
        if not isinstance(data, dict):
            raise FactValidationError("Fact.from_dict expects a dict")
        missing = [k for k in _FIELDS if k not in data]
        unknown = [k for k in data if k not in _FIELDS]
        if missing:
            raise FactValidationError(f"missing keys: {missing}")
        if unknown:
            raise FactValidationError(f"unknown keys: {unknown}")

        kind = data["time_kind"]
        raw = data["time"]
        if not isinstance(raw, str):
            raise FactValidationError("time must be an ISO-8601 string")
        try:
            if kind == "datetime":
                when: FactTime = datetime.fromisoformat(raw)
            elif kind == "date":
                when = date.fromisoformat(raw)
            else:
                raise FactValidationError(f"time_kind must be 'date' or 'datetime', got {kind!r}")
        except ValueError as exc:
            raise FactValidationError(f"unparseable time {raw!r}: {exc}") from None

        prov = data["provenance"]
        if isinstance(prov, str) or not isinstance(prov, (list, tuple)):
            raise FactValidationError("provenance must be a list of strings")

        return cls(
            value=data["value"],
            concept=data["concept"],
            time=when,
            source=data["source"],
            provenance=tuple(prov),
            confidence=data["confidence"],
            status=data["status"],
        )

    def to_json(self) -> str:
        return json.dumps(self.to_dict(), sort_keys=True)

    @classmethod
    def from_json(cls, text: str) -> "Fact":
        try:
            return cls.from_dict(json.loads(text))
        except json.JSONDecodeError as exc:
            raise FactValidationError(f"invalid JSON: {exc}") from None


def facts_to_json(facts: Iterable[Fact]) -> str:
    return json.dumps([f.to_dict() for f in facts], sort_keys=True)


def facts_from_json(text: str) -> Tuple[Fact, ...]:
    try:
        rows = json.loads(text)
    except json.JSONDecodeError as exc:
        raise FactValidationError(f"invalid JSON: {exc}") from None
    if not isinstance(rows, list):
        raise FactValidationError("expected a JSON list of facts")
    return tuple(Fact.from_dict(r) for r in rows)
