"""
Runnable demo: proves the Financial State Engine works end-to-end, including
plugging its output straight into the existing Formula Chain Planner.

Story: a fake business ("Acme Traders") records its FY2025 financial state
(cash, revenue, payroll, debt), then a FY2026 update. We then:

  1. Retrieve the *current* (FY2026) state.
  2. Retrieve the FY2025 state specifically via as_of() — proving versioning
     and "trace backward through time" actually work, not just current-state
     snapshots.
  3. Export the current snapshot's fields as {concept: value} and feed them
     into formula_chain_planner.plan() to derive NetPayKES from the state's
     payroll figure (via the existing pilot formula chain:
     payroll -> GrossSalaryKES -> calculate_paye_ke -> TaxAmountKES
                                -> calc_net_pay -> NetPayKES),
     proving the Financial State object is a real source of "known facts"
     for the planner, not just a data structure that looks compatible.
  4. Run the SAME plan twice with the SAME snapshot — once treating it as
     fresh (as_of = the snapshot's own period end, age=0) and once as if
     asked six months later (one temporal half-life) — to prove the new V
     step (validation.py) actually changes the planner's reported
     confidence, rather than always injecting facts at unconditional trust.

Run with:  python -m models.senti_ml.reasoning_engine.financial_state.demo
"""

from datetime import date, timedelta
from math import exp

from .store import FinancialStateStore
from .types import Period
from .validation import as_known_costs, temporal_confidence, DEFAULT_HALF_LIFE_DAYS

# formula_chain_planner is untouched — only imported and used, as instructed.
from ...tools.formula_chain_planner.meta_registry import build_pilot_metas
from ...tools.formula_chain_planner.types import build_hyperedges
from ...tools.formula_chain_planner.planner import plan
from ...tools.formula_chain_planner.executor import execute


def run() -> None:
    store = FinancialStateStore()

    store.create_entity("acme-traders", tenant_id="tenant-demo", display_name="Acme Traders Ltd")
    print("Created entity 'acme-traders' under tenant 'tenant-demo'.")

    fy2025 = Period(label="FY2025", start=date(2025, 1, 1), end=date(2025, 12, 31))
    snap_2025 = store.record_snapshot(
        "acme-traders",
        period=fy2025,
        cash=500_000.0,
        revenue=200_000.0,
        payroll=80_000.0,
        debt=100_000.0,
    )
    print(f"\nRecorded snapshot v{snap_2025.version} for {fy2025.label}: "
          f"cash={snap_2025.cash}, revenue={snap_2025.revenue}, "
          f"payroll={snap_2025.payroll}, debt={snap_2025.debt}")

    fy2026 = Period(label="FY2026", start=date(2026, 1, 1), end=date(2026, 12, 31))
    snap_2026 = store.record_snapshot(
        "acme-traders",
        period=fy2026,
        cash=650_000.0,
        revenue=260_000.0,
        payroll=95_000.0,
        debt=90_000.0,
    )
    print(f"Recorded snapshot v{snap_2026.version} for {fy2026.label}: "
          f"cash={snap_2026.cash}, revenue={snap_2026.revenue}, "
          f"payroll={snap_2026.payroll}, debt={snap_2026.debt}")

    current = store.current("acme-traders")
    print(f"\ncurrent('acme-traders') -> v{current.version} ({current.period.label}), "
          f"revenue={current.revenue}")

    traced = store.as_of("acme-traders", date(2025, 6, 30))
    print(f"as_of('acme-traders', 2025-06-30) -> v{traced.version} ({traced.period.label}), "
          f"revenue={traced.revenue}")
    assert traced.version == snap_2025.version, "as_of() should trace back to the FY2025 snapshot"
    assert traced.revenue == 200_000.0
    print("  -> versioning / trace-backward confirmed: as_of() returned the FY2025 "
          "snapshot, not the current FY2026 one.")

    history = store.history("acme-traders")
    print(f"\nFull history for 'acme-traders': "
          f"{[(s.version, s.period.label) for s in history]}")

    # --- connect to the Formula Chain Planner, through the V step ----------
    known = current.as_concepts()
    print(f"\nCurrent state exported as planner 'known' facts: {known}")

    metas = build_pilot_metas()
    edges = build_hyperedges(metas)
    goal = "NetPayKES"

    def run_goal(as_of: date, label: str) -> None:
        confidence = temporal_confidence(current, as_of)
        known_costs = as_known_costs(current, as_of)
        result_plan = plan(edges, known_costs, goal)

        print(f"\n[{label}] as_of={as_of}  fact confidence={confidence:.4f}  "
              f"(cost={known_costs['PayrollKES'] + 0.0:.4f})")
        if result_plan.unresolved:
            print("  UNRESOLVED")
            return
        overall_confidence = exp(-result_plan.total_cost)
        print(f"  Plan total cost: {result_plan.total_cost:.4f}  "
              f"-> overall answer confidence: {overall_confidence:.4f}")
        for i, step in enumerate(result_plan.steps, 1):
            print(f"    {i}. {step.formula}({', '.join(step.tails)}) -> {step.head}"
                  f"   [cost={step.cost:.4f}]")
        values = execute(result_plan, metas, known)
        print(f"  Result: {goal} = {values[goal]}")

    # Fresh: asked on the day the current snapshot's period ends -> age=0,
    # confidence=1.0, cost=0.0 (same behavior as before this file existed).
    run_goal(current.period.end, "FRESH")

    # Stale: asked one temporal half-life later. Same snapshot, same
    # payroll figure, same formula chain -- but the V step now reports
    # meaningfully lower confidence, and the planner's total cost (and
    # therefore its reported overall answer confidence) reflects that. This
    # is the actual proof the M->D gap is closed: the SAME facts now
    # produce a DIFFERENT, honestly lower confidence purely because they've
    # gone stale, which was structurally impossible when every fact was
    # injected at a flat cost of 0.0.
    stale_date = current.period.end + timedelta(days=int(DEFAULT_HALF_LIFE_DAYS))
    run_goal(stale_date, "STALE (one half-life later)")


if __name__ == "__main__":
    run()
