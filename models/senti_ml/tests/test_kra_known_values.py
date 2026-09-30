"""
Known-value tests for the Kenyan tax formulas (queue F-2c, A-31, A-33).

Every expected number below is derived BY HAND from the statutory rule in the comment next to it; none
is copied from the engine's own output. Where the rule itself could not be confirmed offline against a
primary source (KRA / Finance Act text / Gazette notice) the test is named *_unverified_* and its comment
states the assumption. Those are listed for human review in the F-2c report.

Rules assumed (Income Tax Act as amended by the Finance Act 2023; monthly PAYE):
  bands: 24,000 @10%, next 8,333 @25% (to 32,333), to 500,000 @30%, to 800,000 @32.5%, above @35%
  personal relief KES 2,400/month.
Cumulative tax at each band ceiling (before relief):
  24,000  : 24,000 x 10%                     =   2,400.00
  32,333  : 2,400 + 8,333 x 25% (2,083.25)   =   4,483.25
  500,000 : 4,483.25 + 467,667 x 30% (140,300.10) = 144,783.35
  800,000 : 144,783.35 + 300,000 x 32.5% (97,500) = 242,283.35
  above   : 242,283.35 + (x - 800,000) x 35%

Run:  pytest models/senti_ml/tests/test_kra_known_values.py -v
"""
import importlib.util
import sys
from pathlib import Path

import pytest

REPO = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(REPO / "models" / "senti_ml" / "tools"))
from formulas import ke_tax_kra as kra  # noqa: E402


# ---------------- PAYE ----------------
@pytest.mark.parametrize("gross,gross_tax,net_tax", [
    (1_000, 100.00, 0.0),                     # 1,000 x 10% = 100; relief 2,400 exceeds it -> floor 0
    (24_000, 2_400.00, 0.0),                  # band-1 ceiling: 2,400 - 2,400 relief = 0
    (24_001, 2_400.25, 0.25),                 # 1 shilling into band 2: +1 x 25% = 0.25
    (32_333, 4_483.25, 2_083.25),             # band-2 ceiling: 2,400 + 8,333 x 25% = 4,483.25; - 2,400
    (32_334, 4_483.55, 2_083.55),             # +1 x 30%
    (50_000, 9_783.35, 7_383.35),             # 4,483.25 + 17,667 x 30% (5,300.10) = 9,783.35; - 2,400
    (100_000, 24_783.35, 22_383.35),          # 4,483.25 + 67,667 x 30% (20,300.10) = 24,783.35
    (500_000, 144_783.35, 142_383.35),        # band-3 ceiling (see module docstring)
    (500_001, 144_783.675, 142_383.675),      # +1 x 32.5% = 0.325 (engine rounds breakdown, not the total)
    (800_000, 242_283.35, 239_883.35),        # band-4 ceiling
    (800_001, 242_283.70, 239_883.70),        # +1 x 35%
    (2_000_000, 662_283.35, 659_883.35),      # 242,283.35 + 1,200,000 x 35% (420,000)
])
def test_paye_band_boundaries(gross, gross_tax, net_tax):
    r = kra.paye_kenya_2024(gross)
    assert r["gross_tax"] == pytest.approx(gross_tax, abs=0.01)
    assert r["net_tax"] == pytest.approx(net_tax, abs=0.01)
    assert r["personal_relief"] == 2400


def test_paye_zero_income_is_zero_tax():
    r = kra.paye_kenya_2024(0)
    assert r["net_tax"] == 0 and r["gross_tax"] == 0 and r["effective_rate_pct"] == 0


def test_paye_net_salary_identity():
    r = kra.paye_kenya_2024(100_000)
    assert r["net_salary"] == pytest.approx(100_000 - 22_383.35, abs=0.01)


def test_paye_is_tax_on_the_input_not_on_gross_minus_deductions_unverified():
    # UNVERIFIED: since the Tax Laws (Amendment) Act 2024 (assumed effective Dec 2024) NSSF, SHIF and the
    # Housing Levy are believed deductible when computing taxable pay. paye_kenya_2024 (and the Rust
    # paye_kenya, which is fed GROSS pay) applies the bands to whatever it is given and subtracts none of
    # them. Pinned as current behaviour, NOT asserted as the statutory rule; needs a tax-reviewer check.
    a = kra.paye_kenya_2024(100_000)["net_tax"]
    assert a == pytest.approx(22_383.35, abs=0.01)


# ---------------- Turnover tax ----------------
def test_tot_inside_window():
    # 12,000,000 x 3% = 360,000 a year; / 12 = 30,000 a month
    r = kra.turnover_tax_kenya(12_000_000)
    assert r["applicable"] and r["annual_tax"] == 360_000 and r["monthly_tax"] == 30_000


def test_tot_window_edges_unverified_inclusive_bounds():
    # UNVERIFIED: the Finance Act 2023 window is KES 1M to 25M annual gross turnover. Whether EXACTLY
    # 1,000,000 is in or out ("exceeds" vs "at least") could not be confirmed offline; the engine treats both
    # 1,000,000 and 25,000,000 as liable. Interior values and clearly-outside values are asserted below.
    assert kra.turnover_tax_kenya(1_000_000)["annual_tax"] == 30_000       # 1,000,000 x 3%
    assert kra.turnover_tax_kenya(25_000_000)["annual_tax"] == 750_000     # 25,000,000 x 3%


@pytest.mark.parametrize("revenue", [0.0, 500_000, 999_999.99])
def test_tot_below_window_not_applicable(revenue):
    # KES 500k-1M was liable before the Finance Act 2023 raised the lower threshold to KES 1M.
    r = kra.turnover_tax_kenya(revenue)
    assert r["applicable"] is False and r["tax"] == 0


def test_tot_above_window_not_applicable():
    assert kra.turnover_tax_kenya(25_000_001)["applicable"] is False      # corporate/income tax regime


def test_tot_rate_3pct_unverified_effective_date():
    # UNVERIFIED: 3% is the rate from the Finance Act 2023 (believed to have restored 3% from 1% on 1 July
    # 2023). Confirm the rate in force for the period being computed. Arithmetic: 2,000,000 x 3% = 60,000.
    assert kra.turnover_tax_kenya(2_000_000)["annual_tax"] == 60_000


# ---------------- VAT ----------------
def test_vat_inclusive_default():
    # 1,160 incl. 16% VAT: net = 1,160 / 1.16 = 1,000; VAT = 160.
    r = kra.vat_kenya(1_160)
    assert r["revenue_excl_vat"] == 1_000 and r["vat_collected"] == 160


def test_vat_exclusive_mode_matches_rust_engine_convention():
    # Rust vat_kenya: vat = amount x 16% = 1,000 x 0.16 = 160; total = 1,160.
    r = kra.vat_kenya(1_000, vat_inclusive=False)
    assert r["vat_collected"] == 160 and r["gross_revenue"] == 1_160 and r["revenue_excl_vat"] == 1_000


def test_vat_inclusive_and_exclusive_are_inverse():
    excl = kra.vat_kenya(50_000, vat_inclusive=False)          # 50,000 x 16% = 8,000 -> 58,000
    back = kra.vat_kenya(excl["gross_revenue"])
    assert excl["vat_collected"] == 8_000 and excl["gross_revenue"] == 58_000
    assert back["revenue_excl_vat"] == 50_000 and back["vat_collected"] == 8_000


def test_vat_registration_threshold_unverified_boundary():
    # UNVERIFIED: VAT Act 2013 s.34 threshold is KES 5,000,000 of taxable supplies in 12 months; whether
    # exactly 5,000,000 registers ("or more" vs "exceeds") was not confirmed, and the engine annualises a
    # VAT-INCLUSIVE monthly figure x 12 (the statute measures supplies excluding VAT). Interior values only.
    assert kra.vat_kenya(500_000)["registration_required"] is True     # x12 = 6,000,000 > 5,000,000
    assert kra.vat_kenya(100_000)["registration_required"] is False    # x12 = 1,200,000


# ---------------- SHIF (2.75%, KES 300 monthly minimum) ----------------
@pytest.mark.parametrize("gross,expected", [
    (1_000, 300.0),        # 27.50 < 300 -> floor
    (10_000, 300.0),       # 275.00 < 300 -> floor
    (10_909, 300.0),       # 299.9975 -> floor is 300
    (20_000, 550.0),       # 20,000 x 2.75%
    (50_000, 1_375.0),     # 50,000 x 2.75%
    (250_000, 6_875.0),    # 250,000 x 2.75%
])
def test_shif_known_values(gross, expected):
    assert kra.calc_shif_deduction(gross)["shif_deduction"] == pytest.approx(expected, abs=0.005)


# ---------------- Affordable Housing Levy (1.5% employee + 1.5% employer) ----------------
def test_housing_levy_known_values():
    r = kra.calc_housing_levy(50_000)     # 50,000 x 1.5% = 750 each side
    assert r["employee_deduction"] == 750 and r["employer_contribution"] == 750 and r["total_levy_remitted"] == 1_500


# ---------------- NSSF (Year-2 schedule: 6% of up to 7,000 / 36,000) ----------------
@pytest.mark.parametrize("gross,expected", [
    (3_000, 180.0),        # 3,000 x 6%
    (7_000, 420.0),        # tier 1: 7,000 x 6%
    (18_000, 1_080.0),     # 420 + 11,000 x 6% (660)
    (36_000, 2_160.0),     # 420 + 29,000 x 6% (1,740)
    (100_000, 2_160.0),    # capped at the upper earnings limit
])
def test_nssf_year2_known_values(gross, expected):
    assert kra.calc_nssf_tier_1_and_2(gross)["total_employee_deduction"] == pytest.approx(expected, abs=0.005)


def test_nssf_limits_currency_unverified():
    # UNVERIFIED (queue A-35): 7,000 / 36,000 is the Feb-2024 phase. The NSSF Act 2013 steps the limits up each
    # February (recalled, not verified: 8,000 / 72,000 from Feb 2025 and higher again from Feb 2026). If those are
    # in force for the pay period, the engine under-deducts above 36,000. Check the current Gazette notice.
    assert kra.calc_nssf_tier_1_and_2(72_000)["total_employee_deduction"] == pytest.approx(2_160.0, abs=0.005)


# ---------------- the six "verify against KRA" registry formulas (FORMULA_INVENTORY_AND_FIXES.md) ----------------
# gift_tax, inheritance_tax, property_tax, luxury_tax, carbon_tax, turnover_tax_incentive.
# UNVERIFIED and NOT asserted as statute: I believe Kenya has no standalone national gift tax, inheritance/estate
# duty (Estate Duty Act repealed, 1981), luxury tax, carbon tax or "turnover tax incentive", and that property
# rates are set per county under the Rating Act. These are generic `base x rate` lambdas with invented default
# rates (10%, 5%, 1%, 15%, 20 per tonne, 10%), so a caller must not present their output as a KRA figure. The tests
# pin only that they are pure arithmetic with an overridable rate, so nobody mistakes them for a statutory engine.
SIX_FLAGGED = [
    ("gift_tax", "gift_tax", 1_000_000, 0.10, 100_000),           # 1,000,000 x 10%
    ("inheritance_tax", "inheritance_tax", 1_000_000, 0.05, 50_000),
    ("property_tax", "property_tax", 1_000_000, 0.01, 10_000),
    ("luxury_tax", "luxury_tax", 1_000_000, 0.15, 150_000),
    ("carbon_tax", "carbon_tax", 10, 20.0, 200.0),                # 10 t x 20 per tonne
    ("turnover_tax_incentive", "incentive", 100_000, 0.10, 10_000),
]


@pytest.fixture(scope="module", params=["tools_copy", "root_copy"])
def registry(request):
    path = {"tools_copy": REPO / "models" / "senti_ml" / "tools" / "formulas" / "formula_registry.py",
            "root_copy": REPO / "formula_registry.py"}[request.param]
    spec = importlib.util.spec_from_file_location(f"_kra_reg_{request.param}", path)
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod.CombinedFormulaRegistry()


@pytest.mark.parametrize("name,key,base,default_rate,expected", SIX_FLAGGED)
def test_six_flagged_are_generic_rate_arithmetic_unverified(registry, name, key, base, default_rate, expected):
    f = registry.formulas[name]
    assert f(base)[key] == pytest.approx(expected)
    assert f(base, default_rate * 2)[key] == pytest.approx(expected * 2)   # rate is a caller override, not a statute


# ---------------- cross-engine drift (no cargo: reads the rules JSON the Rust engine loads) ----------------
def test_python_and_rust_rules_json_agree_on_paye_vat_tot():
    spec = importlib.util.spec_from_file_location("_kra_drift", REPO / "tests" / "regression" / "kra_cross_engine_check.py")
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    assert mod.check_paye() + mod.check_vat() + mod.check_tot() == []
