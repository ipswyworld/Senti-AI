"""
Global Tax Formulas
"""

def paye_nigeria(monthly_salary: float) -> dict:
    annual = monthly_salary * 12
    currency = "NGN"
    
    gross_income = annual
    relief = max(200000, gross_income * 0.20)
    chargeable_income = gross_income - relief
    
    bands = [(300000, 0.07), (300000, 0.11), (500000, 0.15), (500000, 0.19), (1600000, 0.21), (float('inf'), 0.24)]
    
    tax = 0
    remaining = chargeable_income
    for band_size, rate in bands:
      if remaining <= 0: break
      taxable_in_band = min(remaining, band_size)
      tax += taxable_in_band * rate
      remaining -= taxable_in_band
    
    monthly_tax = tax / 12
    net_monthly = monthly_salary - monthly_tax
    return {
      "gross_salary": monthly_salary,
      "annual_chargeable": chargeable_income,
      "annual_tax": tax,
      "monthly_tax": round(monthly_tax, 2),
      "net_salary": round(net_monthly, 2),
      "effective_rate": round(tax/annual*100, 1),
      "jurisdiction": "Nigeria (FIRS)",
      "formatted": f" PAYE (Nigeria 2024)\nMonthly Gross: {currency} {monthly_salary:,.0f}\nMonthly Net:   {currency} {net_monthly:,.0f}\nMonthly Tax:   {currency} {monthly_tax:,.0f}\nEffective rate: {tax/annual*100:.1f}%\nSource: FIRS"
    }
