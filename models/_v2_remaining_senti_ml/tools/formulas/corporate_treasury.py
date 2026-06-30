"""
Corporate Treasury & Working Capital
"""
import math

def calc_baumol_optimal_cash(annual_cash_demand: float, fixed_transaction_cost: float, interest_rate: float) -> dict:
    """Optimal cash balance to minimize transaction and opportunity costs"""
    if interest_rate <= 0: return {"optimal_cash": 0}
    c_star = math.sqrt((2 * annual_cash_demand * fixed_transaction_cost) / interest_rate)
    return {"baumol_optimal_cash": round(c_star, 2), "formatted": f" Baumol Optimal Cash: {c_star:,.2f}"}

def calc_miller_orr_target_cash(transaction_variance: float, fixed_transaction_cost: float, daily_interest_rate: float, lower_limit: float) -> dict:
    """Target cash balance using stochastic cash flows"""
    if daily_interest_rate <= 0: return {"target_cash": 0}
    z = ((3 * fixed_transaction_cost * transaction_variance) / (4 * daily_interest_rate)) ** (1/3)
    target = lower_limit + z
    upper_limit = lower_limit + (3 * z)
    return {
        "miller_orr_target": round(target, 2),
        "upper_limit": round(upper_limit, 2),
        "formatted": f" Miller-Orr Target: {target:,.2f} (Upper: {upper_limit:,.2f})"
    }

def calc_cost_of_factoring(receivables_amount: float, advance_rate: float, discount_fee_pct: float, interest_rate_annual: float, days_outstanding: int) -> dict:
    advance_amount = receivables_amount * advance_rate
    discount_fee = receivables_amount * discount_fee_pct
    interest_cost = advance_amount * (interest_rate_annual * (days_outstanding / 365))
    total_cost = discount_fee + interest_cost
    apr = (total_cost / advance_amount) * (365 / days_outstanding) if advance_amount > 0 and days_outstanding > 0 else 0
    return {
        "total_factoring_cost": round(total_cost, 2),
        "effective_apr_pct": round(apr * 100, 2),
        "formatted": f" Factoring Cost: {total_cost:,.2f} (APR: {apr*100:.1f}%)"
    }

def calc_cost_of_trade_credit(discount_pct: float, discount_period_days: int, net_period_days: int) -> dict:
    """e.g., Cost of giving up 2/10 net 30"""
    if net_period_days <= discount_period_days: return {"cost_of_trade_credit_pct": 0}
    discount_decimal = discount_pct / 100
    cost = (discount_decimal / (1 - discount_decimal)) * (365 / (net_period_days - discount_period_days))
    return {"cost_of_trade_credit_pct": round(cost * 100, 2), "formatted": f" Cost of Trade Credit: {cost*100:.2f}%"}

def calc_money_market_hedge_cost_payables(foreign_payable_amount: float, spot_rate: float, domestic_borrow_rate: float, foreign_invest_rate: float, days: int) -> dict:
    """Cost to hedge a foreign payable using money markets"""
    foreign_pv = foreign_payable_amount / (1 + foreign_invest_rate * (days/360))
    domestic_borrowed = foreign_pv * spot_rate
    domestic_repayment = domestic_borrowed * (1 + domestic_borrow_rate * (days/360))
    return {"hedged_domestic_cost": round(domestic_repayment, 2), "formatted": f" MM Hedge Cost: {domestic_repayment:,.2f}"}
