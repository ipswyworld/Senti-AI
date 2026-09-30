"""
Tests for the option Greeks and the "real but incomplete" Markets formulas
(audit F-1b, FORMULA_INVENTORY_AND_FIXES.md "Audit pass: Markets").

option_delta / gamma / theta / vega / rho were fake echoes (`lambda d1: {"delta": d1}`):
they returned whatever number was passed in. They now compute real Greeks.

Two independent checks per Greek:
  1. textbook value (S=K=100, T=1y, r=5%, sigma=20%), and
  2. a finite-difference derivative of the exact Black-Scholes price, so a wrong formula
     or a units mistake cannot hide behind a memorized number.

Units: vega per 1 vol point (1%), theta per calendar day, rho per 1% rate move.

Run:  pytest models/senti_ml/tests/test_market_greeks_and_indicators.py -v
"""
import importlib.util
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
import derivatives_options as bs  # noqa: E402  (exact pricer used for the finite-difference checks)


def _load(name):
    spec = importlib.util.spec_from_file_location(f"_greeks_registry_{name}", COPIES[name])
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


S, K, T, R, SIG = 100.0, 100.0, 1.0, 0.05, 0.20


def price(s=S, k=K, t=T, r=R, sig=SIG, call_=True):
    return bs._bs_price_exact(s, k, t, r, sig, call_)


# ---------------- Greeks: textbook values ----------------
def test_delta_textbook(reg):
    assert ok(call(reg, "option_delta", S, K, T, R, SIG))["delta"] == pytest.approx(0.6368, abs=1e-3)
    assert ok(call(reg, "option_delta", S, K, T, R, SIG, "put"))["delta"] == pytest.approx(-0.3632, abs=1e-3)


def test_gamma_textbook(reg):
    assert ok(call(reg, "option_gamma", S, K, T, R, SIG))["gamma"] == pytest.approx(0.0188, abs=2e-4)


def test_vega_textbook_per_one_percent(reg):
    # per 1.00 of vol it is 37.524; per 1 vol point (1%) it is 0.37524
    assert ok(call(reg, "option_vega", S, K, T, R, SIG))["vega"] == pytest.approx(0.3752, abs=1e-3)


def test_theta_textbook_per_day(reg):
    assert ok(call(reg, "option_theta", S, K, T, R, SIG))["theta"] == pytest.approx(-6.4140 / 365, abs=2e-4)
    assert ok(call(reg, "option_theta", S, K, T, R, SIG, "put"))["theta"] == pytest.approx(-1.6579 / 365, abs=2e-4)


def test_rho_textbook_per_one_percent(reg):
    # per 1.00 of rate: call 53.2325, put -41.8905
    assert ok(call(reg, "option_rho", S, K, T, R, SIG))["rho"] == pytest.approx(0.5323, abs=1e-3)
    assert ok(call(reg, "option_rho", S, K, T, R, SIG, "put"))["rho"] == pytest.approx(-0.4189, abs=1e-3)


# ---------------- Greeks: independent finite-difference cross-check ----------------
@pytest.mark.parametrize("s,k,t,r,sig", [(100, 100, 1, 0.05, 0.2), (120, 100, 0.5, 0.03, 0.35), (80, 100, 2, 0.06, 0.15)])
def test_greeks_match_numerical_derivatives(reg, s, k, t, r, sig):
    h = 0.01
    for kind, is_call in (("call", True), ("put", False)):
        delta_fd = (price(s + h, k, t, r, sig, is_call) - price(s - h, k, t, r, sig, is_call)) / (2 * h)
        assert ok(call(reg, "option_delta", s, k, t, r, sig, kind))["delta"] == pytest.approx(delta_fd, abs=2e-4)

        dr = 1e-4   # rho per 1% rate move
        rho_fd = (price(s, k, t, r + dr, sig, is_call) - price(s, k, t, r - dr, sig, is_call)) / (2 * dr) * 0.01
        assert ok(call(reg, "option_rho", s, k, t, r, sig, kind))["rho"] == pytest.approx(rho_fd, abs=2e-4)

        theta_fd = price(s, k, t - 1 / 365, r, sig, is_call) - price(s, k, t, r, sig, is_call)   # one calendar day forward
        assert ok(call(reg, "option_theta", s, k, t, r, sig, kind))["theta"] == pytest.approx(theta_fd, abs=3e-4)

    gamma_fd = (price(s + h, k, t, r, sig) - 2 * price(s, k, t, r, sig) + price(s - h, k, t, r, sig)) / h ** 2
    assert ok(call(reg, "option_gamma", s, k, t, r, sig))["gamma"] == pytest.approx(gamma_fd, abs=3e-4)

    dv = 1e-4   # vega per 1 vol point
    vega_fd = (price(s, k, t, r, sig + dv) - price(s, k, t, r, sig - dv)) / (2 * dv) * 0.01
    assert ok(call(reg, "option_vega", s, k, t, r, sig))["vega"] == pytest.approx(vega_fd, abs=2e-4)


def test_call_and_put_delta_differ_by_one(reg):
    c = ok(call(reg, "option_delta", S, K, T, R, SIG))["delta"]
    p = ok(call(reg, "option_delta", S, K, T, R, SIG, "put"))["delta"]
    assert c - p == pytest.approx(1.0, abs=1e-3)


def test_greeks_reject_bad_input(reg):
    assert "error" in call(reg, "option_delta", S, K, 0, R, SIG)          # expiry: undefined
    assert "error" in call(reg, "option_gamma", S, K, T, R, 0)            # zero vol
    assert "error" in call(reg, "option_theta", S, K, T, R, SIG, "straddle")
    assert "error" in call(reg, "option_rho", -5, K, T, R, SIG)


def test_greeks_are_not_echoes(reg):
    # The old stubs returned their single argument. A different input must give a different, non-echo answer.
    a = ok(call(reg, "option_delta", 90, K, T, R, SIG))["delta"]
    b = ok(call(reg, "option_delta", 110, K, T, R, SIG))["delta"]
    assert a != b and 0 < a < b < 1


# ---------------- Stochastic oscillator ----------------
def test_stochastic_k_unchanged(reg):
    assert ok(call(reg, "stochastic_oscillator", 8, 2, 10))["k"] == pytest.approx(75.0)


def test_stochastic_d_is_three_period_sma_of_k(reg):
    assert ok(call(reg, "stochastic_oscillator", 8, 2, 10, k_history=[60, 70]))["d"] == pytest.approx((60 + 70 + 75) / 3)


def test_stochastic_d_needs_two_prior_values(reg):
    assert "error" in call(reg, "stochastic_oscillator", 8, 2, 10, k_history=[60])


# ---------------- Fibonacci retracement ----------------
def test_fibonacci_full_level_set(reg):
    r = ok(call(reg, "fibonacci_retracement_levels", 200, 100))
    assert r["0%"] == 200 and r["100%"] == 100 and r["50%"] == 150
    assert r["61.8%"] == pytest.approx(138.2) and r["78.6%"] == pytest.approx(121.4)
    assert r["23.6%"] == pytest.approx(176.4) and r["38.2%"] == pytest.approx(161.8)   # old values preserved


def test_fibonacci_rejects_inverted_range(reg):
    assert "error" in call(reg, "fibonacci_retracement_levels", 100, 200)


# ---------------- Pivot points ----------------
def test_pivot_support_and_resistance(reg):
    r = ok(call(reg, "pivot_points", 110, 90, 100))
    assert (r["pivot"], r["r1"], r["s1"], r["r2"], r["s2"], r["r3"], r["s3"]) == pytest.approx((100, 110, 90, 120, 80, 130, 70))


# ---------------- Average True Range ----------------
def test_true_range_scalar_behaviour_unchanged(reg):
    assert ok(call(reg, "average_true_range", 12, 10, 9))["tr"] == 3          # max(2, 3, 1)


def test_average_true_range_over_a_series(reg):
    closes = [10.0] * 20
    highs = [11.0] * 20
    lows = [9.0] * 20
    assert ok(call(reg, "average_true_range", highs, lows, closes))["atr"] == pytest.approx(2.0)
    wider = ok(call(reg, "average_true_range", [12.0] * 20, [8.0] * 20, closes))["atr"]
    assert wider == pytest.approx(4.0)


def test_atr_series_too_short_is_error(reg):
    assert "error" in call(reg, "average_true_range", [11.0] * 5, [9.0] * 5, [10.0] * 5)


# ---------------- Put-call parity ----------------
def test_put_call_parity_recovers_spot(reg):
    c = bs.black_scholes_call(100, 100, 1, 0.05, 0.2)["call_price"]
    p = bs.black_scholes_put(100, 100, 1, 0.05, 0.2)["put_price"]
    r = ok(call(reg, "put_call_parity", c, 100, 0.05, 1, p, s=100))
    assert r["parity"] == pytest.approx(100.0, abs=1e-3)
    assert r["parity_gap"] == pytest.approx(0.0, abs=1e-3)


def test_put_call_parity_gap_detects_mispricing(reg):
    c = bs.black_scholes_call(100, 100, 1, 0.05, 0.2)["call_price"]
    p = bs.black_scholes_put(100, 100, 1, 0.05, 0.2)["put_price"]
    assert ok(call(reg, "put_call_parity", c, 100, 0.05, 1, p, s=105))["parity_gap"] == pytest.approx(-5.0, abs=1e-3)


# ---------------- Macaulay duration ----------------
def test_macaulay_duration_full_sum(reg):
    # pv 95 at t=1, pv 950 at t=2, price 1045 -> (95*1 + 950*2) / 1045
    assert ok(call(reg, "duration_macaulay", [95, 950], [1, 2]))["duration"] == pytest.approx(1995 / 1045)
    assert ok(call(reg, "duration_macaulay", [95, 950], [1, 2], 1045))["duration"] == pytest.approx(1995 / 1045)


def test_macaulay_zero_coupon_scalar_equals_maturity(reg):
    assert ok(call(reg, "duration_macaulay", 800, 5, 800))["duration"] == pytest.approx(5.0)


def test_macaulay_rejects_bad_price(reg):
    assert "error" in call(reg, "duration_macaulay", 100, 5, 0)              # used to silently return 0
    assert "error" in call(reg, "duration_macaulay", [1, 2], [1])
