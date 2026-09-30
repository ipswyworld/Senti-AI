"""
Tests for the fake / logic-bug registry formulas fixed under audit F-1b
(FORMULA_INVENTORY_AND_FIXES.md): tax, loan, Islamic, micro, personal, FX, regulatory.

Each formula used to ignore its inputs or compute the wrong thing (personal_snowball_debt_payoff
returned len(debts) * 4 and never looked at a balance). Tests here pin known values, check closed
forms against an INDEPENDENT month-by-month simulation, and assert loud failure on bad input
(including unit mix-ups such as passing 29.99 for a 29.99% rate).

Not fixed here, because the business rule is not defined (owner decision, see
MASTER_WORK_QUEUE.md): prepayment_penalty, islamic_hibah_gift.

Run:  pytest models/senti_ml/tests/test_registry_fake_fixes.py -v
"""
import importlib.util
import math
import sys
from pathlib import Path

import pytest

REPO = Path(__file__).resolve().parents[3]
TOOLS_FORMULAS = REPO / "models" / "senti_ml" / "tools" / "formulas"
COPIES = {
    "tools_copy": TOOLS_FORMULAS / "formula_registry.py",
    "root_copy": REPO / "formula_registry.py",
}
sys.path.insert(0, str(TOOLS_FORMULAS))
import derivatives_options as bs  # noqa: E402


def _load(name):
    spec = importlib.util.spec_from_file_location(f"_fakefix_registry_{name}", COPIES[name])
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod.CombinedFormulaRegistry()


@pytest.fixture(scope="module", params=list(COPIES))
def reg(request):
    return _load(request.param)


def call(reg, name, *args, **kwargs):
    return reg.formulas[name](*args, **kwargs)


def ok(res):
    assert "error" not in res, res
    return res


# ---------------- vat_input_deduction ----------------
def test_vat_input_full_and_partial(reg):
    assert ok(call(reg, "vat_input_deduction", 160))["deductible"] == 160          # old behaviour for a fully taxable trader
    r = ok(call(reg, "vat_input_deduction", 160, 0.75))
    assert r["deductible"] == pytest.approx(120) and r["non_deductible"] == pytest.approx(40)


def test_vat_input_rejects_bad_ratio(reg):
    assert "error" in call(reg, "vat_input_deduction", 160, 1.2)
    assert "error" in call(reg, "vat_input_deduction", -5)


# ---------------- solvency II ----------------
def test_solvency2_ratio(reg):
    r = ok(call(reg, "regulatory_solvency2_capital_requirement", 150, 100))
    assert r["scr_ratio"] == pytest.approx(1.5) and r["surplus"] == 50 and r["compliant"] is True
    assert ok(call(reg, "regulatory_solvency2_capital_requirement", 80, 100))["compliant"] is False


def test_solvency2_rejects_zero_scr(reg):
    assert "error" in call(reg, "regulatory_solvency2_capital_requirement", 100, 0)


# ---------------- extra_payment_calculator ----------------
def test_extra_payment_matches_closed_form_and_simulation(reg):
    p, r_, n, extra = 100_000, 0.01, 120, 500
    out = ok(call(reg, "extra_payment_calculator", p, r_, n, extra))
    pay = p * r_ / (1 - (1 + r_) ** -n)
    assert out["payment"] == pytest.approx(pay)
    bal, months = p, 0                                      # independent month-by-month simulation
    while bal > 1e-9:
        months += 1
        bal = bal * (1 + r_) - min(pay + extra, bal * (1 + r_))
    assert math.ceil(out["new_n"]) == months
    assert out["periods_saved"] == pytest.approx(n - out["new_n"])
    assert out["periods_saved"] > 0 and out["interest_saved"] > 0


def test_extra_payment_depends_on_extra(reg):
    small = ok(call(reg, "extra_payment_calculator", 100_000, 0.01, 120, 100))["new_n"]
    big = ok(call(reg, "extra_payment_calculator", 100_000, 0.01, 120, 1000))["new_n"]
    assert big < small < 120                                # the old stub returned 96.0 whatever `extra` was


def test_extra_payment_zero_extra_changes_nothing(reg):
    assert ok(call(reg, "extra_payment_calculator", 100_000, 0.01, 120, 0))["new_n"] == pytest.approx(120, abs=1e-6)


# ---------------- Islamic ----------------
def test_qard_hasan_no_profit_and_schedule(reg):
    r = ok(call(reg, "islamic_qard_al_hasan", 12000, 12))
    assert r["repayment"] == 12000 and r["installment"] == 1000 and r["profit"] == 0
    assert ok(call(reg, "islamic_qard_al_hasan", 500))["repayment"] == 500    # old call shape still works
    assert "error" in call(reg, "islamic_qard_al_hasan", 12000, 0)


# ---------------- micro ----------------
def test_social_performance_uses_the_scores_not_the_count(reg):
    assert ok(call(reg, "micro_social_performance_index", [80, 60, 100]))["spi"] == pytest.approx(0.80)
    assert ok(call(reg, "micro_social_performance_index", [0] * 50))["spi"] == 0
    assert ok(call(reg, "micro_social_performance_index", [100] * 5))["spi"] == 1.0   # the old code scored these the other way round


def test_social_performance_rejects_bad_scores(reg):
    assert "error" in call(reg, "micro_social_performance_index", [])
    assert "error" in call(reg, "micro_social_performance_index", [50, 150])


# Synthetic scorecard for testing only. Real PPI scorecards are country-specific.
SCORECARD = {
    "points": {"q1": {"yes": 10, "no": 0}, "q2": {"a": 5, "b": 15}},
    "lookup": [{"min": 0, "max": 9, "probability": 0.70}, {"min": 10, "max": 19, "probability": 0.40},
               {"min": 20, "max": 30, "probability": 0.10}],
}


def test_ppi_scores_answers_through_the_scorecard(reg):
    assert ok(call(reg, "micro_poverty_probability_index", {"q1": "no", "q2": "a"}, SCORECARD))["poverty_probability"] == 0.70
    assert ok(call(reg, "micro_poverty_probability_index", {"q1": "yes", "q2": "a"}, SCORECARD))["poverty_probability"] == 0.40
    assert ok(call(reg, "micro_poverty_probability_index", {"q1": "yes", "q2": "b"}, SCORECARD))["poverty_probability"] == 0.10


def test_ppi_without_scorecard_is_an_error_not_045(reg):
    assert "error" in call(reg, "micro_poverty_probability_index", {"q1": "no"})
    assert "error" in call(reg, "micro_poverty_probability_index", {"q1": "maybe", "q2": "a"}, SCORECARD)
    assert "error" in call(reg, "micro_poverty_probability_index", {"q1": "no"}, SCORECARD)          # q2 missing


# ---------------- personal: house affordability ----------------
def test_house_affordability_subtracts_debt_before_the_multiplier(reg):
    assert ok(call(reg, "personal_house_affordability", 100, 10))["max_house_price"] == pytest.approx(315)
    assert ok(call(reg, "personal_house_affordability", 5_000_000, 500_000))["max_house_price"] == pytest.approx(15_750_000)
    assert ok(call(reg, "personal_house_affordability", 100, 200))["max_house_price"] == 0


# ---------------- personal: credit card payoff ----------------
def test_credit_card_uses_the_interest_rate(reg):
    r24 = ok(call(reg, "personal_credit_card_payoff_time", 5000, 0.24, 200))
    assert r24["months_exact"] == pytest.approx(math.log(2) / math.log(1.02), abs=1e-6)     # 35.0
    assert r24["months"] == math.ceil(r24["months_exact"])
    r0 = ok(call(reg, "personal_credit_card_payoff_time", 5000, 0, 200))
    assert r0["months"] == 25 and r0["total_interest"] == pytest.approx(0)
    assert r24["months"] > r0["months"]                     # the old body gave both the same answer


def test_credit_card_rejects_percent_typed_as_decimal(reg):
    assert "error" in call(reg, "personal_credit_card_payoff_time", 5000, 29.99, 200)


def test_credit_card_payment_below_interest_is_error(reg):
    assert "error" in call(reg, "personal_credit_card_payoff_time", 5000, 0.24, 50)          # interest is 100/month


# ---------------- personal: investment goal ----------------
def test_investment_goal_reaches_the_target_by_simulation(reg):
    target, start, r_, n = 1_000_000, 100_000, 0.12, 120
    pmt = ok(call(reg, "personal_investment_goal_calculator", target, start, r_, n))["monthly_needed"]
    bal = start
    for _ in range(n):                                      # independent month-by-month simulation
        bal = bal * (1 + r_ / 12) + pmt
    assert bal == pytest.approx(target, abs=0.01)


def test_investment_goal_depends_on_return_rate(reg):
    low = ok(call(reg, "personal_investment_goal_calculator", 1_000_000, 0, 0.02, 120))["monthly_needed"]
    high = ok(call(reg, "personal_investment_goal_calculator", 1_000_000, 0, 0.12, 120))["monthly_needed"]
    assert high < low


def test_investment_goal_already_reached(reg):
    assert ok(call(reg, "personal_investment_goal_calculator", 100, 500, 0.05, 12))["monthly_needed"] == 0


# ---------------- personal: mortgage PITI ----------------
def test_piti_includes_principal_repayment(reg):
    r = ok(call(reg, "personal_mortgage_payment_piti", 200_000, 0.06, 250, 100))
    assert r["principal_and_interest"] == pytest.approx(1199.10, abs=0.01)     # standard 30y 6% figure
    assert r["piti"] == pytest.approx(1199.10 + 350, abs=0.01)
    interest_only = 200_000 * 0.06 / 12
    assert r["principal_and_interest"] > interest_only                          # the old body never retired the loan


def test_piti_term_matters(reg):
    p15 = ok(call(reg, "personal_mortgage_payment_piti", 200_000, 0.06, 0, 0, 15))["piti"]
    p30 = ok(call(reg, "personal_mortgage_payment_piti", 200_000, 0.06, 0, 0, 30))["piti"]
    assert p15 > p30


# ---------------- personal: snowball / avalanche ----------------
def test_debt_payoff_single_debt_matches_simulation(reg):
    d = [{"balance": 1000, "apr": 0.12, "min_payment": 100}]
    r = ok(call(reg, "personal_snowball_debt_payoff", d))
    bal, months, interest = 1000.0, 0, 0.0
    while bal > 0.005:
        months += 1
        charge = bal * 0.01
        interest += charge
        bal = bal + charge - min(100, bal + charge)
    assert r["months"] == months == 11
    assert r["total_interest"] == pytest.approx(interest, abs=0.01)


def test_debt_payoff_zero_rate_is_exact(reg):
    r = ok(call(reg, "personal_avalanche_debt_payoff", [{"balance": 1200, "apr": 0, "min_payment": 100}]))
    assert r["months"] == 12 and r["total_interest"] == 0


DEBTS = [
    {"name": "small_cheap", "balance": 1000, "apr": 0.05, "min_payment": 25},
    {"name": "big_costly", "balance": 8000, "apr": 0.28, "min_payment": 200},
]


def test_avalanche_beats_snowball_when_the_small_debt_is_cheap(reg):
    snow = ok(call(reg, "personal_snowball_debt_payoff", DEBTS, 600))
    aval = ok(call(reg, "personal_avalanche_debt_payoff", DEBTS, 600))
    assert aval["total_interest"] < snow["total_interest"] - 100      # a real gap (about 309), not rounding
    assert snow["payoff_order"] == ["small_cheap", "big_costly"]       # snowball: smallest balance first
    assert aval["payoff_order"] == ["big_costly", "small_cheap"]       # avalanche: 28% APR first
    assert aval["months"] <= snow["months"]


def test_debt_payoff_more_budget_is_faster(reg):
    slow = ok(call(reg, "personal_avalanche_debt_payoff", DEBTS, 500))["months"]
    fast = ok(call(reg, "personal_avalanche_debt_payoff", DEBTS, 1000))["months"]
    assert fast < slow


def test_debt_payoff_rejects_bad_input(reg):
    assert "error" in call(reg, "personal_snowball_debt_payoff", [])
    assert "error" in call(reg, "personal_snowball_debt_payoff", DEBTS, 100)                  # below the sum of minimums (225)
    assert "error" in call(reg, "personal_snowball_debt_payoff", [{"balance": 1000, "apr": 24, "min_payment": 50}])   # 24 not 0.24
    assert "error" in call(reg, "personal_snowball_debt_payoff", [{"balance": 10000, "apr": 0.30, "min_payment": 10}])  # never pays off


# ---------------- FX option (Black 1976 / Garman-Kohlhagen) ----------------
def test_fx_option_known_value(reg):
    # S=K=1, sigma 20%, T=1, no rates: call = 2*N(0.1) - 1 = 0.0797
    assert ok(call(reg, "fx_option_premium_black", 1.0, 1.0, 1.0, 0.2))["premium"] == pytest.approx(0.0797, abs=1e-3)


def test_fx_option_agrees_with_black_scholes_when_foreign_rate_is_zero(reg):
    fx = ok(call(reg, "fx_option_premium_black", 100, 105, 0.75, 0.25, 0.04, 0.0))["premium"]
    ref = bs.black_scholes_call(100, 105, 0.75, 0.04, 0.25)["call_price"]
    assert fx == pytest.approx(ref, abs=1e-3)


def test_fx_option_put_call_parity(reg):
    c = ok(call(reg, "fx_option_premium_black", 130, 128, 0.5, 0.15, 0.10, 0.04, "call"))
    p = ok(call(reg, "fx_option_premium_black", 130, 128, 0.5, 0.15, 0.10, 0.04, "put"))
    assert c["premium"] - p["premium"] == pytest.approx(math.exp(-0.10 * 0.5) * (c["forward"] - 128), abs=1e-9)


def test_fx_option_needs_vol_and_time(reg):
    assert "error" in call(reg, "fx_option_premium_black", 130, 128)         # the old two-argument call shape
    assert "error" in call(reg, "fx_option_premium_black", 130, 128, 0.5, 0)
    assert "error" in call(reg, "fx_option_premium_black", 130, 128, 0.5, 0.2, 0.1, 0.0, "straddle")


def test_fx_option_moves_with_inputs(reg):
    a = ok(call(reg, "fx_option_premium_black", 130, 128, 0.5, 0.10))["premium"]
    b = ok(call(reg, "fx_option_premium_black", 130, 128, 0.5, 0.30))["premium"]
    c = ok(call(reg, "fx_option_premium_black", 130, 140, 0.5, 0.10))["premium"]
    assert b > a > c > 0


# ---------------- left alone on purpose ----------------
def test_undefined_business_rules_were_not_invented(reg):
    assert call(reg, "prepayment_penalty", 100_000)["penalty"] == 2000        # still the flat 2% (owner decision pending)
    assert call(reg, "islamic_hibah_gift", 500)["gift_value"] == 500          # still the identity (owner decision pending)
