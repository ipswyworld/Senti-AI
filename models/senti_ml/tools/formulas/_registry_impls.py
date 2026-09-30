"""
Real implementations for registry formulas that were fakes or logic bugs
(audit F-1b, FORMULA_INVENTORY_AND_FIXES.md).

Every function returns a dict and RAISES ValueError on bad input. The registry
wrapper turns that into {"error": ...}: a loud failure instead of the plausible-looking
constants and echoes these formulas used to return.

Deliberately all public names here are the formula names, and the module itself is
underscore-prefixed and reached through formula_registry._via(); nothing here is
auto-registered a second time by the registry's directory loader.

Conventions (matching neighbouring registry formulas):
  * `apr` / `rate` arguments are ANNUAL DECIMALS (0.24 = 24%). Values outside 0..1.5
    are rejected, because a percent (24) silently read as a decimal is a 2400% rate.
  * `r` in the loan formulas (balloon_payment_loan, extra_payment_calculator) is the
    PER-PERIOD rate and `n` counts periods, exactly like balloon_payment_loan.
"""
import math


# ----------------------------------------------------------------- helpers
def _annual_rate(r, name="rate"):
    if not 0 <= r <= 1.5:
        raise ValueError(f"{name} must be an annual rate as a decimal (0.24 for 24%), got {r}")
    return r


def _simulate_payoff(balance, i, payment, cap=100_000):
    """Exact amortisation with a smaller final payment. Returns (periods, total_interest)."""
    periods, interest = 0, 0.0
    while balance > 1e-9:
        periods += 1
        if periods > cap:
            raise ValueError("balance does not amortise with this payment")
        charge = balance * i
        interest += charge
        paid = min(payment, balance + charge)
        balance = balance + charge - paid
    return periods, interest


def _level_payment(principal, i, n):
    return principal / n if i == 0 else principal * i / (1 - (1 + i) ** -n)


def _norm_cdf(x):
    return 0.5 * (1 + math.erf(x / math.sqrt(2)))


# ----------------------------------------------------------------- Tax / Regulatory
def vat_input_deduction(purchase_vat, taxable_ratio=1.0):
    """Input VAT claimable when only part of a trader's supplies are taxable (apportionment).
    taxable_ratio = taxable supplies / total supplies. The default 1.0 (fully taxable trader)
    reproduces the old behaviour, which just echoed purchase_vat."""
    if purchase_vat < 0:
        raise ValueError("purchase_vat must be >= 0")
    if not 0 <= taxable_ratio <= 1:
        raise ValueError("taxable_ratio must be between 0 and 1")
    return {"deductible": purchase_vat * taxable_ratio, "non_deductible": purchase_vat * (1 - taxable_ratio)}


def regulatory_solvency2_capital_requirement(own_funds, scr):
    """Solvency II solvency ratio = eligible own funds / SCR; must be >= 100%."""
    if scr <= 0:
        raise ValueError("scr (solvency capital requirement) must be positive")
    ratio = own_funds / scr
    return {"scr_ratio": ratio, "surplus": own_funds - scr, "compliant": ratio >= 1.0}


# ----------------------------------------------------------------- Loan
def extra_payment_calculator(p, r, n, extra):
    """Effect of adding `extra` to every payment on a level-payment loan.
    p principal, r PER-PERIOD rate, n periods. The old body ignored `extra` entirely
    and always returned n * 0.8."""
    if p <= 0 or n <= 0 or r < 0 or extra < 0:
        raise ValueError("need p > 0, n > 0, r >= 0, extra >= 0")
    pay = _level_payment(p, r, n)
    new_pay = pay + extra
    if r == 0:
        new_n = p / new_pay
    else:
        new_n = -math.log(1 - r * p / new_pay) / math.log(1 + r)
    _, interest_new = _simulate_payoff(p, r, new_pay)
    interest_old = pay * n - p
    return {
        "new_n": new_n,
        "periods_saved": n - new_n,
        "payment": pay,
        "new_payment": new_pay,
        "interest_saved": interest_old - interest_new,
    }


# ----------------------------------------------------------------- Islamic
def islamic_qard_al_hasan(loan, installments=1):
    """Qard Hasan is an interest-free loan: repay exactly the principal. Adds the per-installment
    amount so a schedule is possible; repayment is unchanged."""
    if loan <= 0:
        raise ValueError("loan must be positive")
    if int(installments) != installments or installments < 1:
        raise ValueError("installments must be a whole number >= 1")
    return {"repayment": loan, "installment": loan / installments, "profit": 0.0}


# ----------------------------------------------------------------- Micro
def micro_social_performance_index(indicators):
    """Mean of the indicator scores (each 0-100), scaled to 0-1. The old body used
    len(indicators) / 100, so 50 zero scores beat 5 perfect ones."""
    scores = list(indicators)
    if not scores:
        raise ValueError("indicators must not be empty")
    if any(not 0 <= s <= 100 for s in scores):
        raise ValueError("each indicator score must be between 0 and 100")
    return {"spi": sum(scores) / len(scores) / 100}


def micro_poverty_probability_index(answers, scorecard=None):
    """Poverty Probability Index: sum the points for each survey answer, then look the score up
    in the country's score-to-probability table. There is no universal table; every country has
    its own published scorecard, so one MUST be supplied. (The old body returned 0.45 for anyone.)

    scorecard = {"points": {"q1": {"yes": 5, "no": 0}, ...},
                 "lookup": [{"min": 0, "max": 19, "probability": 0.80}, ...]}
    answers   = {"q1": "yes", ...}"""
    if not scorecard:
        raise ValueError("a country PPI scorecard is required (no default exists; scores are country-specific)")
    points, lookup = scorecard["points"], scorecard["lookup"]
    missing = [q for q in points if q not in answers]
    if missing:
        raise ValueError(f"missing answers for: {', '.join(missing)}")
    score = 0
    for q, options in points.items():
        if answers[q] not in options:
            raise ValueError(f"unknown answer {answers[q]!r} for question {q}")
        score += options[answers[q]]
    for band in lookup:
        if band["min"] <= score <= band["max"]:
            return {"score": score, "poverty_probability": band["probability"]}
    raise ValueError(f"score {score} falls outside every band in the scorecard lookup")


# ----------------------------------------------------------------- Personal
def personal_house_affordability(income, debt_service):
    """(income - existing debt service) * 3.5. Debt reduces the income that can be leveraged
    BEFORE the multiplier; the old code subtracted it from the resulting price.
    income and debt_service must be in the same period (annual, as the 3.5x rule assumes)."""
    if income < 0 or debt_service < 0:
        raise ValueError("income and debt_service must be >= 0")
    return {"max_house_price": max(0.0, (income - debt_service) * 3.5)}


def personal_credit_card_payoff_time(balance, rate, payment):
    """Months to clear a card. `rate` is the ANNUAL rate as a decimal. The old body ignored it
    (a 0% and a 30% card gave the same answer)."""
    if balance <= 0 or payment <= 0:
        raise ValueError("balance and payment must be positive")
    i = _annual_rate(rate) / 12
    if i > 0 and payment <= balance * i:
        raise ValueError("payment does not cover the monthly interest; the balance never falls")
    exact = balance / payment if i == 0 else -math.log(1 - i * balance / payment) / math.log(1 + i)
    months, interest = _simulate_payoff(balance, i, payment)
    return {"months": months, "months_exact": exact, "total_interest": interest}


def personal_investment_goal_calculator(target, p, r, n):
    """Monthly contribution needed to reach `target` in n months from a starting amount p at
    annual return r (decimal), contributions at month end. The old body ignored r and applied an
    unexplained 0.9 factor."""
    if n <= 0 or target < 0 or p < 0:
        raise ValueError("need n > 0, target >= 0, p >= 0")
    i = _annual_rate(r, "r") / 12
    grown = p * (1 + i) ** n
    need = target - grown
    if need <= 0:
        return {"monthly_needed": 0.0, "starting_amount_grows_to": grown}
    monthly = need / n if i == 0 else need * i / ((1 + i) ** n - 1)
    return {"monthly_needed": monthly, "starting_amount_grows_to": grown}


def personal_mortgage_payment_piti(principal, apr, tax, insurance, years=30):
    """Monthly PITI = principal-and-interest + property tax + insurance (tax and insurance as monthly
    amounts, as the old signature implied). The old body charged interest only, so the loan never
    amortised."""
    if principal <= 0 or years <= 0 or tax < 0 or insurance < 0:
        raise ValueError("need principal > 0, years > 0, tax >= 0, insurance >= 0")
    i = _annual_rate(apr, "apr") / 12
    pi = _level_payment(principal, i, years * 12)
    return {"piti": pi + tax + insurance, "principal_and_interest": pi}


def _debt_payoff(debts, monthly_budget, strategy):
    active = []
    for idx, d in enumerate(debts):
        bal, apr, mn = float(d["balance"]), float(d["apr"]), float(d["min_payment"])
        if bal <= 0 or mn < 0:
            raise ValueError(f"debt {idx + 1}: balance must be positive and min_payment >= 0")
        active.append({"i": idx, "name": d.get("name", f"debt_{idx + 1}"), "bal": bal,
                       "rate": _annual_rate(apr, "apr") / 12, "min": mn})
    if not active:
        raise ValueError("debts must not be empty")
    total_min = sum(d["min"] for d in active)
    budget = total_min if monthly_budget is None else float(monthly_budget)
    if budget + 1e-9 < total_min:
        raise ValueError(f"monthly_budget {budget} is below the sum of minimum payments {total_min}")

    if strategy == "snowball":      # smallest current balance first
        priority = lambda d: (d["bal"], -d["rate"], d["i"])
    else:                            # avalanche: highest interest rate first
        priority = lambda d: (-d["rate"], d["bal"], d["i"])

    months, interest_total, order = 0, 0.0, []
    while active:
        months += 1
        if months > 1200:
            raise ValueError("debts are not paid off within 100 years; the budget is too low")
        for d in active:
            charge = d["bal"] * d["rate"]
            d["bal"] += charge
            interest_total += charge
        pool = budget
        for d in active:                                    # minimums first
            pay = min(d["min"], d["bal"])
            d["bal"] -= pay
            pool -= pay
        for d in sorted(active, key=priority):              # everything left goes to the target debt
            if pool <= 1e-9:
                break
            pay = min(pool, d["bal"])
            d["bal"] -= pay
            pool -= pay
        for d in [d for d in active if d["bal"] <= 0.005]:
            order.append(d["name"])
            active.remove(d)
    return {"months": months, "total_interest": round(interest_total, 2), "payoff_order": order, "strategy": strategy}


def personal_snowball_debt_payoff(debts, monthly_budget=None):
    """debts = [{"balance": 1000, "apr": 0.20, "min_payment": 50, "name": "card"}, ...].
    Extra money goes to the SMALLEST balance first. monthly_budget defaults to the sum of minimums.
    The old body was len(debts) * 4 and never looked at the debts."""
    return _debt_payoff(debts, monthly_budget, "snowball")


def personal_avalanche_debt_payoff(debts, monthly_budget=None):
    """Same input; extra money goes to the HIGHEST interest rate first (minimises interest)."""
    return _debt_payoff(debts, monthly_budget, "avalanche")


# ----------------------------------------------------------------- FX
def fx_option_premium_black(spot, strike, t=None, vol=None, r_domestic=0.0, r_foreign=0.0, option_type="call"):
    """Black (1976) / Garman-Kohlhagen FX option premium on the forward
    F = spot * exp((r_domestic - r_foreign) * t). Volatility and time to expiry are required: the old
    body was |spot - strike| * 0.10 + 1.0 with no vol, time or rates."""
    if t is None or vol is None:
        raise ValueError("t (years to expiry) and vol (annualised volatility, decimal) are required")
    kind = str(option_type).lower()
    if kind not in ("call", "put"):
        raise ValueError("option_type must be 'call' or 'put'")
    if spot <= 0 or strike <= 0 or t <= 0 or vol <= 0:
        raise ValueError("spot, strike, t and vol must be positive")
    fwd = spot * math.exp((r_domestic - r_foreign) * t)
    df = math.exp(-r_domestic * t)
    d1 = (math.log(fwd / strike) + 0.5 * vol ** 2 * t) / (vol * math.sqrt(t))
    d2 = d1 - vol * math.sqrt(t)
    if kind == "call":
        premium = df * (fwd * _norm_cdf(d1) - strike * _norm_cdf(d2))
    else:
        premium = df * (strike * _norm_cdf(-d2) - fwd * _norm_cdf(-d1))
    return {"premium": premium, "forward": fwd}
