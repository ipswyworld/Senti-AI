"""
Known-value tests for the eight formerly-fake registry formulas (audit P0-9 / F-1).

Each of these used to ignore its inputs and return a hardcoded constant
(black_scholes_call -> 10.5, implied_volatility -> 0.25, real_estate IRR -> 0.12,
macd -> 1.25, ...). A constant passes any test that only checks it "returns a number",
so the tests here pin known textbook values AND assert the output changes with the input.

Both registry copies are exercised: models/senti_ml/tools/formulas/formula_registry.py
(the one the services import) and the repo-root formula_registry.py (the one the
Formula Chain Planner imports). They are separate files and drifted before.

Run:  pytest models/senti_ml/tests/test_market_formulas.py -v
"""
import importlib.util
import math
from pathlib import Path

import pytest

REPO = Path(__file__).resolve().parents[3]
COPIES = {
    "tools_copy": REPO / "models" / "senti_ml" / "tools" / "formulas" / "formula_registry.py",
    "root_copy": REPO / "formula_registry.py",
}


def _load(name: str):
    spec = importlib.util.spec_from_file_location(f"_test_registry_{name}", COPIES[name])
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


# ---- Black-Scholes (S=K=100, T=1y, r=5%, sigma=20%: textbook 10.4506 / 5.5735) ----
def test_black_scholes_call_known_value(reg):
    assert ok(call(reg, "black_scholes_call", 100, 100, 1, 0.05, 0.2))["call"] == pytest.approx(10.4506, abs=1e-3)


def test_black_scholes_put_known_value(reg):
    assert ok(call(reg, "black_scholes_put", 100, 100, 1, 0.05, 0.2))["put"] == pytest.approx(5.5735, abs=1e-3)


def test_put_call_parity(reg):
    c = ok(call(reg, "black_scholes_call", 100, 100, 1, 0.05, 0.2))["call"]
    p = ok(call(reg, "black_scholes_put", 100, 100, 1, 0.05, 0.2))["put"]
    assert c - p == pytest.approx(100 - 100 * math.exp(-0.05), abs=1e-3)


def test_black_scholes_rejects_nonpositive_vol(reg):
    assert "error" in call(reg, "black_scholes_call", 100, 100, 1, 0.05, 0)


# ---- Implied volatility ----
@pytest.mark.parametrize("sigma", [0.10, 0.35, 0.80])
def test_implied_vol_round_trips_call(reg, sigma):
    premium = ok(call(reg, "black_scholes_call", 100, 110, 0.5, 0.03, sigma))["call"]
    assert ok(call(reg, "implied_volatility", premium, 100, 110, 0.5, 0.03))["iv"] == pytest.approx(sigma, abs=2e-3)


def test_implied_vol_round_trips_put(reg):
    premium = ok(call(reg, "black_scholes_put", 100, 95, 1, 0.04, 0.3))["put"]
    assert ok(call(reg, "implied_volatility", premium, 100, 95, 1, 0.04, "put"))["iv"] == pytest.approx(0.3, abs=2e-3)


def test_implied_vol_rejects_arbitrage_premium(reg):
    # A call can never be worth more than the underlying.
    assert "error" in call(reg, "implied_volatility", 150, 100, 100, 1, 0.05)


# ---- RSI ----
def test_rsi_all_gains_is_100(reg):
    assert ok(call(reg, "relative_strength_index", [float(i) for i in range(1, 20)]))["rsi"] == 100


def test_rsi_balanced_moves_is_50(reg):
    prices = [10, 11] * 8 + [10]          # 16 changes... alternating +1/-1
    assert ok(call(reg, "relative_strength_index", prices))["rsi"] == pytest.approx(50, abs=1.0)


def test_rsi_insufficient_data_is_error_not_number(reg):
    assert "error" in call(reg, "relative_strength_index", [1, 2, 3])


# ---- Bollinger Bands (1..20: mean 10.5, population sd = sqrt((20^2-1)/12)) ----
def test_bollinger_known_values(reg):
    sd = math.sqrt((20 ** 2 - 1) / 12)
    r = ok(call(reg, "bollinger_bands", [float(i) for i in range(1, 21)]))
    assert r["middle"] == pytest.approx(10.5, abs=1e-3)
    assert r["upper"] == pytest.approx(10.5 + 2 * sd, abs=1e-3)
    assert r["lower"] == pytest.approx(10.5 - 2 * sd, abs=1e-3)


def test_bollinger_constant_series_has_zero_width(reg):
    r = ok(call(reg, "bollinger_bands", [7.0] * 25))
    assert r["upper"] == r["middle"] == r["lower"] == 7.0


# ---- MACD ----
def test_macd_constant_prices_is_zero(reg):
    r = ok(call(reg, "macd_indicator", [50.0] * 60))
    assert (r["macd"], r["signal"], r["hist"]) == (0, 0, 0)


def test_macd_uptrend_is_positive_and_has_real_signal(reg):
    r = ok(call(reg, "macd_indicator", [float(i) for i in range(1, 80)]))
    assert r["macd"] > 0
    assert r["signal"] > 0
    assert r["hist"] == pytest.approx(r["macd"] - r["signal"], abs=1e-3)


def test_macd_insufficient_data_is_error(reg):
    assert "error" in call(reg, "macd_indicator", [1.0] * 10)


# ---- Altman Z (WC 50, RE 30, EBIT 20, MVE 200, sales 150, TA 100, TL 80) ----
def test_altman_z_known_value(reg):
    # 1.2*.5 + 1.4*.3 + 3.3*.2 + .6*2.5 + .999*1.5 = 4.6785
    r = ok(call(reg, "altman_z_score_manufacturing", 50, 30, 20, 200, 150, 100, 80))
    assert r["z"] == pytest.approx(4.6785, abs=1e-3)
    assert r["zone"] == "Safe"


def test_altman_z_distress_zone(reg):
    assert ok(call(reg, "altman_z_score_manufacturing", -10, -20, -5, 10, 40, 100, 90))["zone"] == "Distress"


def test_altman_z_zero_assets_is_error(reg):
    assert "error" in call(reg, "altman_z_score_manufacturing", 1, 1, 1, 1, 1, 0, 1)


# ---- IRR ----
def test_irr_one_period(reg):
    assert ok(call(reg, "real_estate_internal_rate_of_return", [-100, 110]))["irr"] == pytest.approx(0.10, abs=1e-6)


def test_irr_makes_npv_zero(reg):
    flows = [-1000, 300, 420, 680]
    r = ok(call(reg, "real_estate_internal_rate_of_return", flows))["irr"]
    assert sum(cf / (1 + r) ** t for t, cf in enumerate(flows)) == pytest.approx(0, abs=1e-4)


def test_irr_negative_return(reg):
    r = ok(call(reg, "real_estate_internal_rate_of_return", [-100, 50, 30]))["irr"]
    assert r < 0


def test_irr_without_sign_change_is_error(reg):
    assert "error" in call(reg, "real_estate_internal_rate_of_return", [100, 200, 300])


# ---- The point of the audit finding: output must depend on input ----
STUB_CONSTANTS = {10.5, 5.2, 0.25, 0.12, 1.25, 1.10, 0.15, 12.0, 8.0}


def test_no_formula_returns_its_old_hardcoded_constant(reg):
    cases = [
        ("black_scholes_call", (120, 100, 2, 0.06, 0.4)),
        ("black_scholes_put", (80, 100, 2, 0.06, 0.4)),
        ("implied_volatility", (14.0, 100, 100, 1, 0.05)),
        ("real_estate_internal_rate_of_return", ([-500, 100, 100, 100, 100, 300],)),
        ("macd_indicator", ([100 + math.sin(i / 3) * 10 + i for i in range(80)],)),
        ("bollinger_bands", ([100 + math.sin(i) * 5 for i in range(30)],)),
    ]
    for name, args in cases:
        res = ok(call(reg, name, *args))
        numbers = [v for k, v in res.items() if isinstance(v, (int, float)) and not k.startswith("_")]
        assert numbers, name
        assert not (set(round(n, 2) for n in numbers) & STUB_CONSTANTS), f"{name} returned an old stub constant: {res}"


def test_outputs_change_with_inputs(reg):
    a = ok(call(reg, "black_scholes_call", 100, 100, 1, 0.05, 0.2))["call"]
    b = ok(call(reg, "black_scholes_call", 130, 100, 1, 0.05, 0.2))["call"]
    assert a != b
    i1 = ok(call(reg, "real_estate_internal_rate_of_return", [-100, 120]))["irr"]
    i2 = ok(call(reg, "real_estate_internal_rate_of_return", [-100, 150]))["irr"]
    assert i1 != i2
