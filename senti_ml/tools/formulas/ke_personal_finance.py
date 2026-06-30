"""
Personal Finance Formulas
"""

def compound_interest_monthly(monthly_deposit: float, annual_rate: float, months: int, currency: str = "KES") -> dict:
    monthly_rate = annual_rate / 12
    if monthly_rate > 0:
      fv = monthly_deposit * (((1 + monthly_rate) ** months - 1) / monthly_rate)
    else:
      fv = monthly_deposit * months
    
    total_deposited = monthly_deposit * months
    interest = fv - total_deposited
    return {
      "monthly_deposit": monthly_deposit,
      "months": months,
      "annual_rate_pct": annual_rate * 100,
      "total_deposited": round(total_deposited, 2),
      "interest_earned": round(interest, 2),
      "final_amount": round(fv, 2),
      "formatted": (
        f" SAVINGS PROJECTION\n"
        f"Monthly: {currency} {monthly_deposit:,.0f}\n"
        f"Period: {months} months\n"
        f"Rate: {annual_rate*100:.1f}% p.a.\n"
        f"\n"
        f"Total deposited: {currency} {total_deposited:,.0f}\n"
        f"Interest earned: {currency} {interest:,.0f}\n"
        f"FINAL AMOUNT: {currency} {fv:,.0f}"
      )
    }

def savings_goal_timeline(monthly_savings: float, goal_amount: float, current_savings: float = 0, annual_rate: float = 0.14) -> dict:
    remaining = goal_amount - current_savings
    if monthly_savings <= 0:
      return {"achievable": False, "months": None}
    
    monthly_rate = annual_rate / 12
    if monthly_rate > 0:
      import math
      months = math.log(1 + (remaining * monthly_rate / monthly_savings)) / math.log(1 + monthly_rate)
    else:
      months = remaining / monthly_savings
    
    months = int(months) + 1
    from datetime import datetime, timedelta
    target_date = (datetime.now() + timedelta(days=months * 30)).strftime("%B %Y")
    
    return {
      "months_needed": months,
      "target_date": target_date,
      "monthly_savings": monthly_savings,
      "goal": goal_amount,
      "remaining": remaining,
      "achievable": True
    }

def investment_comparison(amount: float, months: int, rates: dict = None, currency: str = "KES") -> dict:
    if rates is None:
      rates = {
        "T-bills (364-day)": 0.165,
        "Best MMF (GenCap)": 0.151,
        "SACCO (avg 12%)": 0.12,
        "Bank savings (3%)": 0.03
      }
    results = {}
    for name, rate in rates.items():
      monthly_rate = rate / 12
      fv = amount * (1 + monthly_rate) ** months
      interest = fv - amount
      results[name] = {"final": round(fv, 2), "interest": round(interest, 2), "rate_pct": rate * 100}
    
    best = max(results, key=lambda k: results[k]['final'])
    lines = [f" INVESTMENT COMPARISON", f"Amount: {currency} {amount:,.0f} | Period: {months} months", ""]
    for name, data in results.items():
      marker = "OK" if name == best else "  "
      lines.append(f"{marker} {name}: +{currency} {data['interest']:,.0f} ({data['rate_pct']:.1f}%)")
    
    return {"results": results, "best_option": best, "formatted": "\n".join(lines)}
