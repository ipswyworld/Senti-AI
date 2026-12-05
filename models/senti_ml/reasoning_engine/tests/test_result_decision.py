"""R-8: Answer | Refused result type and the decision-layer adapter over the planner."""
import dataclasses
import itertools
import math
from datetime import date, datetime, timedelta, timezone

import pytest

from models.senti_ml.reasoning_engine.decision import DEFAULT_MIN_CONFIDENCE, decide, select_facts
from models.senti_ml.reasoning_engine.facts import Fact, FactStatus
from models.senti_ml.reasoning_engine.result import Answer, Refused, RefusalCode, is_answer
from models.senti_ml.tools.formula_chain_planner.full_registry import build_full_metas
from models.senti_ml.tools.formula_chain_planner.meta_registry import build_pilot_metas, calculate_paye_ke, calculate_emi
from models.senti_ml.tools.formula_chain_planner.types import FormulaMeta, cost_from_confidence

T0 = date(2026, 6, 30)


def fact(concept, value, confidence=1.0, status=FactStatus.GIVEN, source="user_query", time=T0):
    return Fact(value=value, concept=concept, time=time, source=source,
                provenance=("test",), confidence=confidence, status=status)


@pytest.fixture(scope="module")
def full():
    return build_full_metas()


@pytest.fixture(scope="module")
def pilot():
    return build_pilot_metas()


# --- the result type itself ------------------------------------------------

def test_answer_and_refused_are_distinct_immutable_types():
    a = Answer(12.5, 0.8)
    r = Refused("nope", RefusalCode.NO_PLAN)
    assert is_answer(a) and not is_answer(r)
    assert not hasattr(r, "value") and not hasattr(r, "confidence")
    assert not hasattr(a, "code") and not hasattr(a, "reason")
    with pytest.raises(dataclasses.FrozenInstanceError):
        a.value = 1.0
    with pytest.raises(dataclasses.FrozenInstanceError):
        r.code = RefusalCode.HARD_GATED
    assert a == Answer(12.5, 0.8) and a != Answer(12.5, 0.7)


@pytest.mark.parametrize("value, conf", [(float("nan"), 0.5), (float("inf"), 0.5), (True, 0.5), ("1", 0.5),
                                          (1.0, -0.1), (1.0, 1.1), (1.0, float("nan")), (1.0, True)])
def test_answer_validation(value, conf):
    with pytest.raises(ValueError):
        Answer(value, conf)


def test_refused_validation_and_coercion():
    assert Refused("x", "no_plan").code is RefusalCode.NO_PLAN
    for bad in [dict(reason="", code=RefusalCode.NO_PLAN), dict(reason="x", code="bogus"), dict(reason=None, code="no_plan")]:
        with pytest.raises(ValueError):
            Refused(**bad)


def test_result_to_dict():
    assert Answer(1.0, 0.9, "G", ("f",)).to_dict() == {"type": "answer", "value": 1.0, "confidence": 0.9,
                                                       "goal": "G", "formulas": ["f"]}
    assert Refused("why", RefusalCode.MISSING_INPUTS, ("A",)).to_dict() == {
        "type": "refused", "reason": "why", "code": "missing_inputs", "details": ["A"]}


# --- Answer path ------------------------------------------------------------

def test_answer_net_pay_value_and_confidence(pilot):
    got = decide("NetPayKES", [fact("GrossSalaryKES", 100000.0)], pilot)
    assert isinstance(got, Answer)
    tax = calculate_paye_ke(100000.0)
    assert got.value == pytest.approx(round(100000.0 - tax, 2))
    # gamma = 0.98 (paye) * 0.99 (net pay); the given fact has confidence 1.0
    assert got.confidence == pytest.approx(0.98 * 0.99)
    assert got.goal == "NetPayKES"
    assert got.formulas == ("calculate_paye_ke", "calc_net_pay")     # OR-choice picked the verified formula


def test_fact_confidence_flows_into_answer_confidence(pilot):
    got = decide("NetPayKES", [fact("GrossSalaryKES", 100000.0, confidence=0.9)], pilot)
    assert isinstance(got, Answer)
    assert got.confidence == pytest.approx(0.9 * 0.98 * 0.99)         # shared fact counted once, not twice


def test_emi_from_full_registry(full):
    facts = [fact("LoanPrincipalKES", 500000.0), fact("AnnualRatePct", 14.0), fact("LoanTermMonths", 36)]
    got = decide("MonthlyEMIKES", facts, full)
    assert isinstance(got, Answer)
    assert got.value == pytest.approx(calculate_emi(500000.0, 14.0, 36))
    assert got.formulas == ("calculate_emi",)
    assert got.confidence == pytest.approx(0.97)


def test_default_metas_are_the_full_registry():
    got = decide("gaming_tax.gaming_tax", [fact("gaming_tax.winnings", 1000.0)])
    assert isinstance(got, Answer) and got.value == pytest.approx(200.0)
    assert got.confidence == pytest.approx(0.60)                       # VERIFY_AGAINST_SOURCE tier


def test_goal_stated_directly_as_fact_is_returned_at_its_own_confidence(pilot):
    got = decide("NetPayKES", [fact("NetPayKES", 70000.0, confidence=0.8)], pilot)
    assert isinstance(got, Answer)
    assert (got.value, got.goal, got.formulas) == (70000.0, "NetPayKES", ())
    assert got.confidence == pytest.approx(0.8)


# --- Refused: low confidence ------------------------------------------------

def test_low_confidence_is_refused_and_withholds_value(pilot):
    got = decide("NetPayKES", [fact("GrossSalaryKES", 100000.0, confidence=0.5)], pilot)
    assert isinstance(got, Refused) and got.code is RefusalCode.LOW_CONFIDENCE
    assert "0.485" in got.reason
    assert not hasattr(got, "value")


def test_min_confidence_is_tunable_and_boundary_inclusive(pilot):
    facts = [fact("GrossSalaryKES", 100000.0, confidence=0.5)]
    assert isinstance(decide("NetPayKES", facts, pilot, min_confidence=0.4), Answer)
    assert decide("NetPayKES", facts, pilot, min_confidence=0.9).code is RefusalCode.LOW_CONFIDENCE
    # exactly at the threshold (goal stated directly, gamma == 0.5): accepted
    assert isinstance(decide("NetPayKES", [fact("NetPayKES", 1.0, confidence=0.5)], pilot), Answer)
    assert DEFAULT_MIN_CONFIDENCE == 0.5
    for bad in (-0.1, 1.5, True, "0.5"):
        with pytest.raises(ValueError):
            decide("NetPayKES", [], pilot, min_confidence=bad)


def test_low_confidence_formula_tier_triggers_refusal(full):
    # biweekly_loan_payment is NAME_OVERPROMISES (0.50): exactly at the floor with a perfect fact...
    assert isinstance(decide("biweekly_loan_payment.biweekly", [fact("biweekly_loan_payment.emi", 1000.0)], full), Answer)
    # ...and below it once the input fact is anything less than perfect.
    got = decide("biweekly_loan_payment.biweekly", [fact("biweekly_loan_payment.emi", 1000.0, 0.9)], full)
    assert got.code is RefusalCode.LOW_CONFIDENCE


# --- Refused: no plan / missing inputs -------------------------------------

def test_no_plan_for_unknown_goal(pilot, full):
    for metas in (pilot, full):
        got = decide("SomethingNoFormulaProduces", [fact("GrossSalaryKES", 1.0)], metas)
        assert isinstance(got, Refused) and got.code is RefusalCode.NO_PLAN
    assert decide("", [], pilot).code is RefusalCode.NO_PLAN
    assert decide(None, [], pilot).code is RefusalCode.NO_PLAN


def test_missing_inputs_lists_what_is_absent(pilot):
    got = decide("NetPayKES", [], pilot)
    assert got.code is RefusalCode.MISSING_INPUTS and got.details == ("GrossSalaryKES",)
    got = decide("MonthlyEMIKES", [fact("AnnualRatePct", 14.0)], pilot)
    assert got.code is RefusalCode.MISSING_INPUTS
    assert got.details == ("LoanPrincipalKES", "LoanTermMonths")       # sorted, and excludes the supplied rate
    assert "LoanPrincipalKES" in got.reason


def test_unusable_facts_are_ignored_so_inputs_go_missing(pilot):
    for status in (FactStatus.REJECTED, FactStatus.SUPERSEDED):
        got = decide("NetPayKES", [fact("GrossSalaryKES", 100000.0, status=status)], pilot)
        assert got.code is RefusalCode.MISSING_INPUTS


def test_cycle_only_goal_is_no_plan_not_missing():
    metas = {
        "a2b": FormulaMeta("a2b", lambda a: a, {"a": "A"}, {"_": "B"}, cost=0.1),
        "b2a": FormulaMeta("b2a", lambda b: b, {"b": "B"}, {"_": "A"}, cost=0.1),
    }
    got = decide("B", [], metas)
    assert got.code is RefusalCode.NO_PLAN
    assert isinstance(decide("B", [fact("A", 3.0)], metas), Answer)     # entering the cycle works


# --- Refused: hard gates ----------------------------------------------------

@pytest.mark.parametrize("goal", [
    "vat_input_deduction.deductible", "extra_payment_calculator.new_term", "prepayment_penalty.penalty",
    "vat_input_deduction", "prepayment_penalty",
])
def test_hard_gated_formulas_refuse_even_with_all_inputs(full, goal):
    got = decide(goal, [fact("vat_input_deduction.purchase_vat", 100.0), fact("prepayment_penalty.remaining", 1.0)], full)
    assert isinstance(got, Refused) and got.code is RefusalCode.HARD_GATED
    assert goal.split(".")[0] in got.details


def test_gated_formulas_are_absent_from_the_planner_registry(full):
    assert not {"vat_input_deduction", "extra_payment_calculator", "prepayment_penalty"} & set(full)


def test_handbuilt_gated_meta_is_never_executed():
    def boom(x):
        raise AssertionError("gated formula was executed")
    metas = {"vat_input_deduction": FormulaMeta("vat_input_deduction", boom, {"x": "In"}, {"_": "Ded"}, cost=0.0)}
    got = decide("Ded", [fact("In", 1.0)], metas)
    assert got.code is RefusalCode.HARD_GATED and got.details == ("vat_input_deduction",)


def test_gated_meta_is_bypassed_when_a_legitimate_route_exists():
    metas = {
        "prepayment_penalty": FormulaMeta("prepayment_penalty", lambda x: 999.0, {"x": "In"}, {"_": "Out"}, cost=0.0),
        "honest": FormulaMeta("honest", lambda x: x * 2, {"x": "In"}, {"_": "Out"}, cost=cost_from_confidence(0.9)),
    }
    got = decide("Out", [fact("In", 5.0)], metas)
    assert isinstance(got, Answer) and got.value == 10.0 and got.formulas == ("honest",)


# --- Refused: execution errors ----------------------------------------------

@pytest.mark.parametrize("fn", [lambda x: 1 / 0, lambda x: "abc", lambda x: float("nan"), lambda x: {"error": "bad"}, lambda x: None])
def test_execution_failures_are_refused_not_raised(fn):
    metas = {"f": FormulaMeta("f", fn, {"x": "In"}, {"_": "Out"}, cost=0.0)}
    got = decide("Out", [fact("In", 1.0)], metas)
    assert isinstance(got, Refused) and got.code is RefusalCode.EXECUTION_ERROR


# --- determinism and fact selection -----------------------------------------

def test_decide_is_deterministic_and_independent_of_fact_order(pilot):
    facts = [
        fact("GrossSalaryKES", 100000.0, 0.9, source="b"),
        fact("GrossSalaryKES", 90000.0, 0.9, source="a"),
        fact("GrossSalaryKES", 80000.0, 0.7, source="c"),
        fact("CashKES", 5.0),
    ]
    results = {decide("NetPayKES", list(p), pilot) for p in itertools.permutations(facts)}
    assert len(results) == 1
    only = results.pop()
    assert only.value == pytest.approx(round(90000.0 - calculate_paye_ke(90000.0), 2))   # 0.9 tie -> source "a"


def test_select_facts_prefers_confidence_then_recency_then_source():
    hi = fact("X", 1.0, 0.9, time=T0)
    lo = fact("X", 2.0, 0.5, time=T0 + timedelta(days=30))
    assert select_facts([lo, hi])["X"] is hi
    old = fact("X", 3.0, 0.9, time=T0 - timedelta(days=1))
    assert select_facts([old, hi])["X"] is hi
    # a date and an aware datetime at the same instant are comparable
    same_instant = fact("X", 4.0, 0.9, time=datetime(2026, 6, 30, tzinfo=timezone.utc), source="zzz")
    assert select_facts([same_instant, hi])["X"] is hi                 # source "user_query" < "zzz"


def test_decide_does_not_mutate_inputs(pilot):
    facts = [fact("GrossSalaryKES", 100000.0)]
    before = list(facts)
    decide("NetPayKES", facts, pilot)
    assert facts == before


def test_confidence_matches_exp_of_negative_plan_cost(pilot):
    got = decide("NetPayKES", [fact("GrossSalaryKES", 50000.0, 0.8)], pilot)
    expected = math.exp(-(cost_from_confidence(0.8) + cost_from_confidence(0.98) + cost_from_confidence(0.99)))
    assert got.confidence == pytest.approx(expected)
