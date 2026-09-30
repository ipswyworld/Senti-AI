"""
Pilot metadata: concept-level type tags for a handful of real formulas, plus
two small demo-only formulas that fill an obvious gap (combining tax with
gross salary into a net figure). This is the "put the formulas in" work
described for the planner — done here for a small pilot set, not all 766.

Real, imported functions:
  - calculate_paye_ke, calculate_emi   (models/senti_ml/training/fee_engine.py)

New, demo-only functions (clearly marked): calc_net_pay, flat_rate_tax_estimate.
These exist to show OR-choice (two ways to estimate tax) and AND-composition
(net pay needs both gross salary and a tax figure at once). They are not
claims that this logic already exists elsewhere in the repo.
"""

import sys
from pathlib import Path
from typing import Dict

# fee_engine.py has no package __init__, so import it by path.
_FEE_ENGINE_DIR = Path(__file__).resolve().parents[2] / "training"
sys.path.insert(0, str(_FEE_ENGINE_DIR))
from fee_engine import calculate_paye_ke, calculate_emi  # noqa: E402

from .types import FormulaMeta, cost_from_confidence


def flat_rate_tax_estimate(gross_salary: float, rate: float = 0.25) -> float:
    """DEMO ONLY: a deliberately cruder alternative to calculate_paye_ke,
    used to show the planner preferring the higher-confidence formula."""
    return round(gross_salary * rate, 2)


def calc_net_pay(gross_salary: float, tax_amount: float) -> float:
    """DEMO ONLY: the small 'combiner' formula the pilot didn't find
    pre-existing in the registry — net pay = gross minus whatever tax
    figure the planner chose to derive."""
    return round(gross_salary - tax_amount, 2)


def build_pilot_metas() -> Dict[str, FormulaMeta]:
    metas = {
        "calculate_paye_ke": FormulaMeta(
            name="calculate_paye_ke",
            fn=calculate_paye_ke,
            inputs={"gross_salary": "GrossSalaryKES"},
            outputs={"_": "TaxAmountKES"},
            cost=cost_from_confidence(0.98),   # has a FEE verification wrapper + KRA band logic
            verified=True,
            jurisdiction="KE",
        ),
        "flat_rate_tax_estimate": FormulaMeta(
            name="flat_rate_tax_estimate",
            fn=flat_rate_tax_estimate,
            inputs={"gross_salary": "GrossSalaryKES"},
            outputs={"_": "TaxAmountKES"},
            cost=cost_from_confidence(0.55),   # crude flat-rate guess, no band logic
            verified=False,
            jurisdiction="KE",
        ),
        "calc_net_pay": FormulaMeta(
            name="calc_net_pay",
            fn=calc_net_pay,
            inputs={"gross_salary": "GrossSalaryKES", "tax_amount": "TaxAmountKES"},
            outputs={"_": "NetPayKES"},
            cost=cost_from_confidence(0.99),   # pure subtraction, effectively certain
            verified=False,
            jurisdiction="KE",
        ),
        "calculate_emi": FormulaMeta(
            name="calculate_emi",
            fn=calculate_emi,
            inputs={
                "principal": "LoanPrincipalKES",
                "annual_rate_pct": "AnnualRatePct",
                "months": "LoanTermMonths",
            },
            outputs={"_": "MonthlyEMIKES"},
            cost=cost_from_confidence(0.97),
            verified=True,
        ),
    }
    return metas
