"""
Actuarial Science and Life Table Math
"""

def calc_survival_probability(num_survivors_at_age_x: float, num_survivors_at_age_x_plus_t: float) -> dict:
    """Calculates probability of surviving t years from age x (tPx)"""
    if num_survivors_at_age_x <= 0: return {"probability": 0}
    prob = num_survivors_at_age_x_plus_t / num_survivors_at_age_x
    return {"survival_probability": round(prob, 6), "formatted": f" Survival Probability: {prob*100:.2f}%"}

def calc_mortality_rate(num_deaths_in_year: float, num_survivors_start_of_year: float) -> dict:
    """Calculates probability of dying within a year (qx)"""
    if num_survivors_start_of_year <= 0: return {"mortality_rate": 0}
    qx = num_deaths_in_year / num_survivors_start_of_year
    return {"mortality_rate": round(qx, 6), "formatted": f" Mortality Rate (qx): {qx*100:.4f}%"}

def calc_expected_life_curtate(survival_probabilities: list[float]) -> dict:
    """Calculates curtate expectation of life (ex) using sum of tPx"""
    ex = sum(survival_probabilities)
    return {"curtate_expectation": round(ex, 4), "formatted": f" Curtate Expectation of Life: {ex:.2f} years"}

def calc_whole_life_insurance_actuarial_pv(death_benefits: list[float], mortality_rates: list[float], discount_rate: float) -> dict:
    """Calculates Actuarial Present Value of a Whole Life Insurance Policy (Discrete)"""
    apv = 0
    tpx = 1.0 # Probability of surviving to time t (initially 1)
    
    for t in range(len(mortality_rates)):
        v_t = 1 / ((1 + discount_rate) ** (t + 1))
        # Probability of surviving to year t, then dying in year t
        prob_dying_year_t = tpx * mortality_rates[t]
        apv += death_benefits[t] * v_t * prob_dying_year_t
        # Update survival probability for next year
        tpx *= (1 - mortality_rates[t])
        
    return {"actuarial_pv": round(apv, 2), "formatted": f" Actuarial PV of Life Insurance: {apv:,.2f}"}

def calc_life_annuity_due_pv(annual_payout: float, survival_probabilities: list[float], discount_rate: float) -> dict:
    """Calculates Actuarial Present Value of a Whole Life Annuity Due"""
    apv = 0
    for t, tpx in enumerate(survival_probabilities):
        v_t = 1 / ((1 + discount_rate) ** t) # Annuity due pays at start of year
        apv += annual_payout * v_t * tpx
        
    return {"life_annuity_pv": round(apv, 2), "formatted": f" PV of Life Annuity Due: {apv:,.2f}"}

def calc_net_level_premium_reserve(actuarial_pv_future_benefits: float, actuarial_pv_future_premiums: float) -> dict:
    """Calculates the Net Premium Reserve at time t (tV)"""
    reserve = actuarial_pv_future_benefits - actuarial_pv_future_premiums
    return {"net_level_reserve": round(reserve, 2), "formatted": f" Net Level Premium Reserve: {reserve:,.2f}"}

def calc_pure_endowment_pv(payout_amount: float, survival_prob_t_years: float, discount_rate: float, years: int) -> dict:
    v_t = 1 / ((1 + discount_rate) ** years)
    apv = payout_amount * v_t * survival_prob_t_years
    return {"pure_endowment_pv": round(apv, 2), "formatted": f" Pure Endowment PV: {apv:,.2f}"}

def calc_morbidity_rate(new_cases: float, population_at_risk: float) -> dict:
    """Calculates morbidity incidence rate per 100,000"""
    if population_at_risk <= 0: return {"morbidity_rate": 0}
    rate = (new_cases / population_at_risk) * 100000
    return {"morbidity_rate_per_100k": round(rate, 2), "formatted": f" Morbidity Rate: {rate:,.2f} per 100k"}
