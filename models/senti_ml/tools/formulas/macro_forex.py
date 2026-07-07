"""
Macroeconomics and Forex Formulas
"""

def gdp_expenditure_approach(consumption: float, investment: float, government_spending: float, exports: float, imports: float) -> dict:
    gdp = consumption + investment + government_spending + (exports - imports)
    return {"gdp": round(gdp, 2), "formatted": f" GDP (Expenditure): {gdp:,.2f}"}

def real_gdp(nominal_gdp: float, gdp_deflator: float) -> dict:
    real = (nominal_gdp / gdp_deflator) * 100 if gdp_deflator > 0 else 0
    return {"real_gdp": round(real, 2), "formatted": f" Real GDP: {real:,.2f}"}

def gdp_deflator(nominal_gdp: float, real_gdp: float) -> dict:
    deflator = (nominal_gdp / real_gdp) * 100 if real_gdp > 0 else 0
    return {"gdp_deflator": round(deflator, 2), "formatted": f" GDP Deflator: {deflator:.2f}"}

def inflation_rate(cpi_current: float, cpi_previous: float) -> dict:
    inf = ((cpi_current - cpi_previous) / cpi_previous) * 100 if cpi_previous > 0 else 0
    return {"inflation_rate_pct": round(inf, 2), "formatted": f" Inflation Rate: {inf:.2f}%"}

def purchasing_power_parity_exchange_rate(price_good_country_a: float, price_good_country_b: float) -> dict:
    ppp = price_good_country_a / price_good_country_b if price_good_country_b > 0 else 0
    return {"ppp_exchange_rate": round(ppp, 4), "formatted": f" PPP Exchange Rate: {ppp:.4f}"}

def interest_rate_parity_forward_rate(spot_rate: float, interest_rate_domestic: float, interest_rate_foreign: float, days: int = 360) -> dict:
    forward = spot_rate * ((1 + interest_rate_domestic * (days/360)) / (1 + interest_rate_foreign * (days/360)))
    return {"forward_rate": round(forward, 4), "formatted": f" Forward Exchange Rate: {forward:.4f}"}

def real_exchange_rate(nominal_exchange_rate: float, domestic_price_level: float, foreign_price_level: float) -> dict:
    real_er = nominal_exchange_rate * (foreign_price_level / domestic_price_level) if domestic_price_level > 0 else 0
    return {"real_exchange_rate": round(real_er, 4), "formatted": f" Real Exchange Rate: {real_er:.4f}"}

def unemployment_rate(unemployed_persons: float, labor_force: float) -> dict:
    rate = (unemployed_persons / labor_force) * 100 if labor_force > 0 else 0
    return {"unemployment_rate_pct": round(rate, 2), "formatted": f" Unemployment Rate: {rate:.2f}%"}

def labor_force_participation_rate(labor_force: float, working_age_population: float) -> dict:
    rate = (labor_force / working_age_population) * 100 if working_age_population > 0 else 0
    return {"participation_rate_pct": round(rate, 2), "formatted": f" Labor Participation: {rate:.2f}%"}

def money_multiplier(reserve_requirement_ratio: float) -> dict:
    mm = 1 / reserve_requirement_ratio if reserve_requirement_ratio > 0 else 0
    return {"money_multiplier": round(mm, 2), "formatted": f" Money Multiplier: {mm:.2f}x"}

def velocity_of_money(nominal_gdp: float, money_supply: float) -> dict:
    vm = nominal_gdp / money_supply if money_supply > 0 else 0
    return {"velocity_of_money": round(vm, 2), "formatted": f" Velocity of Money: {vm:.2f}"}

def taylor_rule_target_rate(neutral_real_rate: float, current_inflation: float, target_inflation: float, output_gap: float) -> dict:
    target = neutral_real_rate + current_inflation + 0.5 * (current_inflation - target_inflation) + 0.5 * output_gap
    return {"taylor_rule_target_rate_pct": round(target, 2), "formatted": f" Taylor Rule Target Rate: {target:.2f}%"}
