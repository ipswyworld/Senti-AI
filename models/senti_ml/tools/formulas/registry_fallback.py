import math
import random
from datetime import datetime

# TAX MODULE
# Queue A-30: these used to carry their own Kenya constants, and they had drifted from both engines (NSSF limits
# 6,000/18,000, ToT 3% from KES 500,000 a year, PAYE bands on gross pay with no deductible contributions, SHIF with
# no KES 300 minimum, unknown withholding types silently at 5%). They now delegate to ke_tax_kra, which reads the
# versioned rule packs the Rust engine compiles in (fee/jurisdictions/kenya/rules_*.json), and follow the Rust
# algorithms (fee/formulas/taxation/{paye,tot,vat}.rs, payroll/{nssf,sha}.rs). The output keys are unchanged.
# tests/regression/ke_shared_rates_cross_engine_check.py compares them with the Rust algorithm on every version.

def _kra():
    try:
        from . import ke_tax_kra
    except ImportError:  # loaded top-level (formulas folder on sys.path): import it as part of its package
        import importlib
        import sys
        from pathlib import Path
        tools_dir = str(Path(__file__).resolve().parents[1])
        if tools_dir not in sys.path:
            sys.path.append(tools_dir)
        ke_tax_kra = importlib.import_module("formulas.ke_tax_kra")
    return ke_tax_kra


def _r2(x: float) -> float:
    # Rust round_2: (x * 100).round() / 100, half away from zero
    return math.floor(abs(x) * 100.0 + 0.5) / 100.0 * (1 if x >= 0 else -1)


def paye_kenya_2024(gross_salary: float, as_of=None) -> dict:
    kra = _kra()
    pack = kra.select_pack("kenya", as_of)
    rules = pack["rules"]
    p = kra.paye_kenya_2024(gross_salary, as_of=as_of)
    nssf = _r2(kra._nssf_employee(gross_salary, rules))
    sha = _r2(kra._shif(gross_salary, rules))
    housing = _r2(gross_salary * rules["housing_levy_rate"])
    net_tax = p["net_tax"]
    net = gross_salary - net_tax - nssf - sha - housing
    effective = (net_tax / gross_salary * 100.0) if gross_salary > 0.0 else 0.0
    return {
        "gross_salary": gross_salary,
        "personal_relief": rules["personal_relief"],
        "nssf_deduction": nssf,
        "sha_deduction": sha,
        "housing_levy": housing,
        "taxable_income": p["taxable_pay"],
        "gross_tax": p["gross_tax"],
        "monthly_tax": net_tax,
        "net_salary": _r2(net),
        "effective_rate_percent": effective,
        "formula_version": pack["version"],
        "rule_version": pack["version"],
    }


def tot_kenya_2024(monthly_revenue: float, as_of=None) -> dict:
    """Rust TotFormula with annual_turnover = monthly x 12: outside the annual window no ToT, else monthly x rate."""
    pack = _kra().select_pack("kenya", as_of)
    rules = pack["rules"]
    lo, hi = rules["tot_band_min"], rules["tot_band_max"]
    annual_revenue = monthly_revenue * 12.0
    base = {"monthly_revenue": monthly_revenue, "annual_revenue": annual_revenue,
            "formula_version": pack["version"], "rule_version": pack["version"]}
    if annual_revenue < lo:
        return {**base, "applies": False, "monthly_tax": 0.0, "annual_tax": 0.0, "rate_percent": 0.0,
                "regime": "BELOW_TOT_THRESHOLD",
                "due_date_note": f"Revenue below KES {lo:,.0f}/year. No TOT."}
    if hi is not None and annual_revenue > hi:
        return {**base, "applies": False, "monthly_tax": 0.0, "annual_tax": 0.0, "rate_percent": 0.0,
                "regime": "ABOVE_TOT_THRESHOLD_USE_CORPORATE",
                "due_date_note": f"Revenue above KES {hi:,.0f}/year. Income tax applies instead."}
    monthly_tax = _r2(monthly_revenue * rules["tot_rate"])
    return {**base, "applies": True, "monthly_tax": monthly_tax, "annual_tax": _r2(monthly_tax * 12.0),
            "rate_percent": rules["tot_rate"] * 100.0, "regime": "TURNOVER_TAX",
            "due_date_note": "Pay by 20th of next month via KRA iTax."}


def vat_kenya(amount: float, vat_inclusive: bool, as_of=None) -> dict:
    pack = _kra().select_pack("kenya", as_of)
    rate = pack["rules"]["vat_standard_rate"]
    if vat_inclusive:
        net = _r2(amount / (1.0 + rate))
        vat = _r2(amount - net)
        gross = amount
    else:
        vat = _r2(amount * rate)    # Rust vat_kenya: VAT-exclusive amount
        net = amount
        gross = _r2(amount + vat)
    return {
        "net_amount": net,
        "vat_amount": vat,
        "gross_amount": gross,
        "rate_percent": rate * 100.0,
        "rule_version": pack["version"],
    }


def withholding_tax(amount: float, payment_type: str, is_resident: bool, as_of=None) -> dict:
    """Rates from the rule pack (ke_tax_kra.withholding_tax_kenya). An unknown payment type raises ValueError; it
    used to be withheld at 5% without saying so."""
    r = _kra().withholding_tax_kenya(amount, payment_type, as_of=as_of, resident=is_resident)
    rate = float(r["wht_rate"].rstrip("%")) / 100.0
    tax = amount * rate
    return {
        "gross_amount": amount,
        "tax_rate_percent": rate * 100.0,
        "withholding_tax": tax,
        "net_amount": amount - tax,
        "rule_version": r["rule_version"],
    }


def nssf_kenya_2024(gross_salary: float, as_of=None) -> dict:
    kra = _kra()
    pack = kra.select_pack("kenya", as_of)
    ded = _r2(kra._nssf_employee(max(gross_salary, 0.0), pack["rules"]))
    return {
        "gross_salary": gross_salary,
        "nssf_deduction": ded,
        "employer_contribution": ded,
        "total_contribution": ded * 2.0,
        "rule_version": pack["version"],
    }


def sha_kenya_2024(gross_salary: float, as_of=None) -> dict:
    """SHIF with its KES 300 minimum; refused (RuleNotApplicableError, NO_RULE) before 1 Oct 2024."""
    r = _kra().calc_shif_deduction(gross_salary, as_of=as_of)
    return {
        "gross_salary": gross_salary,
        "sha_deduction": r["shif_deduction"],
        "rule_version": r["rule_version"],
    }


def housing_levy_kenya(gross_salary: float, as_of=None) -> dict:
    pack = _kra().select_pack("kenya", as_of)
    ded = _r2(gross_salary * pack["rules"]["housing_levy_rate"])
    return {
        "gross_salary": gross_salary,
        "housing_levy": ded,
        "employer_contribution": ded,
        "total_levy": ded * 2.0,
        "rule_version": pack["version"],
    }

# INTEREST MODULE
def simple_interest(principal: float, rate_percent: float, time_years: float) -> dict:
    interest = principal * (rate_percent / 100.0) * time_years
    return {
        "principal": principal,
        "rate_percent": rate_percent,
        "time_years": time_years,
        "interest_earned": interest,
        "total_balance": principal + interest
    }

def compound_interest(principal: float, rate_percent: float, time_years: float, compounds_per_year: int) -> dict:
    r = rate_percent / 100.0
    n = compounds_per_year
    t = time_years
    balance = principal * ((1.0 + r/n) ** (n * t))
    interest = balance - principal
    return {
        "principal": principal,
        "rate_percent": rate_percent,
        "time_years": time_years,
        "compounds_per_year": compounds_per_year,
        "interest_earned": interest,
        "total_balance": balance
    }

def loan_emi(principal: float, annual_rate_percent: float, tenure_months: int) -> dict:
    if annual_rate_percent == 0.0:
        emi = principal / tenure_months
        return {
            "principal": principal,
            "annual_rate_percent": 0.0,
            "tenure_months": tenure_months,
            "monthly_emi": emi,
            "total_payment": principal,
            "total_interest": 0.0,
            "first_month_interest": 0.0,
            "first_month_principal": emi
        }
    r = annual_rate_percent / 100.0 / 12.0
    n = float(tenure_months)
    factor = (1.0 + r) ** n
    emi = principal * r * factor / (factor - 1.0)
    total = emi * n
    total_interest = total - principal
    return {
        "principal": principal,
        "annual_rate_percent": annual_rate_percent,
        "tenure_months": tenure_months,
        "monthly_emi": emi,
        "total_payment": total,
        "total_interest": total_interest,
        "first_month_interest": principal * r,
        "first_month_principal": emi - principal * r
    }

def reducing_balance_schedule(principal: float, annual_rate_percent: float, tenure_months: int) -> list:
    r = annual_rate_percent / 100.0 / 12.0
    n = float(tenure_months)
    if r == 0.0:
        emi = principal / n
    else:
        factor = (1.0 + r) ** n
        emi = principal * r * factor / (factor - 1.0)
    
    rows = []
    balance = principal
    for month in range(1, tenure_months + 1):
        interest = balance * r
        principal_paid = emi - interest
        closing = max(0.0, balance - principal_paid)
        rows.append({
            "month": month,
            "opening_balance": balance,
            "emi": emi,
            "interest": interest,
            "principal": principal_paid,
            "closing_balance": closing
        })
        balance = closing
    return rows

def effective_annual_rate(nominal_rate_percent: float, compounds_per_year: int) -> float:
    r = nominal_rate_percent / 100.0
    n = compounds_per_year
    ear = ((1.0 + r/n) ** n) - 1.0
    return ear * 100.0

# INVESTMENT MODULE
def npv(discount_rate_percent: float, initial_investment: float, cash_flows: list) -> float:
    r = discount_rate_percent / 100.0
    npv_val = -initial_investment
    for t, cf in enumerate(cash_flows, 1):
        npv_val += cf / ((1.0 + r) ** t)
    return npv_val

def irr(initial_investment: float, cash_flows: list) -> float:
    r = 0.1
    for _ in range(100):
        val = -initial_investment
        deriv = 0.0
        for t, cf in enumerate(cash_flows, 1):
            val += cf / ((1.0 + r) ** t)
            deriv -= t * cf / ((1.0 + r) ** (t + 1))
        if abs(val) < 1e-6 or deriv == 0.0:
            break
        r -= val / deriv
    return r * 100.0

def roi(gain: float, cost: float) -> float:
    if cost == 0.0:
        raise ValueError("Cost cannot be zero")
    return (gain - cost) / cost * 100.0

def cagr(start_value: float, end_value: float, years: float) -> float:
    if start_value <= 0.0 or end_value <= 0.0 or years <= 0.0:
        return 0.0
    return ((end_value / start_value) ** (1.0 / years) - 1.0) * 100.0

def rule_of_72(annual_rate_percent: float) -> float:
    if annual_rate_percent <= 0.0:
        raise ValueError("Rate must be positive")
    return 72.0 / annual_rate_percent

def tbill_yield(face_value: float, purchase_price: float, days_to_maturity: int) -> float:
    if purchase_price == 0.0 or days_to_maturity == 0:
        return 0.0
    disc = (face_value - purchase_price) / purchase_price
    ann = disc * (365.0 / days_to_maturity)
    return ann * 100.0

def monte_carlo_projection(initial_value: float, annual_return_percent: float, annual_volatility_percent: float, years: int, simulations: int = 1000) -> dict:
    random.seed(42)
    r = annual_return_percent / 100.0
    vol = annual_volatility_percent / 100.0
    t = float(years)
    
    final_values = []
    for _ in range(simulations):
        w_t = random.normalvariate(0, 1) * math.sqrt(t)
        s_t = initial_value * math.exp((r - 0.5 * (vol ** 2)) * t + vol * w_t)
        final_values.append(s_t)
        
    final_values.sort()
    p10 = final_values[int(simulations * 0.1)]
    p50 = final_values[int(simulations * 0.5)]
    p90 = final_values[int(simulations * 0.9)]
    
    profits = sum(1 for v in final_values if v > initial_value)
    prob_profit = (profits / simulations) * 100.0
    
    return {
        "initial_value": initial_value,
        "percentile_10": p10,
        "percentile_50": p50,
        "percentile_90": p90,
        "probability_profit_percent": prob_profit
    }

# BUSINESS MODULE
def gross_profit_margin(revenue: float, cogs: float) -> float:
    if revenue == 0.0:
        return 0.0
    return (revenue - cogs) / revenue * 100.0

def breakeven_units(fixed_costs: float, price_per_unit: float, variable_cost_per_unit: float) -> float:
    contrib = price_per_unit - variable_cost_per_unit
    if contrib <= 0.0:
        raise ValueError("Price must exceed variable cost")
    return fixed_costs / contrib

def working_capital(current_assets: float, current_liabilities: float) -> dict:
    wc = current_assets - current_liabilities
    ratio = current_assets / current_liabilities if current_liabilities > 0 else 0.0
    return {
        "working_capital": wc,
        "current_ratio": ratio
    }

def cash_conversion_cycle(days_inventory: float, days_receivable: float, days_payable: float) -> float:
    return days_inventory + days_receivable - days_payable

def business_valuation(annual_revenue: float, annual_profit: float, total_assets: float, total_liabilities: float, industry: str, years_operating: int) -> dict:
    mult = 3.0
    if "tech" in industry.lower():
        mult = 5.0
    elif "retail" in industry.lower():
        mult = 2.0
    val_rev = annual_revenue * (mult * 0.5)
    val_prof = annual_profit * mult
    net_assets = total_assets - total_liabilities
    est_val = (val_rev + val_prof + net_assets) / 3.0
    return {
        "revenue_valuation": val_rev,
        "profit_valuation": val_prof,
        "net_assets_valuation": net_assets,
        "estimated_valuation": est_val
    }

def debt_to_equity(total_debt: float, equity: float) -> float:
    if equity == 0.0:
        raise ValueError("Equity cannot be zero")
    return total_debt / equity

# PERSONAL MODULE
def emergency_fund_target(monthly_expenses: float, income_stability: str) -> dict:
    months = 6
    if income_stability == "stable":
        months = 3
    elif income_stability == "variable":
        months = 6
    elif income_stability == "irregular":
        months = 9
    return {
        "target_amount": monthly_expenses * months,
        "months_coverage": months,
        "income_stability": income_stability
    }

def retirement_number(annual_expenses: float) -> dict:
    corpus = annual_expenses * 25.0
    withdrawal = corpus * 0.04 / 12.0
    return {
        "target_corpus": corpus,
        "monthly_withdrawal": withdrawal,
        "withdrawal_rate_percent": 4.0
    }

def savings_rate(income: float, expenses: float) -> float:
    if income == 0.0:
        return 0.0
    return max(0.0, (income - expenses) / income * 100.0)

def debt_to_income_ratio(monthly_debt_payments: float, gross_monthly_income: float) -> float:
    if gross_monthly_income == 0.0:
        return 0.0
    return monthly_debt_payments / gross_monthly_income * 100.0

def inflation_adjusted_value(current_value: float, inflation_rate_percent: float, years: float) -> float:
    rate = inflation_rate_percent / 100.0
    return current_value / ((1.0 + rate) ** years)

def senti_forecast_runway(cash: float, revenue: float, expenses: float, margin_percent: float, volatility: float, simulations: int = 1000) -> dict:
    # 30-day stochastic Monte Carlo runway forecasting
    random.seed(42)
    daily_revenue = (revenue * (margin_percent / 100.0)) / 30.0
    daily_expenses = expenses / 30.0
    drift = daily_revenue - daily_expenses
    daily_vol = (revenue / 30.0) * (volatility / 100.0)
    
    depletion_days = []
    for _ in range(simulations):
        current_cash = cash
        day = 0
        while current_cash > 0 and day < 365:
            day += 1
            # Brownian motion simulation for daily collections
            change = drift + random.normalvariate(0, 1) * daily_vol
            current_cash += change
        depletion_days.append(day)
        
    depletion_days.sort()
    p10 = depletion_days[int(simulations * 0.1)]
    p50 = depletion_days[int(simulations * 0.5)]
    p90 = depletion_days[int(simulations * 0.9)]
    
    status_warning = 1.0 if p50 <= 15 else 0.0
    
    return {
        "initial_cash": cash,
        "monthly_revenue": revenue,
        "monthly_expenses": expenses,
        "margin_percent": margin_percent,
        "runway_days_p10": p10,
        "runway_days_p50": p50,
        "runway_days_p90": p90,
        "status_warning": status_warning,
        "formula_version": "senti-runway-forecast-2026-v1"
    }

def graph_bill_splitter(debts: list) -> dict:
    # Debt flow-minimization algorithm
    balances = {}
    for d in debts:
        debtor = d["from"]
        creditor = d["to"]
        amount = float(d["amount"])
        
        balances[debtor] = balances.get(debtor, 0.0) - amount
        balances[creditor] = balances.get(creditor, 0.0) + amount
        
    # Separate into debtors and creditors
    debtors = [] # negative balance
    creditors = [] # positive balance
    
    for name, bal in balances.items():
        if round(bal, 2) < 0.0:
            debtors.append([name, bal])
        elif round(bal, 2) > 0.0:
            creditors.append([name, bal])
            
    transfers = []
    
    # Greedy matching (flow minimization)
    while debtors and creditors:
        debtors.sort(key=lambda x: x[1]) # largest negative first
        creditors.sort(key=lambda x: x[1], reverse=True) # largest positive first
        
        d_name, d_bal = debtors[0]
        c_name, c_bal = creditors[0]
        
        amount_to_transfer = min(abs(d_bal), c_bal)
        
        transfers.append({
            "from": d_name,
            "to": c_name,
            "amount": round(amount_to_transfer, 2)
        })
        
        debtors[0][1] += amount_to_transfer
        creditors[0][1] -= amount_to_transfer
        
        if round(debtors[0][1], 2) >= 0.0:
            debtors.pop(0)
        if round(creditors[0][1], 2) <= 0.0:
            creditors.pop(0)
            
    return {
        "original_debts_count": len(debts),
        "minimized_transfers_count": len(transfers),
        "transfers": transfers,
        "formula_version": "senti-flow-minimization-2026-v1"
    }

def vampire_subscription_auditor(transactions: list) -> dict:
    # Scan transaction records to identify periodic cycles matching recurring merchants
    from collections import defaultdict
    merchants = defaultdict(list)
    
    for tx in transactions:
        merchant = tx["merchant"]
        amount = float(tx["amount"])
        try:
            date_obj = datetime.strptime(tx["date"], "%Y-%m-%d")
        except:
            continue
        merchants[merchant].append({"amount": amount, "date": date_obj})
        
    subscriptions = []
    total_monthly_leakage = 0.0
    
    for merchant, tx_list in merchants.items():
        if len(tx_list) < 2:
            continue
            
        tx_list.sort(key=lambda x: x["date"])
        
        intervals = []
        amounts = []
        for i in range(len(tx_list) - 1):
            diff = (tx_list[i+1]["date"] - tx_list[i]["date"]).days
            intervals.append(diff)
            amounts.append(tx_list[i]["amount"])
        amounts.append(tx_list[-1]["amount"])
        
        avg_interval = sum(intervals) / len(intervals)
        avg_amount = sum(amounts) / len(amounts)
        
        variance = sum((x - avg_interval) ** 2 for x in intervals) / len(intervals)
        std_dev = math.sqrt(variance)
        
        is_recurring = False
        period = "unknown"
        if std_dev < 3.0:
            if 6.0 <= avg_interval <= 9.0:
                is_recurring = True
                period = "weekly"
            elif 27.0 <= avg_interval <= 33.0:
                is_recurring = True
                period = "monthly"
            elif 85.0 <= avg_interval <= 95.0:
                is_recurring = True
                period = "quarterly"
                
        if is_recurring:
            monthly_cost = avg_amount
            if period == "weekly":
                monthly_cost = avg_amount * 4.33
            elif period == "quarterly":
                monthly_cost = avg_amount / 3.0
                
            total_monthly_leakage += monthly_cost
            subscriptions.append({
                "merchant": merchant,
                "period": period,
                "avg_amount": round(avg_amount, 2),
                "monthly_equivalent": round(monthly_cost, 2),
                "annualized_cost": round(monthly_cost * 12.0, 2),
                "frequency_days": round(avg_interval, 1),
                "stability_confidence": round(1.0 - (std_dev / 10.0), 2)
            })
            
    return {
        "detected_subscriptions_count": len(subscriptions),
        "total_monthly_leakage": round(total_monthly_leakage, 2),
        "total_annualized_leakage": round(total_monthly_leakage * 12.0, 2),
        "subscriptions": subscriptions,
        "formula_version": "senti-subscription-auditor-2026-v1"
    }
