"""Baseline tests pinning the Formula Chain Planner's existing behaviour.

These exist so that adapters built on top of the planner (reasoning_engine.
decision.decide, which returns Answer | Refused) can be shown NOT to have
changed it: plan() still returns a Plan (never an Answer/Refused), and
unresolved goals still come back as Plan(unresolved=True).
"""
import math

import pytest

from models.senti_ml.tools.formula_chain_planner import (
    Plan, PlanExecutionError, backward_prune, build_hyperedges, cost_from_confidence, execute, plan,
)
from models.senti_ml.tools.formula_chain_planner.types import HyperEdge
from models.senti_ml.tools.formula_chain_planner.auto_tag import EXCLUDED_FORMULAS
from models.senti_ml.tools.formula_chain_planner.full_registry import build_full_metas
from models.senti_ml.tools.formula_chain_planner.meta_registry import build_pilot_metas, calculate_paye_ke


@pytest.fixture(scope="module")
def pilot():
    return build_pilot_metas()


def test_net_pay_plan_and_execution(pilot):
    edges = build_hyperedges(pilot)
    p = plan(edges, {"GrossSalaryKES": 0.0}, "NetPayKES")
    assert isinstance(p, Plan) and not p.unresolved
    assert [s.formula for s in p.steps] == ["calculate_paye_ke", "calc_net_pay"]   # OR-choice: verified formula wins
    values = execute(p, pilot, {"GrossSalaryKES": 100000.0})
    assert values["NetPayKES"] == pytest.approx(round(100000.0 - calculate_paye_ke(100000.0), 2))


def test_total_cost_counts_shared_fact_once(pilot):
    edges = build_hyperedges(pilot)
    p = plan(edges, {"GrossSalaryKES": 0.25}, "NetPayKES")
    expected = 0.25 + cost_from_confidence(0.98) + cost_from_confidence(0.99)
    assert p.total_cost == pytest.approx(expected)


def test_unresolved_goal_is_a_plan_not_a_result_type(pilot):
    p = plan(build_hyperedges(pilot), {"GrossSalaryKES": 0.0}, "SomethingNoFormulaProduces")
    assert isinstance(p, Plan) and p.unresolved and p.steps == [] and math.isinf(p.total_cost)
    with pytest.raises(PlanExecutionError):
        execute(p, pilot, {})


def test_backward_prune_keeps_only_relevant_edges(pilot):
    edges = build_hyperedges(pilot)
    assert {e.formula for e in backward_prune(edges, "MonthlyEMIKES")} == {"calculate_emi"}
    assert {e.formula for e in backward_prune(edges, "NetPayKES")} == {
        "calc_net_pay", "calculate_paye_ke", "flat_rate_tax_estimate"}


def test_full_registry_has_45_plannable_formulas_and_no_gated_ones():
    # 51 before A-56 unregistered six unverified generic tax formulas (gift_tax, inheritance_tax, property_tax,
    # luxury_tax, carbon_tax, turnover_tax_incentive); none of them may come back unverified.
    metas = build_full_metas()          # the default: PLANNED_CATEGORIES (Tax, Loan)
    assert len(metas) == 45
    assert not {"gift_tax", "inheritance_tax", "property_tax", "luxury_tax", "carbon_tax",
                "turnover_tax_incentive"} & set(metas)
    assert not EXCLUDED_FORMULAS & set(metas)
    assert EXCLUDED_FORMULAS == {"vat_input_deduction", "extra_payment_calculator", "prepayment_penalty"}


def test_every_category_can_be_tagged_without_displacing_audited_formulas():
    # R-2b: any category can be tagged; it goes live once its concepts are authored (PLANNED_CATEGORIES).
    from models.senti_ml.tools.formula_chain_planner.full_registry import tag_all_categories
    audited = build_full_metas()
    metas = tag_all_categories()
    assert len(metas) > len(audited)
    assert not EXCLUDED_FORMULAS & set(metas)
    # Pilot and audited formulas keep their (higher-confidence) meta; a later category never replaces one.
    for name, meta in audited.items():
        assert metas[name].cost == meta.cost, name
    # Newly tagged formulas use formula-scoped concepts, so they cannot be chained into another formula's input.
    for name, meta in metas.items():
        if name not in audited and not meta.verified:
            assert all(c.startswith(name + ".") for c in meta.inputs.values()), name


def test_planner_package_does_not_depend_on_the_reasoning_engine():
    import sys
    import models.senti_ml.tools.formula_chain_planner.planner  # noqa: F401
    src = open(sys.modules["models.senti_ml.tools.formula_chain_planner.planner"].__file__, encoding="utf-8").read()
    assert "reasoning_engine" not in src


def _edge(name, tails, head, cost):
    return HyperEdge(formula=name, tails=frozenset(tails), head=head, cost=cost, output_key="_")


def test_formula_reusing_what_the_plan_already_needs_wins():
    # B is needed anyway. Making C from B adds 1.0 to the plan; making it from A alone adds 5.0. Counting B once per
    # use, the search sees 10 + 1 = 11 against 5 and picks the dearer one.
    edges = [_edge("make_b", ["A"], "B", 10.0), _edge("c_from_b", ["B"], "C", 1.0),
             _edge("c_from_a", ["A"], "C", 5.0), _edge("goal", ["B", "C"], "G", 1.0)]
    p = plan(edges, {"A": 0.0}, "G")
    assert [s.formula for s in p.steps] == ["make_b", "c_from_b", "goal"]
    assert p.total_cost == pytest.approx(12.0)


def test_swaps_never_make_a_plan_circular():
    edges = [_edge("b", ["A"], "B", 1.0), _edge("c", ["B"], "C", 1.0), _edge("b_from_c", ["C"], "B", 0.0),
             _edge("goal", ["B", "C"], "G", 1.0)]
    p = plan(edges, {"A": 0.0}, "G")
    assert [s.formula for s in p.steps] == ["b", "c", "goal"]
