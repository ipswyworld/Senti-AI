"""
Personal Finance & Behavioral Economics
"""
import math

def calc_hyperbolic_discounting(reward: float, delay_periods: float, discount_rate_k: float) -> dict:
    """V = R / (1 + kD)"""
    present_value = reward / (1 + discount_rate_k * delay_periods)
    return {"perceived_present_value": round(present_value, 2), "formatted": f" Hyperbolic Perceived Value: {present_value:,.2f}"}

def calc_prospect_theory_value(outcome: float, alpha: float = 0.88, lambda_loss_aversion: float = 2.25) -> dict:
    """Kahneman & Tversky's value function"""
    if outcome >= 0:
        value = outcome ** alpha
    else:
        value = -lambda_loss_aversion * (abs(outcome) ** alpha)
    return {"prospect_value": round(value, 4), "formatted": f" Prospect Theory Utility: {value:,.2f}"}

def calc_retirement_4_percent_rule(annual_expenses: float) -> dict:
    """Trinity study safe withdrawal rate target"""
    target_portfolio = annual_expenses / 0.04
    return {"target_portfolio_value": round(target_portfolio, 2), "formatted": f" 4% Rule Target Portfolio: {target_portfolio:,.2f}"}

def calc_debt_snowball_months(debts_balances: list[float], minimum_payments: list[float], extra_payment: float) -> dict:
    """Estimates months to payoff using Snowball (smallest balance first). Simplified linear estimation."""
    if len(debts_balances) != len(minimum_payments): return {"error": "Arrays must match"}
    total_debt = sum(debts_balances)
    total_monthly_payment = sum(minimum_payments) + extra_payment
    months_approx = total_debt / total_monthly_payment if total_monthly_payment > 0 else float('inf')
    return {"approx_months_to_debt_free": round(months_approx, 1), "formatted": f" Debt Snowball Approx: {months_approx:.1f} months"}

def calc_required_minimum_distribution(account_balance: float, life_expectancy_factor: float) -> dict:
    """RMD for retirement accounts"""
    rmd = account_balance / life_expectancy_factor if life_expectancy_factor > 0 else 0
    return {"rmd_amount": round(rmd, 2), "formatted": f" Required Minimum Dist (RMD): {rmd:,.2f}"}

def calc_rule_of_72(interest_rate_pct: float) -> dict:
    years = 72 / interest_rate_pct if interest_rate_pct > 0 else float('inf')
    return {"years_to_double": round(years, 2), "formatted": f" Rule of 72: {years:.1f} years to double"}
