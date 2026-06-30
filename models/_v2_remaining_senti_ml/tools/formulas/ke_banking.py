"""
Banking and Credit Formulas
"""

def loan_emi(principal: float, annual_rate: float, months: int, currency: str = "KES") -> dict:
    monthly_rate = annual_rate / 12
    if monthly_rate == 0:
      emi = principal / months
    else:
      emi = principal * (monthly_rate * (1 + monthly_rate) ** months) / ((1 + monthly_rate) ** months - 1)
    
    total_payment = emi * months
    total_interest = total_payment - principal
    
    return {
      "principal": principal,
      "monthly_rate_pct": annual_rate * 100 / 12,
      "emi": round(emi, 2),
      "total_payment": round(total_payment, 2),
      "total_interest": round(total_interest, 2),
      "months": months,
      "formatted": (
        f" LOAN SCHEDULE\n"
        f"Principal: {currency} {principal:,.0f}\n"
        f"Rate: {annual_rate*100:.1f}% p.a.\n"
        f"Period: {months} months\n"
        f"\n"
        f"Monthly EMI: {currency} {emi:,.0f}\n"
        f"Total paid: {currency} {total_payment:,.0f}\n"
        f"Interest cost: {currency} {total_interest:,.0f}"
      )
    }

def calc_reducing_balance_amortization(principal: float, annual_rate: float, months: int) -> dict:
    """Generates an amortization schedule for a reducing balance loan."""
    monthly_rate = annual_rate / 12
    emi = principal * (monthly_rate * (1 + monthly_rate) ** months) / ((1 + monthly_rate) ** months - 1) if monthly_rate > 0 else principal / months
    
    balance = principal
    schedule = []
    total_interest = 0
    
    for month in range(1, months + 1):
        interest = balance * monthly_rate
        principal_payment = emi - interest
        balance -= principal_payment
        total_interest += interest
        schedule.append({
            "month": month,
            "interest": round(interest, 2),
            "principal": round(principal_payment, 2),
            "remaining_balance": round(max(0, balance), 2)
        })
        
    return {
        "principal": principal,
        "emi": round(emi, 2),
        "total_interest": round(total_interest, 2),
        "schedule": schedule,
        "formatted": f" AMORTIZATION\nPrincipal: KES {principal:,.0f}\nEMI: KES {emi:,.0f}\nTotal Interest: KES {total_interest:,.0f}"
    }
