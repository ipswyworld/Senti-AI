"""
Commercial Real Estate (CRE) Metrics
"""

def net_operating_income(gross_operating_income: float, operating_expenses: float) -> dict:
    noi = gross_operating_income - operating_expenses
    return {"noi": round(noi, 2), "formatted": f" Net Operating Income (NOI): {noi:,.2f}"}

def capitalization_rate(noi: float, current_market_value: float) -> dict:
    cap_rate = noi / current_market_value if current_market_value > 0 else 0
    return {"cap_rate_pct": round(cap_rate * 100, 2), "formatted": f" Capitalization Rate (Cap Rate): {cap_rate*100:.2f}%"}

def property_valuation_via_cap_rate(noi: float, market_cap_rate: float) -> dict:
    value = noi / market_cap_rate if market_cap_rate > 0 else 0
    return {"property_valuation": round(value, 2), "formatted": f" Income Approach Valuation: {value:,.2f}"}

def debt_service_coverage_ratio(noi: float, annual_debt_service: float) -> dict:
    dscr = noi / annual_debt_service if annual_debt_service > 0 else 0
    status = "Healthy" if dscr >= 1.25 else ("Risky" if dscr >= 1.0 else "Default Imminent")
    return {"dscr": round(dscr, 2), "status": status, "formatted": f" DSCR: {dscr:.2f}x ({status})"}

def loan_to_value(loan_amount: float, appraised_value: float) -> dict:
    ltv = loan_amount / appraised_value if appraised_value > 0 else 0
    return {"ltv_pct": round(ltv * 100, 2), "formatted": f" Loan-to-Value (LTV): {ltv*100:.2f}%"}

def cash_on_cash_return(annual_pre_tax_cash_flow: float, total_cash_invested: float) -> dict:
    coc = annual_pre_tax_cash_flow / total_cash_invested if total_cash_invested > 0 else 0
    return {"cash_on_cash_return_pct": round(coc * 100, 2), "formatted": f" Cash-on-Cash Return: {coc*100:.2f}%"}

def gross_rent_multiplier(property_price: float, gross_annual_rental_income: float) -> dict:
    grm = property_price / gross_annual_rental_income if gross_annual_rental_income > 0 else 0
    return {"grm": round(grm, 2), "formatted": f" Gross Rent Multiplier (GRM): {grm:.2f}x"}

def operating_expense_ratio_cre(operating_expenses: float, gross_operating_income: float) -> dict:
    oer = operating_expenses / gross_operating_income if gross_operating_income > 0 else 0
    return {"oer_pct": round(oer * 100, 2), "formatted": f" CRE Operating Expense Ratio: {oer*100:.2f}%"}

def break_even_ratio_cre(operating_expenses: float, annual_debt_service: float, gross_operating_income: float) -> dict:
    ber = (operating_expenses + annual_debt_service) / gross_operating_income if gross_operating_income > 0 else 0
    return {"break_even_ratio_pct": round(ber * 100, 2), "formatted": f" CRE Break-Even Ratio: {ber*100:.2f}%"}
