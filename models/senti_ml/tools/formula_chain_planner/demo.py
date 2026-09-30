"""
Runnable demo: "What is my net pay in Kenya from a gross salary of 100,000,
and what's the EMI on a 500,000 loan at 14% for 36 months?"

Shows:
  - AND-composition: calc_net_pay needs GrossSalaryKES and TaxAmountKES at once.
  - OR-choice: two formulas can produce TaxAmountKES; the planner picks the
    cheaper (higher-confidence) one, calculate_paye_ke, over the crude
    flat_rate_tax_estimate.
  - Backward pruning: querying MonthlyEMIKES never touches the tax formulas.

Run with:  python -m models.senti_ml.tools.formula_chain_planner.demo
"""

from .meta_registry import build_pilot_metas
from .types import build_hyperedges
from .planner import plan
from .executor import execute


def run(goal: str, known_values: dict):
    metas = build_pilot_metas()
    edges = build_hyperedges(metas)
    known_costs = {concept: 0.0 for concept in known_values}

    result_plan = plan(edges, known_costs, goal)

    print(f"\nGoal: {goal}")
    if result_plan.unresolved:
        print("  UNRESOLVED — no formula chain connects the known inputs to this goal.")
        return

    print(f"  Total cost: {result_plan.total_cost:.4f}")
    print("  Plan:")
    for i, step in enumerate(result_plan.steps, 1):
        print(f"    {i}. {step.formula}({', '.join(step.tails)}) -> {step.head}"
              f"   [cost={step.cost:.4f}]")

    values = execute(result_plan, metas, known_values)
    print(f"  Result: {goal} = {values[goal]}")


if __name__ == "__main__":
    run("NetPayKES", {"GrossSalaryKES": 100000.0})
    run("MonthlyEMIKES", {
        "LoanPrincipalKES": 500000.0,
        "AnnualRatePct": 14.0,
        "LoanTermMonths": 36,
    })
    run("SomethingNoFormulaProduces", {"GrossSalaryKES": 100000.0})
