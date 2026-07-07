"""
Valuation and Corporate Finance
"""

def discounted_cash_flow(cash_flows: list[float], discount_rate: float, terminal_value: float, terminal_year: int) -> dict:
    pv_cf = sum([cf / ((1 + discount_rate) ** (t + 1)) for t, cf in enumerate(cash_flows)])
    pv_tv = terminal_value / ((1 + discount_rate) ** terminal_year)
    dcf = pv_cf + pv_tv
    return {"enterprise_value_dcf": round(dcf, 2), "formatted": f" DCF Enterprise Value: {dcf:,.2f}"}

def gordon_growth_model(expected_dividend: float, cost_of_equity: float, growth_rate: float) -> dict:
    if cost_of_equity <= growth_rate: return {"stock_price": 0, "error": "Cost of equity must be > growth rate"}
    price = expected_dividend / (cost_of_equity - growth_rate)
    return {"intrinsic_stock_price": round(price, 2), "formatted": f" GGM Stock Price: {price:,.2f}"}

def enterprise_value(market_cap: float, total_debt: float, cash_and_equivalents: float) -> dict:
    ev = market_cap + total_debt - cash_and_equivalents
    return {"enterprise_value": round(ev, 2), "formatted": f" Enterprise Value: {ev:,.2f}"}

def price_to_earnings_ratio(stock_price: float, earnings_per_share: float) -> dict:
    pe = stock_price / earnings_per_share if earnings_per_share > 0 else 0
    return {"pe_ratio": round(pe, 2), "formatted": f" P/E Ratio: {pe:.2f}x"}

def peg_ratio(pe_ratio: float, earnings_growth_rate: float) -> dict:
    peg = pe_ratio / earnings_growth_rate if earnings_growth_rate > 0 else 0
    return {"peg_ratio": round(peg, 2), "formatted": f" PEG Ratio: {peg:.2f}"}

def price_to_book_ratio(stock_price: float, book_value_per_share: float) -> dict:
    pb = stock_price / book_value_per_share if book_value_per_share > 0 else 0
    return {"pb_ratio": round(pb, 2), "formatted": f" P/B Ratio: {pb:.2f}x"}

def dividend_yield(annual_dividend_per_share: float, stock_price: float) -> dict:
    dy = annual_dividend_per_share / stock_price if stock_price > 0 else 0
    return {"dividend_yield_pct": round(dy * 100, 2), "formatted": f" Dividend Yield: {dy*100:.2f}%"}

def free_cash_flow_to_equity(net_income: float, net_capital_expenditure: float, change_in_working_capital: float, net_borrowing: float) -> dict:
    fcfe = net_income - net_capital_expenditure - change_in_working_capital + net_borrowing
    return {"fcfe": round(fcfe, 2), "formatted": f" FCFE: {fcfe:,.2f}"}

def free_cash_flow_to_firm(ebit: float, tax_rate: float, depreciation: float, capital_expenditure: float, change_in_working_capital: float) -> dict:
    fcff = (ebit * (1 - tax_rate)) + depreciation - capital_expenditure - change_in_working_capital
    return {"fcff": round(fcff, 2), "formatted": f" FCFF: {fcff:,.2f}"}

def terminal_value_perpetuity_growth(final_year_fcf: float, growth_rate: float, wacc: float) -> dict:
    if wacc <= growth_rate: return {"terminal_value": 0, "error": "WACC must be > growth rate"}
    tv = (final_year_fcf * (1 + growth_rate)) / (wacc - growth_rate)
    return {"terminal_value": round(tv, 2), "formatted": f" Terminal Value: {tv:,.2f}"}
