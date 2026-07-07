"""
Senti Finance Formula Registry
All calculations go through here.
Rust engine does the math.
This layer adds: validation, versioning, audit logging.
"""

try:
  import senti_calc
except (ImportError, ModuleNotFoundError):
  from . import registry_fallback as senti_calc
from . import registry_fallback
from datetime import datetime
from typing import Optional

class FormulaRegistry:
  """
  The single source of truth for all Senti calculations.
  """
  
  VERSION = "senti-formulas-2024-v2"
  
  def _wrap(self, formula_name: str, result: dict, inputs: dict) -> dict:
    return {
      **result,
      "_meta": {
        "formula": formula_name,
        "computed_at": datetime.utcnow().isoformat(),
        "engine": "rust",
        "version": self.VERSION,
        "inputs": inputs
      }
    }
  
  def _validate_positive(self, value: float, name: str) -> None:
    if value < 0:
      raise ValueError(f"{name} cannot be negative. Got: {value}")
  
  def _validate_rate(self, rate: float, name: str = "rate") -> None:
    if rate < 0 or rate > 100:
      raise ValueError(f"{name} must be between 0-100%. Got: {rate}")
  
  #  TAX FORMULAS 
  
  def paye(self, gross_salary: float) -> dict:
    self._validate_positive(gross_salary, "gross_salary")
    result = senti_calc.paye_kenya_2024(gross_salary)
    return self._wrap("paye_kenya_2024", result, {"gross_salary": gross_salary})
  
  def tot(self, monthly_revenue: float) -> dict:
    self._validate_positive(monthly_revenue, "monthly_revenue")
    result = senti_calc.tot_kenya_2024(monthly_revenue)
    return self._wrap("tot_kenya_2024", result, {"monthly_revenue": monthly_revenue})
  
  def vat(self, amount: float, vat_inclusive: bool = False) -> dict:
    self._validate_positive(amount, "amount")
    result = senti_calc.vat_kenya(amount, vat_inclusive)
    return self._wrap("vat_kenya_16pct", result, {"amount": amount, "vat_inclusive": vat_inclusive})
  
  def withholding_tax(self, amount: float, payment_type: str, is_resident: bool = True) -> dict:
    self._validate_positive(amount, "amount")
    result = senti_calc.withholding_tax(amount, payment_type, is_resident)
    return self._wrap("withholding_tax_kenya", result, {"amount": amount, "payment_type": payment_type, "is_resident": is_resident})
  
  def nssf(self, gross_salary: float) -> dict:
    self._validate_positive(gross_salary, "gross_salary")
    result = senti_calc.nssf_kenya_2024(gross_salary)
    return self._wrap("nssf_kenya_2024", result, {"gross_salary": gross_salary})
  
  def sha(self, gross_salary: float) -> dict:
    self._validate_positive(gross_salary, "gross_salary")
    result = senti_calc.sha_kenya_2024(gross_salary)
    return self._wrap("sha_kenya_2024", result, {"gross_salary": gross_salary})
  
  def housing_levy(self, gross_salary: float) -> dict:
    self._validate_positive(gross_salary, "gross_salary")
    result = senti_calc.housing_levy_kenya(gross_salary)
    return self._wrap("housing_levy_kenya", result, {"gross_salary": gross_salary})
  
  def full_payroll(self, gross_salary: float) -> dict:
    self._validate_positive(gross_salary, "gross_salary")
    paye_r = senti_calc.paye_kenya_2024(gross_salary)
    return self._wrap("full_payroll_kenya_2024", {
      "gross_salary": gross_salary,
      "paye": paye_r["monthly_tax"],
      "nssf_employee": paye_r["nssf_deduction"],
      "sha": paye_r["sha_deduction"],
      "housing_levy_employee": paye_r["housing_levy"],
      "total_deductions": (paye_r["monthly_tax"] + paye_r["nssf_deduction"] + paye_r["sha_deduction"] + paye_r["housing_levy"]),
      "net_salary": paye_r["net_salary"],
      "effective_tax_rate": paye_r["effective_rate_percent"],
      "cost_to_employer": (gross_salary + paye_r["nssf_deduction"] + paye_r["housing_levy"])
    }, {"gross_salary": gross_salary})
  
  #  INTEREST FORMULAS 
  
  def simple_interest(self, principal: float, rate_percent: float, time_years: float) -> dict:
    self._validate_positive(principal, "principal")
    self._validate_rate(rate_percent)
    result = senti_calc.simple_interest(principal, rate_percent, time_years)
    return self._wrap("simple_interest", result, {"principal": principal, "rate_percent": rate_percent, "time_years": time_years})
  
  def compound_interest(self, principal: float, rate_percent: float, time_years: float, compounds_per_year: int = 12) -> dict:
    self._validate_positive(principal, "principal")
    self._validate_rate(rate_percent)
    result = senti_calc.compound_interest(principal, rate_percent, time_years, compounds_per_year)
    return self._wrap("compound_interest", result, {"principal": principal, "rate_percent": rate_percent, "time_years": time_years, "compounds_per_year": compounds_per_year})
  
  def loan_emi(self, principal: float, annual_rate_percent: float, tenure_months: int) -> dict:
    self._validate_positive(principal, "principal")
    if tenure_months < 1 or tenure_months > 600:
      raise ValueError(f"Tenure must be 1-600 months. Got: {tenure_months}")
    result = senti_calc.loan_emi(principal, annual_rate_percent, tenure_months)
    return self._wrap("loan_emi_reducing_balance", result, {"principal": principal, "annual_rate_percent": annual_rate_percent, "tenure_months": tenure_months})
  
  def loan_amortization_schedule(self, principal: float, annual_rate_percent: float, tenure_months: int) -> dict:
    self._validate_positive(principal, "principal")
    schedule = senti_calc.reducing_balance_schedule(principal, annual_rate_percent, tenure_months)
    return self._wrap("amortization_schedule", {"schedule": schedule, "total_months": tenure_months}, {"principal": principal})
  
  #  INVESTMENT FORMULAS 
  
  def npv(self, discount_rate_percent: float, initial_investment: float, cash_flows: list) -> dict:
    result = senti_calc.npv(discount_rate_percent, initial_investment, cash_flows)
    verdict = "POSITIVE — Project creates value" if result > 0 else "NEGATIVE — Project destroys value"
    return self._wrap("npv", {"npv": result, "verdict": verdict, "discount_rate_percent": discount_rate_percent}, {})
  
  def irr(self, initial_investment: float, cash_flows: list) -> dict:
    result = senti_calc.irr(initial_investment, cash_flows)
    return self._wrap("irr", {"irr_percent": result, "interpretation": f"Project returns {result:.1f}% annually"}, {})
  
  def roi(self, gain: float, cost: float) -> dict:
    if cost == 0:
      raise ValueError("Cost cannot be zero for ROI calculation")
    result = senti_calc.roi(gain, cost)
    return self._wrap("roi", {"roi_percent": result, "gain": gain, "cost": cost}, {"gain": gain, "cost": cost})
  
  def cagr(self, start_value: float, end_value: float, years: float) -> dict:
    result = senti_calc.cagr(start_value, end_value, years)
    return self._wrap("cagr", {"cagr_percent": result, "start_value": start_value, "end_value": end_value, "years": years}, {})
  
  def rule_of_72(self, annual_rate_percent: float) -> dict:
    if annual_rate_percent <= 0:
      raise ValueError("Rate must be positive")
    years = senti_calc.rule_of_72(annual_rate_percent)
    return self._wrap("rule_of_72", {"years_to_double": years, "rate_percent": annual_rate_percent}, {})
  
  def tbill_yield(self, face_value: float, purchase_price: float, days_to_maturity: int) -> dict:
    result = senti_calc.tbill_yield(face_value, purchase_price, days_to_maturity)
    return self._wrap("tbill_yield", {"annual_yield_percent": result, "face_value": face_value, "purchase_price": purchase_price, "days_to_maturity": days_to_maturity}, {})
  
  def monte_carlo(self, initial_value: float, annual_return_percent: float, annual_volatility_percent: float, years: int, simulations: int = 10000) -> dict:
    self._validate_positive(initial_value, "initial_value")
    result = senti_calc.monte_carlo_projection(initial_value, annual_return_percent, annual_volatility_percent, years, simulations)
    return self._wrap("monte_carlo", result, {"initial_value": initial_value, "annual_return_percent": annual_return_percent, "simulations": simulations})
  
  #  BUSINESS FORMULAS 
  
  def gross_margin(self, revenue: float, cogs: float) -> dict:
    self._validate_positive(revenue, "revenue")
    margin = senti_calc.gross_profit_margin(revenue, cogs)
    return self._wrap("gross_profit_margin", {"revenue": revenue, "cogs": cogs, "gross_profit": revenue - cogs, "margin_percent": margin}, {})
  
  def breakeven(self, fixed_costs: float, price_per_unit: float, variable_cost_per_unit: float) -> dict:
    units = senti_calc.breakeven_units(fixed_costs, price_per_unit, variable_cost_per_unit)
    return self._wrap("breakeven", {"breakeven_units": units, "breakeven_revenue": units * price_per_unit, "contribution_margin": price_per_unit - variable_cost_per_unit}, {})
  
  def working_capital(self, current_assets: float, current_liabilities: float) -> dict:
    result = senti_calc.working_capital(current_assets, current_liabilities)
    return self._wrap("working_capital", result, {})
  
  def cash_conversion_cycle(self, days_inventory: float, days_receivable: float, days_payable: float) -> dict:
    ccc = senti_calc.cash_conversion_cycle(days_inventory, days_receivable, days_payable)
    return self._wrap("cash_conversion_cycle", {"ccc_days": ccc, "days_inventory": days_inventory, "days_receivable": days_receivable, "days_payable": days_payable, "assessment": "Shorter is better. Under 30 days is healthy."}, {})
  
  def business_valuation(self, annual_revenue: float, annual_profit: float, total_assets: float, total_liabilities: float, industry: str, years_operating: int) -> dict:
    result = senti_calc.business_valuation(annual_revenue, annual_profit, total_assets, total_liabilities, industry, years_operating)
    return self._wrap("business_valuation", result, {"industry": industry, "years": years_operating})
  
  #  PERSONAL FORMULAS 
  
  def emergency_fund(self, monthly_expenses: float, income_stability: str = "variable") -> dict:
    self._validate_positive(monthly_expenses, "monthly_expenses")
    result = senti_calc.emergency_fund_target(monthly_expenses, income_stability)
    return self._wrap("emergency_fund", result, {"monthly_expenses": monthly_expenses})
  
  def retirement_number(self, annual_expenses: float) -> dict:
    self._validate_positive(annual_expenses, "annual_expenses")
    result = senti_calc.retirement_number(annual_expenses)
    return self._wrap("retirement_number_25x", result, {"annual_expenses": annual_expenses})
  
  def savings_rate(self, income: float, expenses: float) -> dict:
    result = senti_calc.savings_rate(income, expenses)
    grade = ("Excellent" if result >= 20 else "Good" if result >= 10 else "Needs improvement" if result >= 0 else "Spending exceeds income")
    return self._wrap("savings_rate", {"savings_rate_percent": result, "monthly_savings": income - expenses, "grade": grade}, {})
  
  def debt_to_income(self, monthly_debt_payments: float, gross_monthly_income: float) -> dict:
    result = senti_calc.debt_to_income_ratio(monthly_debt_payments, gross_monthly_income)
    health = ("Low risk" if result < 20 else "Manageable" if result < 36 else "High" if result < 50 else "Danger zone")
    return self._wrap("debt_to_income", {"dti_percent": result, "assessment": health, "note": "CBK guidance: keep DTI below 40%"}, {})
  
  def inflation_adjusted(self, current_value: float, inflation_rate_percent: float, years: float) -> dict:
    result = senti_calc.inflation_adjusted_value(current_value, inflation_rate_percent, years)
    return self._wrap("inflation_adjusted", {"current_value": current_value, "real_value": result, "value_lost": current_value - result, "years": years, "inflation_rate_percent": inflation_rate_percent}, {})

  def senti_forecast_runway(self, cash: float, revenue: float, expenses: float, margin_percent: float, volatility: float, simulations: int = 1000) -> dict:
    self._validate_positive(cash, "cash")
    self._validate_positive(revenue, "revenue")
    self._validate_positive(expenses, "expenses")
    
    if hasattr(senti_calc, "cash_runway") and senti_calc is not registry_fallback:
      import math
      # monthly_burn = expenses - (revenue * margin_percent / 100.0)
      monthly_burn = expenses - (revenue * (margin_percent / 100.0))
      
      # daily_vol = (revenue / 30.0) * (volatility / 100.0)
      # monthly_vol = daily_vol * sqrt(30)
      daily_vol = (revenue / 30.0) * (volatility / 100.0)
      monthly_std_dev = daily_vol * math.sqrt(30.0)
      
      rust_res = senti_calc.cash_runway(
        cash,
        monthly_burn,
        monthly_std_dev,
        12, # max_months = 12 (covers up to 360 days)
        simulations
      )
      
      p10_days = rust_res["p10_conservative"] * 30.0
      p50_days = rust_res["p50_median"] * 30.0
      p90_days = rust_res["p90_optimistic"] * 30.0
      status_warning = 1.0 if p50_days <= 15.0 else 0.0
      
      result = {
        "initial_cash": cash,
        "monthly_revenue": revenue,
        "monthly_expenses": expenses,
        "margin_percent": margin_percent,
        "runway_days_p10": p10_days,
        "runway_days_p50": p50_days,
        "runway_days_p90": p90_days,
        "status_warning": status_warning,
        "formula_version": "senti-runway-forecast-2026-v2"
      }
    else:
      result = registry_fallback.senti_forecast_runway(cash, revenue, expenses, margin_percent, volatility, simulations)
      
    return self._wrap("senti_forecast_runway", result, {
      "cash": cash,
      "revenue": revenue,
      "expenses": expenses,
      "margin_percent": margin_percent,
      "volatility": volatility,
      "simulations": simulations
    })

  def graph_bill_splitter(self, debts: list) -> dict:
    for d in debts:
      if "from" not in d or "to" not in d or "amount" not in d:
        raise ValueError("Each debt must contain 'from', 'to', and 'amount' keys.")
      self._validate_positive(float(d["amount"]), "amount")
      
    if hasattr(senti_calc, "chama_settlement") and senti_calc is not registry_fallback:
      raw_payments = [(d["from"], d["to"], float(d["amount"])) for d in debts]
      raw_transfers = senti_calc.chama_settlement(raw_payments)
      
      transfers = [{
        "from": t["debtor"],
        "to": t["creditor"],
        "amount": round(t["amount"], 2)
      } for t in raw_transfers]
      
      result = {
        "original_debts_count": len(debts),
        "minimized_transfers_count": len(transfers),
        "transfers": transfers,
        "formula_version": "senti-flow-minimization-2026-v2"
      }
    else:
      result = registry_fallback.graph_bill_splitter(debts)
      
    return self._wrap("graph_bill_splitter", result, {"debts_count": len(debts)})

  def vampire_subscription_auditor(self, transactions: list) -> dict:
    for tx in transactions:
      if "merchant" not in tx or "amount" not in tx or "date" not in tx:
        raise ValueError("Each transaction must contain 'merchant', 'amount', and 'date' keys.")
        
    if hasattr(senti_calc, "vampire_auditor") and senti_calc is not registry_fallback:
      raw_txs = []
      for tx in transactions:
        merchant = tx["merchant"]
        amount = float(tx["amount"])
        try:
          dt_str = tx["date"]
          if len(dt_str) > 10:
            dt_str = dt_str[:10]
          ts = datetime.strptime(dt_str, "%Y-%m-%d").timestamp()
        except Exception:
          ts = datetime.utcnow().timestamp()
        raw_txs.append((merchant, ts, amount))
        
      raw_subs = senti_calc.vampire_auditor(raw_txs)
      
      subscriptions = []
      total_monthly_leakage = 0.0
      
      for sub in raw_subs:
        merchant = sub["merchant"]
        avg_amount = sub["average_amount"]
        interval = sub["interval_days"]
        confidence = sub["confidence"]
        
        period = "unknown"
        if 5.0 <= interval <= 9.0:
          period = "weekly"
        elif 25.0 <= interval <= 35.0:
          period = "monthly"
        elif 80.0 <= interval <= 100.0:
          period = "quarterly"
          
        monthly_cost = avg_amount
        if period == "weekly":
          monthly_cost = avg_amount * 4.33
        elif period == "quarterly":
          monthly_cost = avg_amount / 3.0
          
        if period != "unknown":
          total_monthly_leakage += monthly_cost
          subscriptions.append({
            "merchant": merchant,
            "period": period,
            "avg_amount": round(avg_amount, 2),
            "monthly_equivalent": round(monthly_cost, 2),
            "annualized_cost": round(monthly_cost * 12.0, 2),
            "frequency_days": round(interval, 1),
            "stability_confidence": round(confidence, 2)
          })
          
      result = {
        "detected_subscriptions_count": len(subscriptions),
        "total_monthly_leakage": round(total_monthly_leakage, 2),
        "total_annualized_leakage": round(total_monthly_leakage * 12.0, 2),
        "subscriptions": subscriptions,
        "formula_version": "senti-subscription-auditor-2026-v2"
      }
    else:
      result = registry_fallback.vampire_subscription_auditor(transactions)
      
    return self._wrap("vampire_subscription_auditor", result, {"transactions_count": len(transactions)})

# Global singleton
calc = FormulaRegistry()

# Direct access (backwards compatible)
def paye_kenya_2024(gross_salary: float) -> dict:
  return calc.paye(gross_salary)

def turnover_tax_kenya(monthly_revenue: float) -> dict:
  return calc.tot(monthly_revenue)

def loan_emi(principal, rate, months) -> dict:
  return calc.loan_emi(principal, rate, months)
