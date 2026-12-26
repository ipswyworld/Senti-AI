"""R-6: Fact schema + Financial State integration."""
import dataclasses
import json
import math
from datetime import date, datetime, timedelta, timezone

import pytest

from models.senti_ml.reasoning_engine.facts import (
    Fact, FactStatus, FactValidationError, facts_from_json, facts_to_json,
    time_as_utc_datetime,
)
from models.senti_ml.reasoning_engine.financial_state import (
    FinancialStateStore, Period, validate_facts,
)

EAT = timezone(timedelta(hours=3))


def make(**over):
    base = dict(value=100000.0, concept="GrossSalaryKES", time=date(2026, 1, 31),
                source="user_query", provenance=("span:0-6",), confidence=0.9,
                status=FactStatus.GIVEN)
    base.update(over)
    return Fact(**base)


# --- construction / validation -------------------------------------------

def test_valid_fact_and_normalization():
    f = make(value=36, provenance=["a", "b"], status="raw")
    assert f.value == 36.0 and isinstance(f.value, float)
    assert f.provenance == ("a", "b")          # list frozen into a tuple
    assert f.status is FactStatus.RAW           # string coerced to enum


def test_immutable():
    f = make()
    with pytest.raises(dataclasses.FrozenInstanceError):
        f.value = 1.0
    with pytest.raises(dataclasses.FrozenInstanceError):
        f.confidence = 0.1
    assert isinstance(f.provenance, tuple)


def test_replace_returns_new_validated_copy():
    f = make()
    g = f.replace(confidence=0.5, status=FactStatus.VALIDATED)
    assert (f.confidence, f.status) == (0.9, FactStatus.GIVEN)
    assert (g.confidence, g.status) == (0.5, FactStatus.VALIDATED)
    with pytest.raises(FactValidationError):
        f.replace(confidence=2.0)


@pytest.mark.parametrize("c", [-0.01, 1.01, float("nan"), float("inf"), True, "0.5", None])
def test_confidence_must_be_in_unit_interval(c):
    with pytest.raises(FactValidationError):
        make(confidence=c)


@pytest.mark.parametrize("c", [0.0, 1.0, 0.5])
def test_confidence_bounds_inclusive(c):
    assert make(confidence=c).confidence == c


@pytest.mark.parametrize("v", [float("nan"), float("inf"), -math.inf, True, "5", None])
def test_value_must_be_finite_real(v):
    with pytest.raises(FactValidationError):
        make(value=v)


@pytest.mark.parametrize("s", ["", "  ", None, 5])
def test_concept_and_source_must_be_nonempty_strings(s):
    with pytest.raises(FactValidationError):
        make(concept=s)
    with pytest.raises(FactValidationError):
        make(source=s)


@pytest.mark.parametrize("s", ["maybe", None, 3, ""])
def test_status_must_be_enum_value(s):
    with pytest.raises(FactValidationError):
        make(status=s)


def test_time_accepts_date_and_aware_datetime():
    assert make(time=date(2026, 1, 31)).time == date(2026, 1, 31)
    aware = datetime(2026, 1, 31, 12, 0, tzinfo=EAT)
    assert make(time=aware).time == aware


def test_time_rejects_naive_datetime_and_other_types():
    with pytest.raises(FactValidationError, match="naive"):
        make(time=datetime(2026, 1, 31, 12, 0))
    for bad in ("2026-01-31", 20260131, None):
        with pytest.raises(FactValidationError):
            make(time=bad)


def test_provenance_validation():
    assert make(provenance="one").provenance == ("one",)
    assert make(provenance=()).provenance == ()
    with pytest.raises(FactValidationError):
        make(provenance=("ok", ""))
    with pytest.raises(FactValidationError):
        make(provenance=5)
    with pytest.raises(FactValidationError):
        make(provenance=(1, 2))


def test_usable_flag():
    assert make(status=FactStatus.GIVEN).usable
    assert make(status=FactStatus.RAW).usable
    assert make(status=FactStatus.VALIDATED).usable
    assert not make(status=FactStatus.REJECTED).usable
    assert not make(status=FactStatus.SUPERSEDED).usable


def test_time_as_utc_datetime_orders_mixed_types():
    d = time_as_utc_datetime(date(2026, 1, 31))
    assert d == datetime(2026, 1, 31, tzinfo=timezone.utc)
    # 03:00 EAT on the 31st is 00:00 UTC -> same instant as the date reading
    assert time_as_utc_datetime(datetime(2026, 1, 31, 3, 0, tzinfo=EAT)) == d


# --- serialization -------------------------------------------------------

@pytest.mark.parametrize("when", [
    date(2026, 1, 31),
    datetime(2026, 1, 31, 12, 30, 15, 123456, tzinfo=timezone.utc),
    datetime(2026, 1, 31, 12, 30, tzinfo=EAT),
])
def test_dict_and_json_round_trip_exact(when):
    f = make(time=when, provenance=("a", "b:c"), status=FactStatus.VALIDATED, confidence=0.123456789)
    assert Fact.from_dict(f.to_dict()) == f
    assert Fact.from_json(f.to_json()) == f
    back = Fact.from_json(f.to_json())
    assert type(back.time) is type(f.time)      # date stays date, datetime stays datetime
    assert back.time == f.time


def test_to_dict_is_json_safe_and_stable():
    f = make()
    d = f.to_dict()
    assert json.loads(json.dumps(d)) == d
    assert d["time"] == "2026-01-31" and d["time_kind"] == "date"
    assert d["status"] == "given" and d["provenance"] == ["span:0-6"]
    assert f.to_json() == f.to_json()


def test_from_dict_is_strict():
    d = make().to_dict()
    missing = dict(d); missing.pop("confidence")
    with pytest.raises(FactValidationError, match="missing"):
        Fact.from_dict(missing)
    with pytest.raises(FactValidationError, match="unknown"):
        Fact.from_dict({**d, "extra": 1})
    with pytest.raises(FactValidationError):
        Fact.from_dict({**d, "time_kind": "epoch"})
    with pytest.raises(FactValidationError):
        Fact.from_dict({**d, "time": "not-a-date"})
    with pytest.raises(FactValidationError):
        Fact.from_dict({**d, "confidence": 5})           # validation re-applies on load
    with pytest.raises(FactValidationError):
        Fact.from_dict({**d, "provenance": "abc"})
    with pytest.raises(FactValidationError):
        Fact.from_dict("nope")
    with pytest.raises(FactValidationError):
        Fact.from_json("{not json")


def test_naive_datetime_smuggled_through_dict_is_rejected():
    d = make().to_dict()
    d.update(time="2026-01-31T10:00:00", time_kind="datetime")
    with pytest.raises(FactValidationError, match="naive"):
        Fact.from_dict(d)


def test_facts_list_round_trip():
    fs = (make(), make(concept="TaxAmountKES", value=1.5, time=datetime(2026, 2, 1, tzinfo=EAT)))
    assert facts_from_json(facts_to_json(fs)) == fs
    with pytest.raises(FactValidationError):
        facts_from_json('{"a": 1}')


# --- Financial State integration ----------------------------------------

@pytest.fixture
def store():
    s = FinancialStateStore()
    s.create_entity("acme", "tenant-1")
    s.record_snapshot("acme", Period("FY2025", date(2025, 1, 1), date(2025, 12, 31)),
                      cash=1000.0, revenue=5000.0, payroll=2000.0, debt=300.0,
                      recorded_at=datetime(2026, 1, 5, 9, 0, tzinfo=timezone.utc))
    s.record_snapshot("acme", Period("FY2026", date(2026, 1, 1), date(2026, 12, 31)),
                      cash=1500.0, revenue=6000.0, payroll=2500.0, debt=200.0,
                      recorded_at=datetime(2027, 1, 5, 9, 0, tzinfo=timezone.utc))
    return s


def test_snapshot_emits_facts_matching_as_concepts(store):
    snap = store.current("acme")
    facts = snap.as_facts()
    assert {f.concept: f.value for f in facts} == snap.as_concepts()
    assert [f.concept for f in facts] == list(snap.as_concepts())     # deterministic order
    for f in facts:
        assert f.status is FactStatus.RAW
        assert f.time == date(2026, 12, 31) and type(f.time) is date    # same kind as Period
        assert f.source == "financial_state:acme"
        assert f.confidence == 1.0
        assert "snapshot:acme@v2" in f.provenance and "period:FY2026" in f.provenance
    alias = next(f for f in facts if f.concept == "GrossSalaryKES")
    assert "alias:PayrollKES" in alias.provenance
    assert not any("alias:" in p for f in facts if f.concept != "GrossSalaryKES" for p in f.provenance)


def test_provenance_carries_aware_recorded_at(store):
    f = store.current("acme").as_facts()[0]
    stamp = next(p for p in f.provenance if p.startswith("recorded_at:"))
    parsed = datetime.fromisoformat(stamp.split(":", 1)[1])
    assert parsed == datetime(2027, 1, 5, 9, 0, tzinfo=timezone.utc) and parsed.tzinfo is not None


def test_store_facts_current_and_as_of(store):
    cur = {f.concept: f.value for f in store.facts_current("acme")}
    assert cur["CashKES"] == 1500.0
    past = {f.concept: f.value for f in store.facts_as_of("acme", date(2025, 6, 1))}
    assert past["CashKES"] == 1000.0 and past["DebtKES"] == 300.0


def test_facts_round_trip_through_json(store):
    facts = store.facts_current("acme")
    assert facts_from_json(facts_to_json(facts)) == facts


def test_store_can_hold_facts(store):
    facts = store.facts_current("acme")
    p = Period("FY2027", date(2027, 1, 1), date(2027, 12, 31))
    snap = store.record_snapshot_from_facts("acme", p, facts)
    assert snap.version == 3 and snap.period == p
    assert (snap.cash, snap.revenue, snap.payroll, snap.debt) == (1500.0, 6000.0, 2500.0, 200.0)
    assert len(store.history("acme")) == 3            # additive, never overwrites


def test_store_hold_facts_is_strict(store):
    p = Period("FY2027", date(2027, 1, 1), date(2027, 12, 31))
    facts = list(store.facts_current("acme"))
    n = len(store.history("acme"))

    with pytest.raises(ValueError, match="missing"):
        store.record_snapshot_from_facts("acme", p, [f for f in facts if f.concept != "DebtKES"])
    with pytest.raises(ValueError, match="duplicate"):
        store.record_snapshot_from_facts("acme", p, facts + [next(f for f in facts if f.concept == "CashKES")])
    with pytest.raises(ValueError, match="cannot be held"):
        store.record_snapshot_from_facts("acme", p, facts + [make(concept="NetPayKES")])
    rejected = [f.replace(status=FactStatus.REJECTED) if f.concept == "CashKES" else f for f in facts]
    with pytest.raises(ValueError, match="unusable"):
        store.record_snapshot_from_facts("acme", p, rejected)
    bad_alias = [f.replace(value=1.0) if f.concept == "GrossSalaryKES" else f for f in facts]
    with pytest.raises(ValueError, match="disagrees"):
        store.record_snapshot_from_facts("acme", p, bad_alias)
    assert len(store.history("acme")) == n            # failed attempts recorded nothing


# --- V over Facts --------------------------------------------------------

def test_validate_facts_decays_confidence_and_sets_status(store):
    facts = store.facts_current("acme")                # time = 2026-12-31
    fresh = validate_facts(facts, as_of=date(2026, 12, 31))
    assert all(f.status is FactStatus.VALIDATED for f in fresh)
    assert all(f.confidence == pytest.approx(1.0) for f in fresh)

    aged = validate_facts(facts, as_of=date(2026, 12, 31) + timedelta(days=180))
    assert all(f.confidence == pytest.approx(0.5) for f in aged)        # one half-life
    assert all(f.status is FactStatus.RAW for f in facts)               # inputs untouched
    assert validate_facts(facts, as_of=date(2020, 1, 1))[0].confidence == pytest.approx(1.0)  # age clamped


def test_validate_facts_is_multiplicative_and_passes_terminal_facts_through():
    given = make(confidence=0.8, time=datetime(2026, 1, 1, 0, 0, tzinfo=timezone.utc))
    dead = make(status=FactStatus.REJECTED)
    out = validate_facts([given, dead], as_of=date(2026, 1, 1) + timedelta(days=180))
    assert out[0].confidence == pytest.approx(0.4)
    assert out[1] is dead


def test_validate_facts_weighs_source_quality_and_contradiction():
    day = date(2026, 1, 1)
    ledger = make(value=100.0, confidence=1.0, time=day, source="financial_state:acme")
    typed = make(value=80.0, confidence=1.0, time=day, source="user")
    other_day = make(value=5.0, confidence=1.0, time=day - timedelta(days=1), source="user")
    dead = make(value=1.0, time=day, source="old", status=FactStatus.REJECTED)

    a, b, c, _ = validate_facts([ledger, typed, other_day, dead], as_of=day)
    assert (a.confidence, b.confidence) == (pytest.approx(0.8), pytest.approx(0.8))     # neither side presumed right
    assert c.confidence > 0.99                                                          # another day: no contradiction

    rated = validate_facts([ledger, typed], as_of=day, source_quality={"financial_state": 1.0, "user": 0.5})
    assert [f.confidence for f in rated] == [pytest.approx(0.8), pytest.approx(0.4)]
    with pytest.raises(ValueError, match="between 0 and 1"):
        validate_facts([typed], as_of=day, source_quality={"user": 2.0})
