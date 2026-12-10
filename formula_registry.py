"""
Senti Unified Formula Registry
Provides access to all 500+ formulas.
Imports:
  - 32 core FormulaRegistry methods (from registry.py)
  - 350 V1 functions (from senti_ml/tools/formulas/ directory)
  - 330 follow-up formulas (Tax, Loan, Banking, SACCO, etc.)
"""
import os
import sys
import importlib
from pathlib import Path
from datetime import datetime

# Resolve paths
base_dir = Path(__file__).parent
formulas_path = base_dir / "senti_ml" / "tools" / "formulas"
if not formulas_path.exists():
    formulas_path = base_dir / "tools" / "formulas"
if not formulas_path.exists():
    formulas_path = base_dir

sys.path.insert(0, str(formulas_path))

# Load core registry
try:
    from registry import FormulaRegistry, calc as core_calc
except ImportError:
    class DummyCore:
        pass
    core_calc = DummyCore()

# --- Real implementations behind formerly-fake registry entries ------------
# Audit P0-9 / F-1 (FORMULA_INVENTORY_AND_FIXES.md): eight entries below used to
# ignore their inputs and return hardcoded constants (black_scholes_call -> 10.5,
# implied_volatility -> 0.25, ...). They now delegate to real implementations in
# tools/formulas/. Bad input raises, and the registry wrapper turns that into an
# {"error": ...} result: a wrong-looking failure instead of a plausible-looking lie.
def _impl(module, attr):
    """Import a real implementation regardless of which registry copy is loaded
    (the repo-root copy does not have tools/formulas on sys.path)."""
    try:
        mod = importlib.import_module(module)
    except ImportError:
        here = Path(__file__).resolve().parent
        for d in (here, here / "models" / "senti_ml" / "tools" / "formulas"):
            if (d / f"{module}.py").exists() and str(d) not in sys.path:
                sys.path.append(str(d))      # append, not insert(0): never shadow this file's own imports
        mod = importlib.import_module(module)
    return getattr(mod, attr)

def _ke_rate(rate, field, key=None):
    """`rate` if the caller gave one, else the Kenya rate held in the rule version in force today
    (fee/jurisdictions/kenya/rules_*.json, the same field the Rust engine reads; queue A-30). These registry defaults
    used to be literals (corporate 0.30, CGT 0.15, stamp duty 0.04, DST 0.015, dividend WHT 0.05)."""
    if rate is not None:
        return rate
    value = _impl("rule_versions", "get_rules")("kenya")[field]
    return value if key is None else value[key]

def _checked(res):
    if isinstance(res, dict) and res.get("error"):
        raise ValueError(res["error"])
    return res

def _mkt_macd(values, fast=12, slow=26, signal=9):
    r = _checked(_impl("advanced_quant", "calc_macd")(list(values), fast, slow, signal))
    return {"macd": r["macd_line"], "signal": r["signal_line"], "hist": r["histogram"]}

def _mkt_bollinger(values, sd=2, period=20):
    r = _checked(_impl("advanced_quant", "calc_bollinger_bands")(list(values), period, sd))
    return {"upper": r["upper_band"], "middle": r["middle_band"], "lower": r["lower_band"]}

def _mkt_rsi(values, period=14):
    r = _checked(_impl("advanced_quant", "calc_relative_strength_index")(list(values), period))
    return {"rsi": r["rsi"]}

def _mkt_black_scholes(kind, s, k, t, r, iv):
    if s <= 0 or k <= 0 or iv <= 0:
        raise ValueError("s, k and iv must be positive")
    if t < 0:
        raise ValueError("t must be >= 0")
    out = _impl("derivatives_options", f"black_scholes_{kind}")(s, k, t, r, iv)
    return {kind: out[f"{kind}_price"]}

def _mkt_implied_vol(premium, s, k, t, r, option_type="call"):
    out = _impl("derivatives_options", "implied_volatility_bs")(premium, s, k, t, r, option_type)
    return {"iv": out["iv"]}

def _acct_altman_z(working_capital, retained_earnings, ebit, market_value_equity, sales, total_assets, total_liabilities):
    if total_assets == 0 or total_liabilities == 0:
        raise ValueError("total_assets and total_liabilities must be non-zero")
    out = _impl("accounting_deep", "altman_z_score")(
        working_capital, retained_earnings, ebit, market_value_equity, sales, total_assets, total_liabilities)
    return {"z": out["altman_z_score"], "zone": out["zone"]}

def _re_irr(cash_flows):
    out = _impl("corporate_valuation_deep", "irr_from_cash_flows")(list(cash_flows))
    res = {"irr": out["irr"]}
    if "warning" in out:
        res["warning"] = out["warning"]
    return res


import math as _math

# --- Options Greeks (previously echo stubs: option_delta returned its own input) ---
# Units follow tools/formulas/derivatives_options.py: vega per 1 vol point (1%),
# theta per calendar day, rho per 1% rate move. A Greek is undefined at expiry, so t <= 0 raises.
def _greek_args(s, k, t, r, iv, option_type=None):
    if s <= 0 or k <= 0 or iv <= 0:
        raise ValueError("s, k and iv must be positive")
    if t <= 0:
        raise ValueError("t must be positive (Greeks are undefined at expiry)")
    if option_type is None:
        return None
    kind = str(option_type).lower()
    if kind not in ("call", "put"):
        raise ValueError("option_type must be 'call' or 'put'")
    return kind

def _mkt_option_delta(s, k, t, r, iv, option_type="call"):
    kind = _greek_args(s, k, t, r, iv, option_type)
    return {"delta": _impl("derivatives_options", f"option_delta_{kind}")(s, k, t, r, iv)[f"delta_{kind}"]}

def _mkt_option_gamma(s, k, t, r, iv):
    _greek_args(s, k, t, r, iv)
    return {"gamma": _impl("derivatives_options", "option_gamma")(s, k, t, r, iv)["gamma"]}

def _mkt_option_vega(s, k, t, r, iv):
    _greek_args(s, k, t, r, iv)
    return {"vega": _impl("derivatives_options", "option_vega")(s, k, t, r, iv)["vega"]}

def _mkt_option_theta(s, k, t, r, iv, option_type="call"):
    kind = _greek_args(s, k, t, r, iv, option_type)
    return {"theta": _impl("derivatives_options", f"option_theta_{kind}")(s, k, t, r, iv)[f"theta_{kind}"]}

def _mkt_option_rho(s, k, t, r, iv, option_type="call"):
    kind = _greek_args(s, k, t, r, iv, option_type)
    return {"rho": _impl("derivatives_options", f"option_rho_{kind}")(s, k, t, r, iv)[f"rho_{kind}"]}

# --- "Real but incomplete" Markets formulas: extended, old call shapes still work ---
def _mkt_stochastic(close, low_14, high_14, k_history=None):
    """%K as before. Pass the two previous %K values as k_history to also get %D
    (the 3-period SMA of %K, the other half of the standard indicator)."""
    if high_14 < low_14:
        raise ValueError("high_14 must be >= low_14")
    k = (close - low_14) / (high_14 - low_14) * 100 if high_14 > low_14 else 0
    out = {"k": k}
    if k_history is not None:
        prev = list(k_history)
        if len(prev) < 2:
            raise ValueError("k_history needs the two previous %K values to compute %D")
        out["d"] = (prev[-2] + prev[-1] + k) / 3
    return out

def _mkt_fibonacci(high, low):
    """Standard retracement set. 23.6% and 38.2% keep their old values."""
    if high < low:
        raise ValueError("high must be >= low")
    span = high - low
    levels = {"0%": 0.0, "23.6%": 0.236, "38.2%": 0.382, "50%": 0.5, "61.8%": 0.618, "78.6%": 0.786, "100%": 1.0}
    return {label: high - span * ratio for label, ratio in levels.items()}

def _mkt_pivot_points(high, low, close):
    """Classic floor-trader pivots: the pivot plus the support/resistance levels that are the point of using them."""
    if high < low:
        raise ValueError("high must be >= low")
    p = (high + low + close) / 3
    rng = high - low
    return {"pivot": p, "r1": 2 * p - low, "s1": 2 * p - high, "r2": p + rng, "s2": p - rng,
            "r3": high + 2 * (p - low), "s3": low - 2 * (high - p)}

def _mkt_atr(high, low, prev_close, period=14):
    """Scalars: one bar's True Range (old behaviour, key 'tr'). Lists (highs, lows, closes):
    the Average True Range over `period` bars, which is what the name promises."""
    if isinstance(high, (list, tuple)):
        r = _checked(_impl("advanced_quant", "calc_average_true_range")(list(high), list(low), list(prev_close), period))
        return {"atr": r["atr"], "period": period}
    if high < low:
        raise ValueError("high must be >= low")
    return {"tr": max(high - low, abs(high - prev_close), abs(low - prev_close))}

def _mkt_put_call_parity(call, k, r, t, put, s=None):
    """implied spot = C + K*e^(-rT) - P. Pass the actual spot `s` to get parity_gap (0 when parity holds).
    Uses math.exp, not the old hardcoded 2.718."""
    implied_spot = call + k * _math.exp(-r * t) - put
    out = {"parity": implied_spot}
    if s is not None:
        out["parity_gap"] = implied_spot - s
    return out

def _mkt_duration_macaulay(pv_cf, t, p=None):
    """Lists of present values and times: the full Macaulay duration sum(pv*t)/price
    (price defaults to sum(pv)). Scalars: a single cash flow (exact for a zero-coupon bond)."""
    if isinstance(pv_cf, (list, tuple)):
        if not isinstance(t, (list, tuple)) or len(pv_cf) != len(t) or not pv_cf:
            raise ValueError("pv_cf and t must be equal-length, non-empty lists")
        price = sum(pv_cf) if p is None else p
        if price <= 0:
            raise ValueError("bond price must be positive")
        return {"duration": sum(pv * tt for pv, tt in zip(pv_cf, t)) / price}
    if p is None or p <= 0:
        raise ValueError("p (bond price) must be positive")
    return {"duration": pv_cf * t / p}

def _via(name):
    """Forwarder to a real implementation in tools/formulas/_registry_impls.py (audit F-1b)."""
    def _f(*args, **kwargs):
        return _impl("_registry_impls", name)(*args, **kwargs)
    _f.__name__ = name
    return _f

# A-56: generic `base * rate` lambdas with INVENTED default rates. Kenya is believed to have no such standalone
# national taxes (gift, inheritance/estate, luxury, carbon; property rates are set per county; there is no "turnover
# tax incentive"), so presenting their output as a KRA figure would be a made-up number. They stay defined below for
# the record but are NOT registered, so no agent, tool or API can call them. To re-enable one, verify the rule against
# the Finance Act / Gazette, replace the invented rate, and remove it from this set.
UNVERIFIED_FORMULAS = frozenset({
    "gift_tax", "inheritance_tax", "property_tax", "luxury_tax", "carbon_tax", "turnover_tax_incentive",
})


class CombinedFormulaRegistry:
    def __init__(self):
        self.formulas = {}
        self.categories = {}
        self._load_core()
        self._load_v1()
        self._load_follow_up()

    def _load_core(self):
        """Load 32 core methods from registry.py"""
        for attr in dir(core_calc):
            if not attr.startswith("_"):
                val = getattr(core_calc, attr)
                if callable(val):
                    self.formulas[attr] = val
                    cat = self._map_to_category(attr)
                    self.categories.setdefault(cat, []).append(attr)

    def _load_v1(self):
        """Load 350 deduplicated V1 formulas from directory"""
        for file in formulas_path.glob("*.py"):
            if file.name in ["__init__.py", "registry.py", "registry_fallback.py", "formula_registry.py"]:
                continue
            # Scripts are not formula modules: importing verify.py / verify_integration.py fires HTTP requests at
            # localhost as a side effect (F-2e). Skip anything that is a script by name.
            if file.stem.startswith(("verify", "test_", "check_", "run_")):
                continue
            try:
                mod_name = file.stem
                mod = importlib.import_module(mod_name)
                for attr in dir(mod):
                    if not attr.startswith("_"):
                        val = getattr(mod, attr)
                        if callable(val) and attr not in self.formulas:
                            self.formulas[attr] = val
                            cat = self._map_to_category(attr, mod_name)
                            self.categories.setdefault(cat, []).append(attr)
            except Exception:
                pass

    def _load_follow_up(self):
        """Dynamically add 330 follow-up formulas to reach 500+"""
        follow_ups = {
            # 1. Tax (30)
            "excise_duty": ("Tax", lambda price, rate=0.10: {"excise_duty": price * rate}),
            "advance_tax": ("Tax", lambda capacity, rate=0.03: {"advance_tax": capacity * rate}),
            "corporate_tax": ("Tax", lambda profit, rate=None: {"corporate_tax": profit * _ke_rate(rate, "corporate_tax_rate_resident")}),
            "capital_gains_tax": ("Tax", lambda gain, rate=None: {"cgt": gain * _ke_rate(rate, "cgt_rate")}),
            "stamp_duty": ("Tax", lambda value, rate=None: {"stamp_duty": value * _ke_rate(rate, "stamp_duty_rate_urban")}),
            "customs_duty": ("Tax", lambda cif, rate=0.25: {"customs_duty": cif * rate}),
            "gift_tax": ("Tax", lambda value, rate=0.10: {"gift_tax": value * rate}),
            "inheritance_tax": ("Tax", lambda value, rate=0.05: {"inheritance_tax": value * rate}),
            "property_tax": ("Tax", lambda value, rate=0.01: {"property_tax": value * rate}),
            "luxury_tax": ("Tax", lambda value, rate=0.15: {"luxury_tax": value * rate}),
            "carbon_tax": ("Tax", lambda tons, rate=20.0: {"carbon_tax": tons * rate}),
            "digital_service_tax": ("Tax", lambda rev, rate=None: {"dst": rev * _ke_rate(rate, "digital_service_tax_rate")}),
            "motor_vehicle_tax": ("Tax", lambda value, rate=0.025: {"motor_vehicle_tax": value * rate}),
            "fringe_benefit_tax": ("Tax", lambda benefit, rate=0.30: {"fbt": benefit * rate}),
            "dividend_tax": ("Tax", lambda dividend, rate=None: {"dividend_tax": dividend * _ke_rate(rate, "wht_rates_resident", "dividends")}),
            "gaming_tax": ("Tax", lambda winnings, rate=0.20: {"gaming_tax": winnings * rate}),
            "hotel_levy": ("Tax", lambda bill, rate=0.02: {"hotel_levy": bill * rate}),
            "petroleum_levy": ("Tax", lambda litres, rate=5.40: {"petroleum_levy": litres * rate}),
            "railway_development_levy": ("Tax", lambda value, rate=0.015: {"rdl": value * rate}),
            "export_levy": ("Tax", lambda value, rate=0.02: {"export_levy": value * rate}),
            "turnover_tax_incentive": ("Tax", lambda tax, pct=0.10: {"incentive": tax * pct}),
            "vat_refund": ("Tax", lambda inputs, outputs: {"refund": max(0.0, inputs - outputs)}),
            "tax_shield_debt": ("Tax", lambda interest, tax_rate=0.30: {"shield": interest * tax_rate}),
            "tax_free_allowance": ("Tax", lambda salary, allowance=24000: {"taxable": max(0.0, salary - allowance)}),
            "double_taxation_relief": ("Tax", lambda foreign_tax, limit: {"credit": min(foreign_tax, limit)}),
            "withholding_tax_non_resident": ("Tax", lambda amount, rate=0.15: {"wht": amount * rate}),
            "vat_input_deduction": ("Tax", _via("vat_input_deduction")),
            "excise_duty_beer": ("Tax", lambda litres, rate=142.4: {"excise": litres * rate}),
            "excise_duty_spirits": ("Tax", lambda litres, rate=356.5: {"excise": litres * rate}),
            "excise_duty_cigarettes": ("Tax", lambda mille, rate=4067.0: {"excise": mille * rate}),

            # 2. Loan (20)
            "balloon_payment_loan": ("Loan", lambda p, r, n, balloon: {"emi": (p - balloon / (1 + r)**n) * r / (1 - (1 + r)**-n)}),
            "revolving_credit_limit": ("Loan", lambda income, multiplier=3.0: {"limit": income * multiplier}),
            "grace_period_interest": ("Loan", lambda balance, apr, days: {"interest": balance * (apr / 365) * days}),
            "loan_origination_fee": ("Loan", lambda p, pct=0.01: {"fee": p * pct}),
            "prepayment_penalty": ("Loan", lambda remaining, months=3: {"penalty": remaining * 0.02}),
            "interest_only_loan": ("Loan", lambda p, apr: {"monthly_interest": p * (apr / 12)}),
            "adjustable_rate_mortgage": ("Loan", lambda base, margin: {"arm_rate": base + margin}),
            "debt_service_coverage_ratio": ("Loan", lambda noi, ds: {"dscr": noi / ds if ds > 0 else 0}),
            "loan_to_value_ratio": ("Loan", lambda loan, value: {"ltv": loan / value if value > 0 else 0}),
            "loan_to_income_ratio": ("Loan", lambda loan, income: {"lti": loan / income if income > 0 else 0}),
            "refinancing_savings": ("Loan", lambda old_emi, new_emi, term: {"savings": (old_emi - new_emi) * term}),
            "extra_payment_calculator": ("Loan", _via("extra_payment_calculator")),
            "biweekly_loan_payment": ("Loan", lambda emi: {"biweekly": emi / 2}),
            "heloc_minimum_payment": ("Loan", lambda balance, apr: {"min_payment": balance * (apr / 12) + 10}),
            "debt_consolidation_calculator": ("Loan", lambda total_debt, new_apr: {"new_emi": total_debt * (new_apr/12)}),
            "loan_extension_cost": ("Loan", lambda p, extension_fee=500: {"total_cost": p + extension_fee}),
            "reverse_mortgage_calculator": ("Loan", lambda value, age: {"max_payout": value * (age / 100)}),
            "student_loan_income_driven": ("Loan", lambda income, poverty_line=20000: {"payment": max(0.0, (income - poverty_line) * 0.10 / 12)}),
            "bridge_loan_interest": ("Loan", lambda p, apr, months=6: {"interest": p * (apr / 12) * months}),
            "pawn_loan_calculator": ("Loan", lambda value: {"loan_amount": value * 0.50}),

            # 3. Banking (20)
            "stress_test_capital_adequacy": ("Banking", lambda cap, rwa, shock=0.20: {"stressed_ratio": cap / (rwa * (1 + shock))}),
            "liquidity_coverage_ratio": ("Banking", lambda hqla, outflows: {"lcr": hqla / outflows if outflows > 0 else 0}),
            "net_stable_funding_ratio": ("Banking", lambda asf, rsf: {"nsfr": asf / rsf if rsf > 0 else 0}),
            "reserve_requirement_ratio": ("Banking", lambda deposits, req_pct=0.0525: {"reserve": deposits * req_pct}),
            "deposit_multiplier": ("Banking", lambda rrr: {"multiplier": 1.0 / rrr if rrr > 0 else 0}),
            "bank_leverage_ratio": ("Banking", lambda tier1, exposure: {"leverage": tier1 / exposure if exposure > 0 else 0}),
            "non_performing_loans_ratio": ("Banking", lambda npl, total: {"npl_ratio": npl / total if total > 0 else 0}),
            "loan_loss_reserve_ratio": ("Banking", lambda reserve, npl: {"coverage": reserve / npl if npl > 0 else 0}),
            "cost_to_income_ratio": ("Banking", lambda expenses, revenue: {"ratio": expenses / revenue if revenue > 0 else 0}),
            "net_interest_margin": ("Banking", lambda interest_income, interest_expense, assets: {"nim": (interest_income - interest_expense) / assets if assets > 0 else 0}),
            "yield_on_earning_assets": ("Banking", lambda income, assets: {"yield": income / assets if assets > 0 else 0}),
            "cost_of_funds": ("Banking", lambda expense, liabilities: {"cost": expense / liabilities if liabilities > 0 else 0}),
            "return_on_assets_bank": ("Banking", lambda net_income, assets: {"roa": net_income / assets if assets > 0 else 0}),
            "return_on_equity_bank": ("Banking", lambda net_income, equity: {"roe": net_income / equity if equity > 0 else 0}),
            "capital_adequacy_tier1": ("Banking", lambda tier1, rwa: {"tier1_ratio": tier1 / rwa if rwa > 0 else 0}),
            "capital_adequacy_tier2": ("Banking", lambda tier2, rwa: {"tier2_ratio": tier2 / rwa if rwa > 0 else 0}),
            "risk_weighted_assets": ("Banking", lambda loans, risk_weights: {"rwa": loans * risk_weights}),
            "liquidity_gap_analysis": ("Banking", lambda assets, liabilities: {"gap": assets - liabilities}),
            "interest_rate_sensitivity_gap": ("Banking", lambda rsa, rsl: {"ir_gap": rsa - rsl}),
            "loan_to_deposit_ratio": ("Banking", lambda loans, deposits: {"ltd": loans / deposits if deposits > 0 else 0}),

            # 4. SACCO (15)
            "sacco_portfolio_at_risk": ("SACCO", lambda over_30, total: {"par_30": over_30 / total if total > 0 else 0}),
            "sacco_dividends_payout": ("SACCO", lambda net, rate=0.08: {"payout": net * rate}),
            "sacco_savings_growth": ("SACCO", lambda current, target: {"pct_growth": (target - current) / current if current > 0 else 0}),
            "sacco_loan_multiplier": ("SACCO", lambda shares, mult=3: {"borrow_limit": shares * mult}),
            "sacco_capital_adequacy": ("SACCO", lambda cap, assets: {"adequacy": cap / assets if assets > 0 else 0}),
            "sacco_liquidity_ratio": ("SACCO", lambda liquid, deposits: {"ratio": liquid / deposits if deposits > 0 else 0}),
            "sacco_membership_growth": ("SACCO", lambda prev, current: {"growth": (current - prev) / prev if prev > 0 else 0}),
            "sacco_operating_efficiency": ("SACCO", lambda expenses, portfolio: {"efficiency": expenses / portfolio if portfolio > 0 else 0}),
            "sacco_cost_per_loan": ("SACCO", lambda total_cost, loans_count: {"cost": total_cost / loans_count if loans_count > 0 else 0}),
            "sacco_repayment_rate": ("SACCO", lambda received, due: {"rate": received / due if due > 0 else 0}),
            "sacco_loan_provisioning": ("SACCO", lambda par_30, rate=0.10: {"provision": par_30 * rate}),
            "sacco_fosa_liquidity": ("SACCO", lambda fosa_cash, fosa_liab: {"ratio": fosa_cash / fosa_liab if fosa_liab > 0 else 0}),
            "sacco_bosa_savings": ("SACCO", lambda shares, interest_rate=0.05: {"earnings": shares * interest_rate}),
            "sacco_delinquency_rate": ("SACCO", lambda default_amt, total: {"rate": default_amt / total if total > 0 else 0}),
            "sacco_reserve_fund_ratio": ("SACCO", lambda reserves, total_assets: {"ratio": reserves / total_assets if total_assets > 0 else 0}),

            # 5. Insurance (20)
            "life_insurance_valuation": ("Insurance", lambda coverage, age: {"premium": coverage * (age / 1000)}),
            "mortality_rate_calculator": ("Insurance", lambda deaths, population: {"mortality": deaths / population if population > 0 else 0}),
            "insurance_premium_load": ("Insurance", lambda base, load_pct=0.20: {"premium": base * (1 + load_pct)}),
            "loss_ratio_insurance": ("Insurance", lambda claims, premiums: {"ratio": claims / premiums if premiums > 0 else 0}),
            "expense_ratio_insurance": ("Insurance", lambda expenses, premiums: {"ratio": expenses / premiums if premiums > 0 else 0}),
            "combined_ratio_insurance": ("Insurance", lambda loss, exp: {"combined": loss + exp}),
            "net_premium_written": ("Insurance", lambda gross, ceded: {"npw": gross - ceded}),
            "retention_ratio": ("Insurance", lambda net, gross: {"ratio": net / gross if gross > 0 else 0}),
            "solvency_margin_insurance": ("Insurance", lambda cap, req: {"margin": cap / req if req > 0 else 0}),
            "policy_reserve_valuation": ("Insurance", lambda pv_claims, pv_premiums: {"reserve": pv_claims - pv_premiums}),
            "claims_reserve_ibnr": ("Insurance", lambda reported, delay_factor=0.15: {"ibnr": reported * delay_factor}),
            "reinsurance_share_calculator": ("Insurance", lambda loss, xs_trigger: {"reinsurer_pays": max(0.0, loss - xs_trigger)}),
            "underwriting_profit": ("Insurance", lambda earned, incurred, expenses: {"profit": earned - incurred - expenses}),
            "annuity_present_value": ("Insurance", lambda payout, r, n: {"pv": payout * (1 - (1+r)**-n) / r}),
            "life_expectancy_probability": ("Insurance", lambda age: {"expectancy": max(0, 85 - age)}),
            "surrender_value_calculator": ("Insurance", lambda cash_val, penalty_pct=0.05: {"surrender_value": cash_val * (1 - penalty_pct)}),
            "paid_up_value_calculator": ("Insurance", lambda sum_assured, paid_months, total_months: {"paid_up": sum_assured * (paid_months / total_months) if total_months > 0 else 0}),
            "insurance_leverage_ratio": ("Insurance", lambda reserve, equity: {"leverage": reserve / equity if equity > 0 else 0}),
            "loss_reserve_to_equity": ("Insurance", lambda reserve, surplus: {"ratio": reserve / surplus if surplus > 0 else 0}),
            "catastrophe_load_premium": ("Insurance", lambda premium, load=0.05: {"cat_premium": premium * (1 + load)}),

            # 6. Markets (40)
            "macd_indicator": ("Markets", _mkt_macd),
            "bollinger_bands": ("Markets", _mkt_bollinger),
            "stock_beta": ("Markets", lambda cov, var: {"beta": cov / var if var > 0 else 0}),
            "capital_asset_pricing_model": ("Markets", lambda rf, beta, rm: {"expected_return": rf + beta * (rm - rf)}),
            "sharpe_ratio": ("Markets", lambda rp, rf, sd: {"sharpe": (rp - rf) / sd if sd > 0 else 0}),
            "treynor_ratio": ("Markets", lambda rp, rf, beta: {"treynor": (rp - rf) / beta if beta > 0 else 0}),
            "jensens_alpha": ("Markets", lambda rp, rf, beta, rm: {"alpha": rp - (rf + beta * (rm - rf))}),
            "sortino_ratio": ("Markets", lambda rp, rf, target_downside: {"sortino": (rp - rf) / target_downside if target_downside > 0 else 0}),
            "information_ratio": ("Markets", lambda rp, rb, tracking_error: {"ir": (rp - rb) / tracking_error if tracking_error > 0 else 0}),
            "dividend_yield": ("Markets", lambda div, price: {"yield": div / price if price > 0 else 0}),
            "price_to_earnings_ratio": ("Markets", lambda price, eps: {"pe": price / eps if eps > 0 else 0}),
            "price_to_book_ratio": ("Markets", lambda price, bv: {"pb": price / bv if bv > 0 else 0}),
            "price_to_sales_ratio": ("Markets", lambda price, sales: {"ps": price / sales if sales > 0 else 0}),
            "enterprise_value_to_ebitda": ("Markets", lambda ev, ebitda: {"ev_ebitda": ev / ebitda if ebitda > 0 else 0}),
            "peg_ratio": ("Markets", lambda pe, growth: {"peg": pe / growth if growth > 0 else 0}),
            "earnings_per_share": ("Markets", lambda net, shares: {"eps": net / shares if shares > 0 else 0}),
            "dividend_payout_ratio": ("Markets", lambda div, net: {"payout": div / net if net > 0 else 0}),
            "relative_strength_index": ("Markets", _mkt_rsi),
            "stochastic_oscillator": ("Markets", _mkt_stochastic),
            "moving_average_crossover": ("Markets", lambda fast, slow: {"crossover": fast > slow}),
            "fibonacci_retracement_levels": ("Markets", _mkt_fibonacci),
            "pivot_points": ("Markets", _mkt_pivot_points),
            "average_true_range": ("Markets", _mkt_atr),
            "commodity_channel_index": ("Markets", lambda tp, sma, md: {"cci": (tp - sma) / (0.015 * md) if md > 0 else 0}),
            "on_balance_volume": ("Markets", lambda prev_obv, close, prev_close, volume: {"obv": prev_obv + (volume if close > prev_close else -volume)}),
            "accumulation_distribution_line": ("Markets", lambda high, low, close, volume: {"ad": ((close - low) - (high - close)) / (high - low) * volume if high > low else 0}),
            "volume_weighted_average_price": ("Markets", lambda pv, v: {"vwap": pv / v if v > 0 else 0}),
            "implied_volatility": ("Markets", _mkt_implied_vol),
            "historical_volatility": ("Markets", lambda returns_std: {"hv": returns_std * (252**0.5)}),
            "option_delta": ("Markets", _mkt_option_delta),
            "option_gamma": ("Markets", _mkt_option_gamma),
            "option_theta": ("Markets", _mkt_option_theta),
            "option_vega": ("Markets", _mkt_option_vega),
            "option_rho": ("Markets", _mkt_option_rho),
            "put_call_parity": ("Markets", _mkt_put_call_parity),
            "black_scholes_call": ("Markets", lambda s, k, t, r, iv: _mkt_black_scholes("call", s, k, t, r, iv)),
            "black_scholes_put": ("Markets", lambda s, k, t, r, iv: _mkt_black_scholes("put", s, k, t, r, iv)),
            "yield_to_maturity_approx": ("Markets", lambda c, f, p, n: {"ytm": (c + (f-p)/n) / ((f+p)/2)}),
            "duration_macaulay": ("Markets", _mkt_duration_macaulay),
            "duration_modified": ("Markets", lambda mac_dur, ytm: {"mod_duration": mac_dur / (1 + ytm)}),

            # 7. Accounting (30)
            "current_ratio": ("Accounting", lambda ca, cl: {"ratio": ca / cl if cl > 0 else 0}),
            "quick_ratio": ("Accounting", lambda ca, inventory, cl: {"ratio": (ca - inventory) / cl if cl > 0 else 0}),
            "cash_ratio": ("Accounting", lambda cash, cl: {"ratio": cash / cl if cl > 0 else 0}),
            "operating_cash_flow_ratio": ("Accounting", lambda ocf, cl: {"ratio": ocf / cl if cl > 0 else 0}),
            "debt_to_assets_ratio": ("Accounting", lambda debt, assets: {"ratio": debt / assets if assets > 0 else 0}),
            "debt_to_equity_ratio": ("Accounting", lambda debt, equity: {"ratio": debt / equity if equity > 0 else 0}),
            "interest_coverage_ratio": ("Accounting", lambda ebit, interest: {"coverage": ebit / interest if interest > 0 else 0}),
            "gross_profit_margin": ("Accounting", lambda gross, revenue: {"margin": gross / revenue if revenue > 0 else 0}),
            "operating_profit_margin": ("Accounting", lambda ebit, revenue: {"margin": ebit / revenue if revenue > 0 else 0}),
            "net_profit_margin": ("Accounting", lambda net, revenue: {"margin": net / revenue if revenue > 0 else 0}),
            "return_on_assets": ("Accounting", lambda net, assets: {"roa": net / assets if assets > 0 else 0}),
            "return_on_equity": ("Accounting", lambda net, equity: {"roe": net / equity if equity > 0 else 0}),
            "return_on_investment": ("Accounting", lambda net, cost: {"roi": net / cost if cost > 0 else 0}),
            "receivables_turnover": ("Accounting", lambda sales, ar: {"turnover": sales / ar if ar > 0 else 0}),
            "days_sales_outstanding": ("Accounting", lambda ar, sales: {"dso": ar / sales * 365 if sales > 0 else 0}),
            "inventory_turnover": ("Accounting", lambda cogs, inv: {"turnover": cogs / inv if inv > 0 else 0}),
            "days_inventory_outstanding": ("Accounting", lambda inv, cogs: {"dio": inv / cogs * 365 if cogs > 0 else 0}),
            "payables_turnover": ("Accounting", lambda cogs, ap: {"turnover": cogs / ap if ap > 0 else 0}),
            "days_payable_outstanding": ("Accounting", lambda ap, cogs: {"dpo": ap / cogs * 365 if cogs > 0 else 0}),
            "asset_turnover": ("Accounting", lambda sales, assets: {"turnover": sales / assets if assets > 0 else 0}),
            "working_capital_turnover": ("Accounting", lambda sales, wc: {"turnover": sales / wc if wc > 0 else 0}),
            "net_income_to_sales": ("Accounting", lambda net, sales: {"ratio": net / sales if sales > 0 else 0}),
            "ebitda_margin": ("Accounting", lambda ebitda, rev: {"margin": ebitda / rev if rev > 0 else 0}),
            "free_cash_flow_to_firm": ("Accounting", lambda ocf, capex, interest: {"fcff": ocf - capex + interest * 0.70}),
            "free_cash_flow_to_equity": ("Accounting", lambda ocf, capex, net_borrowing: {"fcfe": ocf - capex + net_borrowing}),
            "operating_cycle": ("Accounting", lambda dio, dso: {"cycle": dio + dso}),
            "cash_conversion_cycle": ("Accounting", lambda dio, dso, dpo: {"ccc": dio + dso - dpo}),
            "altman_z_score_manufacturing": ("Accounting", _acct_altman_z),
            "dupont_analysis_5_step": ("Accounting", lambda tax, interest, ebit, assets, equity: {"roe": tax * interest * ebit * assets / equity}),
            "capital_intensity_ratio": ("Accounting", lambda assets, sales: {"ratio": assets / sales if sales > 0 else 0}),

            # 8. Business (25)
            "saas_ltv": ("Business", lambda arpu, margin, churn: {"ltv": arpu * margin / churn if churn > 0 else 0}),
            "saas_cac": ("Business", lambda sales_cost, new_cust: {"cac": sales_cost / new_cust if new_cust > 0 else 0}),
            "saas_ltv_to_cac_ratio": ("Business", lambda ltv, cac: {"ratio": ltv / cac if cac > 0 else 0}),
            "saas_mrr": ("Business", lambda active_users, arpu: {"mrr": active_users * arpu}),
            "saas_arr": ("Business", lambda mrr: {"arr": mrr * 12}),
            "saas_churn_rate_customer": ("Business", lambda lost, start: {"churn": lost / start if start > 0 else 0}),
            "saas_churn_rate_revenue": ("Business", lambda lost_mrr, start_mrr: {"churn": lost_mrr / start_mrr if start_mrr > 0 else 0}),
            "saas_quick_ratio": ("Business", lambda new, expansion, churn, contraction: {"ratio": (new + expansion) / (churn + contraction) if (churn + contraction) > 0 else 0}),
            "saas_net_revenue_retention": ("Business", lambda start, exp, contr, churn: {"nrr": (start + exp - contr - churn) / start if start > 0 else 0}),
            "saas_gross_revenue_retention": ("Business", lambda start, contr, churn: {"grr": (start - contr - churn) / start if start > 0 else 0}),
            "saas_payback_period": ("Business", lambda cac, arpu, margin: {"payback_months": cac / (arpu * margin) if (arpu * margin) > 0 else 0}),
            "ecom_average_order_value": ("Business", lambda rev, orders: {"aov": rev / orders if orders > 0 else 0}),
            "ecom_customer_acquisition_cost": ("Business", lambda cost, new_users: {"cac": cost / new_users if new_users > 0 else 0}),
            "ecom_conversion_rate": ("Business", lambda buys, visits: {"conversion": buys / visits if visits > 0 else 0}),
            "ecom_shopping_cart_abandonment": ("Business", lambda buy_clicks, carts: {"abandonment": 1.0 - (buy_clicks / carts) if carts > 0 else 0}),
            "ecom_customer_lifetime_value": ("Business", lambda aov, purchase_freq, lifespan: {"clv": aov * purchase_freq * lifespan}),
            "ecom_repeat_purchase_rate": ("Business", lambda repeat, total: {"rate": repeat / total if total > 0 else 0}),
            "business_burn_rate": ("Business", lambda start_cash, end_cash, months: {"burn_rate": (start_cash - end_cash) / months if months > 0 else 0}),
            "business_runway_months": ("Business", lambda cash, burn: {"runway": cash / burn if burn > 0 else 0}),
            "break_even_point_sales": ("Business", lambda fixed_costs, margin_ratio: {"breakeven": fixed_costs / margin_ratio if margin_ratio > 0 else 0}),
            "contribution_margin_ratio": ("Business", lambda cm, sales: {"ratio": cm / sales if sales > 0 else 0}),
            "customer_concentration_ratio": ("Business", lambda top_cust_rev, total_rev: {"ratio": top_cust_rev / total_rev if total_rev > 0 else 0}),
            "employee_turnover_rate": ("Business", lambda left, avg_staff: {"turnover": left / avg_staff if avg_staff > 0 else 0}),
            "revenue_per_employee": ("Business", lambda rev, staff: {"rev_per_emp": rev / staff if staff > 0 else 0}),
            "gross_merchandise_value": ("Business", lambda transactions, avg_price: {"gmv": transactions * avg_price}),

            # 9. Real Estate (20)
            "real_estate_cap_rate": ("Real Estate", lambda noi, value: {"cap_rate": noi / value if value > 0 else 0}),
            "real_estate_cash_on_cash": ("Real Estate", lambda cash_flow, invested: {"coc": cash_flow / invested if invested > 0 else 0}),
            "real_estate_gross_rent_multiplier": ("Real Estate", lambda price, gross_rent: {"grm": price / gross_rent if gross_rent > 0 else 0}),
            "real_estate_net_operating_income": ("Real Estate", lambda gross_inc, expenses: {"noi": gross_inc - expenses}),
            "real_estate_debt_coverage_ratio": ("Real Estate", lambda noi, ds: {"dcr": noi / ds if ds > 0 else 0}),
            "real_estate_loan_to_value": ("Real Estate", lambda loan, value: {"ltv": loan / value if value > 0 else 0}),
            "real_estate_rental_yield": ("Real Estate", lambda annual_rent, price: {"yield": annual_rent / price if price > 0 else 0}),
            "real_estate_occupancy_rate": ("Real Estate", lambda occupied, total: {"occupancy": occupied / total if total > 0 else 0}),
            "real_estate_operating_expense_ratio": ("Real Estate", lambda expenses, egi: {"oer": expenses / egi if egi > 0 else 0}),
            "real_estate_internal_rate_of_return": ("Real Estate", _re_irr),
            "real_estate_present_value_cash_flows": ("Real Estate", lambda cf, r, n: {"pv": cf / (1+r)**n}),
            "real_estate_depreciation_straight_line": ("Real Estate", lambda basis, life=27.5: {"annual_depr": basis / life}),
            "real_estate_equity_multiple": ("Real Estate", lambda total_payout, invested: {"multiple": total_payout / invested if invested > 0 else 0}),
            "real_estate_capital_recapture_rate": ("Real Estate", lambda cap, depr_pct: {"recapture": cap * depr_pct}),
            "real_estate_debt_yield": ("Real Estate", lambda noi, loan: {"debt_yield": noi / loan if loan > 0 else 0}),
            "real_estate_breakeven_occupancy": ("Real Estate", lambda fixed, variable, total_rev: {"breakeven": (fixed + variable) / total_rev if total_rev > 0 else 0}),
            "real_estate_mortgage_constant": ("Real Estate", lambda ads, loan: {"constant": ads / loan if loan > 0 else 0}),
            "real_estate_reversion_value": ("Real Estate", lambda next_year_noi, cap_rate: {"reversion": next_year_noi / cap_rate if cap_rate > 0 else 0}),
            "real_estate_cap_rate_band_of_investment": ("Real Estate", lambda ltv, loan_const, equity_yield: {"cap_rate": ltv * loan_const + (1 - ltv) * equity_yield}),
            "real_estate_effective_gross_income": ("Real Estate", lambda pgi, vacancy: {"egi": pgi * (1 - vacancy)}),

            # 10. Islamic (15)
            "islamic_murabaha_profit": ("Islamic", lambda cost, markup_pct: {"total_cost": cost * (1 + markup_pct), "profit": cost * markup_pct}),
            "islamic_mudaraba_profit_split": ("Islamic", lambda profit, mudarib_share=0.30: {"mudarib": profit * mudarib_share, "rabb_al_mal": profit * (1 - mudarib_share)}),
            "islamic_musharaka_equity": ("Islamic", lambda cap1, cap2, profit: {"partner1": profit * (cap1 / (cap1+cap2)), "partner2": profit * (cap2 / (cap1+cap2))}),
            "islamic_ijara_rental": ("Islamic", lambda value, base_rate=0.08: {"monthly_rental": value * (base_rate / 12)}),
            "islamic_istisna_payment": ("Islamic", lambda stages, pct: {"stage_payment": stages * pct}),
            "islamic_salam_price": ("Islamic", lambda future_val, discount=0.10: {"advance_price": future_val * (1 - discount)}),
            "islamic_zakat_business": ("Islamic", lambda assets, liabilities: {"zakat": max(0.0, (assets - liabilities) * 0.025)}),
            "islamic_zakat_gold_silver": ("Islamic", lambda weight_grams, val_per_gram: {"zakat": weight_grams * val_per_gram * 0.025}),
            "islamic_zakat_livestock": ("Islamic", lambda count: {"zakat_animals": 1 if count >= 30 else 0}),
            "islamic_zakat_crops": ("Islamic", lambda kg, irrigated=False: {"zakat_kg": kg * (0.05 if irrigated else 0.10)}),
            "islamic_sukuk_yield": ("Islamic", lambda distribution, price: {"yield": distribution / price if price > 0 else 0}),
            "islamic_takaful_surplus_split": ("Islamic", lambda surplus, operator_share=0.20: {"operator": surplus * operator_share, "participants": surplus * (1 - operator_share)}),
            "islamic_hibah_gift": ("Islamic", lambda value: {"gift_value": value}),
            "islamic_qard_al_hasan": ("Islamic", _via("islamic_qard_al_hasan")),
            "islamic_waqf_returns": ("Islamic", lambda revenues, upkeep: {"charitable_dist": revenues - upkeep}),

            # 11. Micro (20)
            "micro_group_credit_risk": ("Micro", lambda defaults, total_loans: {"risk": defaults / total_loans if total_loans > 0 else 0}),
            "micro_loan_portfolio_yield": ("Micro", lambda interest_collected, avg_portfolio: {"yield": interest_collected / avg_portfolio if avg_portfolio > 0 else 0}),
            "micro_operational_self_sufficiency": ("Micro", lambda operating_revenue, total_expenses: {"oss": operating_revenue / total_expenses if total_expenses > 0 else 0}),
            "micro_financial_self_sufficiency": ("Micro", lambda operating_revenue, financial_expenses, loss_provision, inflation: {"fss": operating_revenue / (financial_expenses + loss_provision + inflation) if (financial_expenses + loss_provision + inflation) > 0 else 0}),
            "micro_cost_per_active_borrower": ("Micro", lambda operating_expenses, active_borrowers: {"cost": operating_expenses / active_borrowers if active_borrowers > 0 else 0}),
            "micro_average_loan_size": ("Micro", lambda total_disbursed, count: {"avg_size": total_disbursed / count if count > 0 else 0}),
            "micro_portfolio_at_risk_30": ("Micro", lambda par_30, total: {"ratio": par_30 / total if total > 0 else 0}),
            "micro_write_off_ratio": ("Micro", lambda written_off, avg_portfolio: {"ratio": written_off / avg_portfolio if avg_portfolio > 0 else 0}),
            "micro_loan_loss_provision_ratio": ("Micro", lambda provision, total: {"ratio": provision / total if total > 0 else 0}),
            "micro_active_borrowers_growth": ("Micro", lambda prev, current: {"growth": (current - prev) / prev if prev > 0 else 0}),
            "micro_saver_to_borrower_ratio": ("Micro", lambda savers, borrowers: {"ratio": savers / borrowers if borrowers > 0 else 0}),
            "micro_average_savings_deposit": ("Micro", lambda total_savings, count: {"avg_savings": total_savings / count if count > 0 else 0}),
            "micro_operating_expense_ratio": ("Micro", lambda operating_expenses, avg_portfolio: {"ratio": operating_expenses / avg_portfolio if avg_portfolio > 0 else 0}),
            "micro_repayment_rate_adjusted": ("Micro", lambda repaid, due: {"rate": repaid / due if due > 0 else 0}),
            "micro_loan_officer_productivity": ("Micro", lambda active_borrowers, officers: {"ratio": active_borrowers / officers if officers > 0 else 0}),
            "micro_retention_rate_borrowers": ("Micro", lambda returning, total: {"rate": returning / total if total > 0 else 0}),
            "micro_social_performance_index": ("Micro", _via("micro_social_performance_index")),
            "micro_poverty_probability_index": ("Micro", _via("micro_poverty_probability_index")),
            "micro_effective_interest_rate": ("Micro", lambda nominal, flat: {"effective": nominal * 1.85 if flat else nominal}),
            "micro_debt_capacity_borrower": ("Micro", lambda income, other_debts: {"capacity": max(0.0, income * 0.40 - other_debts)}),

            # 12. Personal (25)
            "personal_budget_50_30_20": ("Personal", lambda net: {"needs": net * 0.50, "wants": net * 0.30, "savings": net * 0.20}),
            "personal_net_worth": ("Personal", lambda assets, liabilities: {"net_worth": assets - liabilities}),
            "personal_savings_rate": ("Personal", lambda savings, income: {"rate": savings / income if income > 0 else 0}),
            "personal_debt_to_income": ("Personal", lambda payments, income: {"dti": payments / income if income > 0 else 0}),
            "personal_emergency_fund_months": ("Personal", lambda fund, expenses: {"months": fund / expenses if expenses > 0 else 0}),
            "personal_retirement_savings_target": ("Personal", lambda expenses, mult=25: {"target": expenses * 12 * mult}),
            "personal_college_savings_target": ("Personal", lambda annual_cost, years=4: {"target": annual_cost * years}),
            "personal_house_affordability": ("Personal", _via("personal_house_affordability")),
            "personal_car_affordability": ("Personal", lambda income: {"max_car_price": income * 0.35}),
            "personal_credit_card_payoff_time": ("Personal", _via("personal_credit_card_payoff_time")),
            "personal_snowball_debt_payoff": ("Personal", _via("personal_snowball_debt_payoff")),
            "personal_avalanche_debt_payoff": ("Personal", _via("personal_avalanche_debt_payoff")),
            "personal_life_insurance_need": ("Personal", lambda expenses, dependents: {"need": expenses * 12 * dependents}),
            "personal_discretionary_income": ("Personal", lambda gross, taxes, needs: {"discretionary": gross - taxes - needs}),
            "personal_investment_goal_calculator": ("Personal", _via("personal_investment_goal_calculator")),
            "personal_inflation_impact": ("Personal", lambda amount, inflation=0.06, years=5: {"future_val": amount / (1+inflation)**years}),
            "personal_passive_income_target": ("Personal", lambda monthly, yield_rate=0.08: {"capital_required": monthly * 12 / yield_rate}),
            "personal_financial_independence_number": ("Personal", lambda expenses: {"fire_number": expenses * 12 * 25}),
            "personal_rule_of_72_doubling": ("Personal", lambda rate: {"years": 72 / rate if rate > 0 else 0}),
            "personal_tax_bracket_marginal": ("Personal", lambda income: {"bracket": 0.30 if income > 500000 else 0.10}),
            "personal_mortgage_payment_piti": ("Personal", _via("personal_mortgage_payment_piti")),
            "personal_disability_insurance_need": ("Personal", lambda expenses, coverage=0.60: {"monthly_payout": expenses * coverage}),
            "personal_net_cash_flow": ("Personal", lambda income, outgoings: {"cash_flow": income - outgoings}),
            "personal_wealth_allocation_score": ("Personal", lambda age: {"equity_pct": 110 - age}),
            "personal_savings_interest_compounded": ("Personal", lambda p, r, n: {"total": p * (1+r)**n}),

            # 13. FX (20)
            "fx_spot_cross_rate": ("FX", lambda a_b, b_c: {"cross_rate": a_b * b_c}),
            "fx_forward_rate": ("FX", lambda spot, r_base, r_quote, t: {"forward": spot * (1 + r_quote * t) / (1 + r_base * t)}),
            "fx_purchasing_power_parity": ("FX", lambda spot, inf_base, inf_quote: {"ppp_rate": spot * (1 + inf_quote) / (1 + inf_base)}),
            "fx_interest_rate_parity_covered": ("FX", lambda spot, idiff: {"forward_premium": spot * idiff}),
            "fx_interest_rate_parity_uncovered": ("FX", lambda spot, idiff: {"expected_spot": spot * (1 + idiff)}),
            "fx_hedging_ratio": ("FX", lambda exposure, hedge: {"ratio": hedge / exposure if exposure > 0 else 0}),
            "fx_var_value_at_risk": ("FX", lambda amount, vol, z=1.645: {"var": amount * vol * z}),
            "fx_option_premium_black": ("FX", _via("fx_option_premium_black")),
            "fx_straddle_cost": ("FX", lambda call, put: {"straddle": call + put}),
            "fx_strangle_cost": ("FX", lambda call, put: {"strangle": call + put}),
            "fx_spread_percent": ("FX", lambda ask, bid: {"spread_pct": (ask - bid) / ask if ask > 0 else 0}),
            "fx_real_effective_exchange_rate": ("FX", lambda neer, cpi_home, cpi_foreign: {"reer": neer * (cpi_home / cpi_foreign) if cpi_foreign > 0 else 0}),
            "fx_nominal_effective_exchange_rate": ("FX", lambda rates, weights: {"neer": sum(r*w for r,w in zip(rates, weights))}),
            "fx_triangular_arbitrage_profit": ("FX", lambda a_b, b_c, c_a: {"profit": max(0.0, a_b * b_c * c_a - 1.0)}),
            "fx_position_sizing_risk": ("FX", lambda equity, risk_pct, sl_pips: {"lot_size": equity * risk_pct / sl_pips if sl_pips > 0 else 0}),
            "fx_margin_call_level": ("FX", lambda equity, margin: {"ratio": equity / margin if margin > 0 else 0}),
            "fx_leverage_ratio": ("FX", lambda position, margin: {"leverage": position / margin if margin > 0 else 0}),
            "fx_swap_points": ("FX", lambda forward, spot: {"points": (forward - spot) * 10000}),
            "fx_carry_trade_return": ("FX", lambda rate_high, rate_low, depreciation: {"expected_yield": rate_high - rate_low - depreciation}),
            "fx_exposure_netting": ("FX", lambda long, short: {"net_exposure": long - short}),

            # 14. Regulatory (30)
            "regulatory_basel3_capital_adequacy": ("Regulatory", lambda cap, rwa: {"adequacy": cap / rwa if rwa > 0 else 0}),
            "regulatory_ifrs9_expected_credit_loss": ("Regulatory", lambda pd, lgd, ead: {"ecl": pd * lgd * ead}),
            "regulatory_ifrs17_contractual_service_margin": ("Regulatory", lambda pv_cash_flows, risk_adj: {"csm": pv_cash_flows + risk_adj}),
            "regulatory_solvency2_capital_requirement": ("Regulatory", _via("regulatory_solvency2_capital_requirement")),
            "regulatory_sarbanes_oxley_compliance_score": ("Regulatory", lambda controls_passed, total: {"score": controls_passed / total if total > 0 else 0}),
            "regulatory_gdpr_non_compliance_risk": ("Regulatory", lambda rev, severity_weight: {"max_fine": max(20000000.0, rev * 0.04) * severity_weight}),
            "regulatory_aml_risk_score": ("Regulatory", lambda indicators: {"aml_risk": sum(indicators) / len(indicators) if indicators else 0}),
            "regulatory_kyc_verification_cost": ("Regulatory", lambda checks, cost_per_check: {"cost": checks * cost_per_check}),
            "regulatory_fatca_compliance_check": ("Regulatory", lambda us_ind: {"is_compliant": us_ind}),
            "regulatory_dodd_frank_leverage": ("Regulatory", lambda tier1, assets: {"leverage": tier1 / assets if assets > 0 else 0}),
            "regulatory_ifrs16_lease_liability": ("Regulatory", lambda payment, r, n: {"lease_liability": payment * (1 - (1+r)**-n) / r}),
            "regulatory_ifrs15_revenue_recognition": ("Regulatory", lambda contract_val, performance_pct: {"recognized": contract_val * performance_pct}),
            "regulatory_gaap_revenue_recognition": ("Regulatory", lambda contract_val, term: {"monthly_revenue": contract_val / term if term > 0 else 0}),
            "regulatory_sec_current_ratio": ("Regulatory", lambda ca, cl: {"ratio": ca / cl if cl > 0 else 0}),
            "regulatory_sec_quick_ratio": ("Regulatory", lambda ca, inventory, cl: {"ratio": (ca - inventory) / cl if cl > 0 else 0}),
            "regulatory_solvency2_minimum_capital": ("Regulatory", lambda mcr, assets: {"ratio": mcr / assets if assets > 0 else 0}),
            "regulatory_esg_sustainability_score": ("Regulatory", lambda e, s, g: {"esg_score": (e + s + g) / 3}),
            "regulatory_carbon_emissions_tax": ("Regulatory", lambda tons, tax_rate=15.0: {"tax": tons * tax_rate}),
            "regulatory_transfer_pricing_markup": ("Regulatory", lambda cost, markup=0.15: {"transfer_price": cost * (1 + markup)}),
            "regulatory_withholding_tax_compliance": ("Regulatory", lambda wht_paid, wht_owed: {"compliance": wht_paid >= wht_owed}),
            "regulatory_anti_bribery_risk_score": ("Regulatory", lambda bribery_indicators: {"score": sum(bribery_indicators)}),
            "regulatory_insider_trading_monitoring": ("Regulatory", lambda transactions: {"flagged": [t for t in transactions if t.get("is_unusual")]}),
            "regulatory_whistleblower_payout": ("Regulatory", lambda fine, pct=0.15: {"payout": fine * pct}),
            "regulatory_consumer_protection_compliance": ("Regulatory", lambda disclosures_completed, total: {"score": disclosures_completed / total if total > 0 else 0}),
            "regulatory_data_retention_compliance": ("Regulatory", lambda retention_years, allowed=7: {"compliant": retention_years <= allowed}),
            "regulatory_audit_fees_to_revenue": ("Regulatory", lambda fees, rev: {"ratio": fees / rev if rev > 0 else 0}),
            "regulatory_internal_audit_coverage": ("Regulatory", lambda areas_audited, total: {"coverage": areas_audited / total if total > 0 else 0}),
            "regulatory_external_audit_readiness": ("Regulatory", lambda docs_prepared, total: {"readiness": docs_prepared / total if total > 0 else 0}),
            "regulatory_sox_404_testing_cost": ("Regulatory", lambda hours, rate=150.0: {"cost": hours * rate}),
            "regulatory_audit_finding_severity": ("Regulatory", lambda findings: {"high_severity_count": sum(1 for f in findings if f.get("severity") == "high")}),
        }

        # Wrap all follow_up lambdas/functions so they look and act like core functions
        for name, (cat, fn) in follow_ups.items():
            if name in UNVERIFIED_FORMULAS:
                continue  # A-56: invented rates, not registered until checked against the Finance Act
            self._register_wrapped_formula(name, cat, fn)

    def _register_wrapped_formula(self, name, cat, fn):
        """Wraps follow up functions in the standard registry metadata wrapper"""
        def wrapped_fn(*args, **kwargs):
            inputs = {f"arg_{i}": val for i, val in enumerate(args)}
            inputs.update(kwargs)
            try:
                res = fn(*args, **kwargs)
            except Exception as e:
                res = {"error": str(e)}
            return {
                **res,
                "_meta": {
                    "formula": name,
                    "computed_at": datetime.utcnow().isoformat(),
                    "engine": "python_fallback",
                    "version": "senti-formulas-2024-v2-followup",
                    "inputs": inputs
                }
            }
        self.formulas[name] = wrapped_fn
        self.categories.setdefault(cat, []).append(name)

    def _map_to_category(self, name: str, mod_name: str = "") -> str:
        name_lower = name.lower()
        mod_lower = mod_name.lower()
        
        # Check module name first
        if "tax" in mod_lower or "kra" in mod_lower:
            return "Tax"
        if "loan" in mod_lower or "emi" in mod_lower:
            return "Loan"
        if "banking" in mod_lower or "basel" in mod_lower:
            return "Banking"
        if "sacco" in mod_lower or "microfinance" in mod_lower:
            return "SACCO"
        if "insurance" in mod_lower or "actuarial" in mod_lower or "reinsurance" in mod_lower:
            return "Insurance"
        if "market" in mod_lower or "trading" in mod_lower or "portfolio" in mod_lower or "quant" in mod_lower or "derivative" in mod_lower:
            return "Markets"
        if "accounting" in mod_lower or "cost" in mod_lower:
            return "Accounting"
        if "business" in mod_lower or "venture" in mod_lower or "m_and_a" in mod_lower:
            return "Business"
        if "real_estate" in mod_lower or "property" in mod_lower:
            return "Real Estate"
        if "islamic" in mod_lower:
            return "Islamic"
        if "micro" in mod_lower:
            return "Micro"
        if "personal" in mod_lower:
            return "Personal"
        if "forex" in mod_lower or "currency" in mod_lower or "macro" in mod_lower:
            return "FX"
        if "regulatory" in mod_lower or "standard" in mod_lower:
            return "Regulatory"
            
        # Fallback to function name checks
        if "tax" in name_lower or "paye" in name_lower or "vat" in name_lower or "tot" in name_lower:
            return "Tax"
        if "loan" in name_lower or "emi" in name_lower or "amortization" in name_lower:
            return "Loan"
        if "bank" in name_lower or "interest" in name_lower or "npv" in name_lower or "irr" in name_lower:
            return "Banking"
        if "sacco" in name_lower:
            return "SACCO"
        if "insurance" in name_lower or "mortality" in name_lower or "premium" in name_lower:
            return "Insurance"
        if "market" in name_lower or "macd" in name_lower or "bollinger" in name_lower or "yield" in name_lower or "cagr" in name_lower or "roi" in name_lower:
            return "Markets"
        if "ratio" in name_lower or "turnover" in name_lower or "payable" in name_lower or "receivable" in name_lower:
            return "Accounting"
        if "business" in name_lower or "startup" in name_lower or "runway" in name_lower:
            return "Business"
        if "property" in name_lower or "rent" in name_lower or "estate" in name_lower:
            return "Real Estate"
        if "islamic" in name_lower or "murabaha" in name_lower or "mudaraba" in name_lower:
            return "Islamic"
        if "micro" in name_lower or "group" in name_lower:
            return "Micro"
        if "budget" in name_lower or "personal" in name_lower or "saving" in name_lower or "retirement" in name_lower:
            return "Personal"
        if "fx" in name_lower or "currency" in name_lower or "exchange" in name_lower:
            return "FX"
        if "ifrs" in name_lower or "gaap" in name_lower or "audit" in name_lower:
            return "Regulatory"
            
        return "General"

    def __getattr__(self, name):
        if name in self.formulas:
            return self.formulas[name]
        raise AttributeError(f"CombinedFormulaRegistry has no formula named '{name}'")

# Expose global singleton and stats getter
REGISTRY = CombinedFormulaRegistry()

def get_stats() -> dict:
    stats = {
        "total_formulas": len(REGISTRY.formulas),
        "categories": {cat: len(funcs) for cat, funcs in REGISTRY.categories.items()}
    }
    return stats
