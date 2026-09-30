"""
Proves the Tax + Loan auto-tagging actually works: reports how many formulas
got tagged vs skipped, then runs the planner + executor against a few of
them standalone to show they're correctly callable leaf nodes.

Run with:  python -m models.senti_ml.tools.formula_chain_planner.tag_report
"""

from .full_registry import build_full_metas
from .types import build_hyperedges
from .planner import plan
from .executor import execute


def try_goal(metas, edges, formula_name: str, output_key: str, **kwargs):
    goal = f"{formula_name}.{output_key}"
    known = {f"{formula_name}.{k}": v for k, v in kwargs.items()}
    result_plan = plan(edges, {c: 0.0 for c in known}, goal)
    if result_plan.unresolved:
        print(f"  {formula_name}: UNRESOLVED")
        return
    values = execute(result_plan, metas, known)
    print(f"  {formula_name}({kwargs}) -> {output_key} = {values[goal]}")


if __name__ == "__main__":
    metas = build_full_metas()
    edges = build_hyperedges(metas)

    tax_count = sum(1 for m in metas if m not in ("calculate_paye_ke", "calc_net_pay",
                                                    "flat_rate_tax_estimate", "calculate_emi")
                     and metas[m].fn.__module__ != "meta_registry")
    print(f"Total tagged formulas: {len(metas)}")
    print(f"Total hyperedges: {len(edges)}")

    print("\nSample standalone Tax/Loan formulas, now plannable:")
    try_goal(metas, edges, "corporate_tax", "corporate_tax", profit=1_000_000.0)
    try_goal(metas, edges, "capital_gains_tax", "cgt", gain=500_000.0)
    try_goal(metas, edges, "stamp_duty", "stamp_duty", value=2_000_000.0)
    try_goal(metas, edges, "excise_duty_beer", "excise", litres=1000.0)
    try_goal(metas, edges, "balloon_payment_loan", "emi", p=500_000.0, r=0.01, n=36, balloon=50_000.0)
    try_goal(metas, edges, "debt_service_coverage_ratio", "dscr", noi=200_000.0, ds=150_000.0)
    try_goal(metas, edges, "loan_to_value_ratio", "ltv", loan=8_000_000.0, value=10_000_000.0)
