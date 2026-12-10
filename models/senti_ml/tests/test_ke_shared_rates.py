"""
Known-value tests for the Kenya rates moved into the shared rule packs (queue A-30).

Each expected number is worked by hand from the rate in the comment (the value the code held before A-30; every one
is listed as unverified in fee/jurisdictions/kenya/rules_*.json). The Rust side has the same known values in
fee/formulas/taxation/mod.rs (kenya_shared_rate_tests) and fee/jurisdictions/src/lib.rs.

Run:  pytest models/senti_ml/tests/test_ke_shared_rates.py -v
"""
import importlib.util
import sys
from datetime import date
from pathlib import Path

import pytest

REPO = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(REPO / "models" / "senti_ml" / "tools"))
from formulas import ke_business, ke_real_estate, ke_tax_kra as kra, registry_fallback as fb  # noqa: E402
from formulas.rule_versions import NoRuleError  # noqa: E402

ON = date(2026, 2, 1)


def test_stamp_duty_urban_4_rural_2():
    assert ke_real_estate.calc_stamp_duty(10_000_000, True, as_of=ON)["duty_payable"] == 400_000    # 10M x 4%
    assert ke_real_estate.calc_stamp_duty(10_000_000, False, as_of=ON)["duty_payable"] == 200_000   # 10M x 2%
    assert ke_real_estate.calc_stamp_duty(10_000_000)["rule_version"].startswith("KE-")


def test_cgt_15_on_net_gain_and_zero_on_a_loss():
    # 8,000,000 - (5,000,000 + 250,000) = 2,750,000 x 15% = 412,500
    assert ke_real_estate.calc_capital_gains_tax_property(8_000_000, 5_000_000, 250_000, as_of=ON)["cgt_payable"] == 412_500
    assert ke_real_estate.calc_capital_gains_tax_property(4_000_000, 5_000_000, as_of=ON)["cgt_payable"] == 0


def test_corporate_tax_resident_30_non_resident_37_5():
    assert ke_business.calc_corporate_tax(1_000_000, True, as_of=ON)["tax_payable"] == 300_000
    assert ke_business.calc_corporate_tax(1_000_000, False, as_of=ON)["tax_payable"] == 375_000


@pytest.mark.parametrize("kind,resident,expected", [
    ("dividends", True, 5_000), ("dividend", True, 5_000),             # 5%; old spelling still accepted
    ("interest", True, 15_000), ("royalties", True, 5_000),
    ("professional", True, 5_000), ("consultancy", True, 5_000), ("contractual_fees", True, 3_000),
    ("rent", True, 10_000), ("residential_rent", True, 7_500),
    ("dividends", False, 15_000), ("royalties", False, 20_000), ("management_fees", False, 20_000),
    ("rent", False, 30_000), ("commercial_rent", False, 30_000),
])
def test_withholding_rates_from_the_pack(kind, resident, expected):
    assert kra.withholding_tax_kenya(100_000, kind, as_of=ON, resident=resident)["wht_amount"] == expected
    assert fb.withholding_tax(100_000, kind, resident, as_of=ON)["withholding_tax"] == pytest.approx(expected)


def test_registry_fallback_unknown_withholding_type_is_refused_not_5_percent():
    with pytest.raises(ValueError, match="unknown payment type"):
        fb.withholding_tax(100_000, "bribes", True)


def test_registry_fallback_nssf_follows_the_phase_in_force():
    # It used to cap at 6,000 / 18,000 (1,080). Year 4 (9,000 / 108,000): 540 + 91,000 x 6% = 6,000.
    assert fb.nssf_kenya_2024(100_000, as_of=ON)["nssf_deduction"] == 6_000
    assert fb.nssf_kenya_2024(100_000, as_of=date(2025, 1, 31))["nssf_deduction"] == 2_160   # Year 2


def test_registry_fallback_tot_is_1_5_percent_inside_the_1m_25m_window():
    # It used to charge 3% from KES 500,000 a year. 100,000 a month = 1.2M a year: 100,000 x 1.5% = 1,500.
    r = fb.tot_kenya_2024(100_000, as_of=ON)
    assert r["applies"] is True and r["monthly_tax"] == 1_500
    assert fb.tot_kenya_2024(50_000, as_of=ON)["applies"] is False          # 600,000 a year < 1M
    assert fb.tot_kenya_2024(100_000, as_of=date(2024, 3, 18))["monthly_tax"] == 3_000   # 3% before 19 Mar 2024


def test_registry_fallback_paye_matches_ke_tax_kra_and_deducts_contributions():
    r = fb.paye_kenya_2024(100_000, as_of=ON)
    assert r["monthly_tax"] == kra.paye_kenya_2024(100_000, as_of=ON)["net_tax"]
    assert r["sha_deduction"] == 2_750 and r["housing_levy"] == 1_500 and r["nssf_deduction"] == 6_000
    assert r["taxable_income"] == 100_000 - 6_000 - 2_750 - 1_500
    assert r["net_salary"] == pytest.approx(100_000 - r["monthly_tax"] - 6_000 - 2_750 - 1_500, abs=0.01)


def test_registry_fallback_shif_minimum_and_refusal_before_october_2024():
    assert fb.sha_kenya_2024(5_000, as_of=ON)["sha_deduction"] == 300      # 137.50 < KES 300 minimum
    with pytest.raises(kra.RuleNotApplicableError):
        fb.sha_kenya_2024(50_000, as_of=date(2024, 9, 30))


def test_vat_registration_threshold_from_the_pack():
    assert kra.vat_kenya(500_000, as_of=ON)["registration_required"] is True    # x12 = 6,000,000 > 5,000,000
    assert kra.vat_kenya(400_000, as_of=ON)["registration_required"] is False   # x12 = 4,800,000


def test_a_date_no_version_covers_is_refused():
    with pytest.raises(NoRuleError):
        ke_real_estate.calc_stamp_duty(1_000_000, as_of=date(2023, 1, 1))
    with pytest.raises(NoRuleError):
        ke_business.calc_corporate_tax(1_000_000, as_of=date(2023, 1, 1))


@pytest.mark.parametrize("copy", ["tools_copy", "root_copy"])
def test_registry_defaults_come_from_the_pack(copy):
    path = {"tools_copy": REPO / "models" / "senti_ml" / "tools" / "formulas" / "formula_registry.py",
            "root_copy": REPO / "formula_registry.py"}[copy]
    spec = importlib.util.spec_from_file_location(f"_a30_test_{copy}", path)
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    reg = mod.CombinedFormulaRegistry()
    assert reg.formulas["stamp_duty"](1_000_000)["stamp_duty"] == pytest.approx(40_000)      # 4%
    assert reg.formulas["corporate_tax"](1_000_000)["corporate_tax"] == pytest.approx(300_000)
    assert reg.formulas["capital_gains_tax"](1_000_000)["cgt"] == pytest.approx(150_000)
    assert reg.formulas["digital_service_tax"](1_000_000)["dst"] == pytest.approx(15_000)
    assert reg.formulas["dividend_tax"](1_000_000)["dividend_tax"] == pytest.approx(50_000)
    assert reg.formulas["stamp_duty"](1_000_000, rate=0.02)["stamp_duty"] == pytest.approx(20_000)


def test_shared_rates_agree_with_the_rust_algorithm_on_every_kenya_version():
    path = REPO / "tests" / "regression" / "ke_shared_rates_cross_engine_check.py"
    spec = importlib.util.spec_from_file_location("_a30_drift", path)
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    assert mod.main() == 0
