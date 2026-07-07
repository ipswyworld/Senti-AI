import math

def bond_price(face_value: float, coupon_rate: float, yield_to_maturity: float, years_to_maturity: int, payments_per_year: int = 2) -> dict:
    c = (coupon_rate * face_value) / payments_per_year
    y = yield_to_maturity / payments_per_year
    n = years_to_maturity * payments_per_year
    price = c * (1 - (1 + y) ** -n) / y + face_value / ((1 + y) ** n) if y > 0 else (c * n) + face_value
    return {"bond_price": round(price, 4), "formatted": f"Bond Price: {price:,.2f}"}

def current_yield(annual_coupon: float, current_bond_price: float) -> dict:
    cy = annual_coupon / current_bond_price if current_bond_price > 0 else 0
    return {"current_yield": round(cy, 4), "formatted": f"Current Yield: {cy*100:.2f}%"}

def zero_coupon_bond_price(face_value: float, yield_to_maturity: float, years_to_maturity: float) -> dict:
    price = face_value / ((1 + yield_to_maturity) ** years_to_maturity)
    return {"zero_coupon_price": round(price, 4), "formatted": f"Zero Coupon Price: {price:,.2f}"}

def macaulay_duration(face_value: float, coupon_rate: float, yield_to_maturity: float, years_to_maturity: int, payments_per_year: int = 2) -> dict:
    c = (coupon_rate * face_value) / payments_per_year
    y = yield_to_maturity / payments_per_year
    n = years_to_maturity * payments_per_year
    mac_dur_num = sum([(t * c) / ((1 + y) ** t) for t in range(1, n + 1)]) + (n * face_value) / ((1 + y) ** n)
    price = bond_price(face_value, coupon_rate, yield_to_maturity, years_to_maturity, payments_per_year)["bond_price"]
    mac_dur = (mac_dur_num / price) / payments_per_year if price > 0 else 0
    return {"macaulay_duration": round(mac_dur, 4), "formatted": f"Macaulay Duration: {mac_dur:.2f} years"}

def modified_duration(mac_duration: float, yield_to_maturity: float, payments_per_year: int = 2) -> dict:
    mod_dur = mac_duration / (1 + (yield_to_maturity / payments_per_year))
    return {"modified_duration": round(mod_dur, 4), "formatted": f"Modified Duration: {mod_dur:.2f}"}

def approximate_price_change(modified_duration: float, yield_change: float) -> dict:
    pct_change = -modified_duration * yield_change
    return {"price_change_pct": round(pct_change, 4), "formatted": f"Est. Price Change: {pct_change*100:.2f}%"}

def convexity(face_value: float, coupon_rate: float, yield_to_maturity: float, years_to_maturity: int, payments_per_year: int = 2) -> dict:
    c = (coupon_rate * face_value) / payments_per_year
    y = yield_to_maturity / payments_per_year
    n = years_to_maturity * payments_per_year
    price = bond_price(face_value, coupon_rate, yield_to_maturity, years_to_maturity, payments_per_year)["bond_price"]
    conv_num = sum([(t * (t + 1) * c) / ((1 + y) ** (t + 2)) for t in range(1, n + 1)]) + (n * (n + 1) * face_value) / ((1 + y) ** (n + 2))
    conv = (conv_num / price) / (payments_per_year ** 2) if price > 0 else 0
    return {"convexity": round(conv, 4), "formatted": f"Convexity: {conv:.4f}"}

def effective_annual_rate(nominal_rate: float, compounding_periods: int) -> dict:
    ear = (1 + nominal_rate / compounding_periods) ** compounding_periods - 1
    return {"ear": round(ear, 4), "formatted": f"Effective Annual Rate: {ear*100:.2f}%"}

def taxable_equivalent_yield(tax_free_yield: float, marginal_tax_rate: float) -> dict:
    tey = tax_free_yield / (1 - marginal_tax_rate) if marginal_tax_rate < 1 else 0
    return {"taxable_equivalent_yield": round(tey, 4), "formatted": f"Taxable Eqv Yield: {tey*100:.2f}%"}

def yield_to_call_approx(face_value: float, call_price: float, annual_coupon: float, years_to_call: float, current_price: float) -> dict:
    ytc = (annual_coupon + ((call_price - current_price) / years_to_call)) / ((call_price + current_price) / 2) if years_to_call > 0 else 0
    return {"ytc_approx": round(ytc, 4), "formatted": f"Approx YTC: {ytc*100:.2f}%"}
