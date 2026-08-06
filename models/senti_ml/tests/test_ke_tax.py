"""
KRA calculator property tests — AUDIT REMEDIATION (audit Parts J2 / L4).

Pins the Kenyan statutory calculators (PAYE, NSSF, SHIF, Housing Levy, VAT,
Turnover Tax) against known 2024/2025 figures and internal-consistency
invariants. Written after the audit found the math had near-zero automated
tests despite 353 registered calculators. Also locks in the three fixes made
this pass: VAT inclusive/exclusive consistency, SHIF 300 floor, ToT 1M
threshold.

Run:  pytest models/senti_ml/tests/test_ke_tax.py -v
"""
import sys
from pathlib import Path

import pytest

# Import the calculator package (tools/formulas) regardless of cwd.
TOOLS = Path(__file__).resolve().parents[1] / "tools"
sys.path.insert(0, str(TOOLS))
from formulas.financial_calculator import calculator  # noqa: E402

D = calculator.dispatch
paye = D["paye"]
nssf = D["nssf"]
shif = D["shif_deduction"]
housing = D["housing_levy"]
vat = D["vat_kenya"]
tot = D["turnover_tax_kenya"]


# ---- PAYE (Kenya 2024) known values on taxable pay ----
@pytest.mark.parametrize("gross,expected_net", [
    (24000, 0.0),        # relief cancels the 10% band
    (50000, 7383.35),
    (100000, 22383.35),
])
def test_paye_known_values(gross, expected_net):
    assert paye(gross)["net_tax"] == pytest.approx(expected_net, abs=0.5)


def test_paye_top_marginal_rate_is_35pct():
    a, b = paye(2_000_000)["gross_tax"], paye(2_000_001)["gross_tax"]
    assert (b - a) == pytest.approx(0.35, abs=0.01)


def test_paye_monotonic_and_nonnegative():
    xs = [0, 24000, 32333, 100000, 500000, 800000, 2_000_000]
    taxes = [paye(x)["net_tax"] for x in xs]
    assert all(t >= 0 for t in taxes)
    assert all(taxes[i] <= taxes[i + 1] + 1e-6 for i in range(len(taxes) - 1))


# ---- NSSF 2024 ----
@pytest.mark.parametrize("salary,expected", [(7000, 420.0), (36000, 2160.0), (100000, 2160.0)])
def test_nssf_tiers(salary, expected):
    assert nssf(salary)["total_employee_deduction"] == pytest.approx(expected, abs=0.01)


# ---- SHIF (fix: 2.75% with 300 floor) ----
def test_shif_rate_normal():
    assert shif(50000)["shif_deduction"] == pytest.approx(1375.0, abs=0.01)


def test_shif_minimum_floor():
    # FIX: low earners get the KES 300 statutory minimum, not 27.50.
    assert shif(1000)["shif_deduction"] == pytest.approx(300.0, abs=0.01)


# ---- Housing Levy ----
def test_housing_levy_employee():
    assert housing(50000)["employee_deduction"] == pytest.approx(750.0, abs=0.01)


# ---- VAT (fix: inclusive-consistent) ----
def test_vat_self_consistent():
    # FIX: gross - net == vat_collected. 1,160 incl -> VAT 160, net 1,000.
    r = vat(1160)
    assert r["revenue_excl_vat"] == pytest.approx(1000.0, abs=0.01)
    assert r["vat_collected"] == pytest.approx(160.0, abs=0.01)
    assert (r["gross_revenue"] - r["revenue_excl_vat"]) == pytest.approx(r["vat_collected"], abs=0.01)


# ---- Turnover Tax (fix: 1M threshold) ----
def test_tot_threshold_is_1m():
    assert tot(700000)["applicable"] is False          # below 1M -> not liable (FIX)
    assert tot(1_500_000)["applicable"] is True
    assert tot(1_500_000)["annual_tax"] == pytest.approx(45000.0, abs=0.01)  # 3%
