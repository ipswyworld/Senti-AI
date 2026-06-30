"""
Foundational Mathematics and Specific Kenyan Levies
"""
import math

def calc_simple_interest(principal: float, annual_rate: float, time_years: float, currency: str = "KES") -> dict:
    """I = P * R * T"""
    interest = principal * annual_rate * time_years
    total_amount = principal + interest
    return {
        "principal": principal,
        "interest": round(interest, 2),
        "total_amount": round(total_amount, 2),
        "formatted": f" SIMPLE INTEREST\nPrincipal: {currency} {principal:,.2f}\nInterest Earned: {currency} {interest:,.2f}\nTotal Value: {currency} {total_amount:,.2f}"
    }

def calc_compound_interest_continuous(principal: float, annual_rate: float, time_years: float, currency: str = "KES") -> dict:
    """A = P * e^(rt)"""
    total_amount = principal * math.exp(annual_rate * time_years)
    interest = total_amount - principal
    return {
        "principal": principal,
        "interest": round(interest, 2),
        "total_amount": round(total_amount, 2),
        "formatted": f" CONTINUOUS COMPOUNDING\nTotal Value: {currency} {total_amount:,.2f}\nInterest Earned: {currency} {interest:,.2f}"
    }

def calc_rule_of_78s_unearned_interest(total_finance_charge: float, total_months: int, months_paid: int) -> dict:
    """Used for calculating interest rebates on early loan payoffs (often used in auto loans)"""
    if months_paid >= total_months: return {"unearned_interest": 0}
    months_remaining = total_months - months_paid
    sum_of_digits_total = (total_months * (total_months + 1)) / 2
    sum_of_digits_remaining = (months_remaining * (months_remaining + 1)) / 2
    rebate = total_finance_charge * (sum_of_digits_remaining / sum_of_digits_total)
    return {
        "unearned_interest_rebate": round(rebate, 2),
        "formatted": f" Rule of 78s Interest Rebate: {rebate:,.2f}"
    }

def calc_tourism_fund_levy_kenya(gross_revenue: float) -> dict:
    """2% levy on gross sales for regulated tourism and hospitality businesses in Kenya"""
    levy = gross_revenue * 0.02
    return {"tourism_fund_levy": round(levy, 2), "formatted": f" Tourism Fund Levy (2%): KES {levy:,.2f}"}

def calc_catering_levy_kenya(gross_sales: float) -> dict:
    """2% catering training levy on hotels and restaurants"""
    levy = gross_sales * 0.02
    return {"catering_levy": round(levy, 2), "formatted": f" Catering Levy (2%): KES {levy:,.2f}"}

def calc_nita_industrial_training_levy_kenya(number_of_employees: int) -> dict:
    """KES 50 per employee per month"""
    levy = number_of_employees * 50
    return {"nita_levy_monthly": levy, "formatted": f" NITA Levy (Monthly): KES {levy:,.2f}"}

def calc_kebs_standardization_mark_fee_kenya(annual_turnover: float) -> dict:
    """Estimated KEBS fee based on turnover tiers (Simplified representation)"""
    if annual_turnover <= 500000: fee = 5000
    elif annual_turnover <= 2000000: fee = 10000
    elif annual_turnover <= 5000000: fee = 15000
    else: fee = 20000 # Capped for simplification
    return {"kebs_fee": fee, "formatted": f" Estimated KEBS Standardization Fee: KES {fee:,.2f}"}

def calc_fringe_benefit_tax_kenya(loan_amount: float, market_interest_rate: float, employee_interest_rate: float) -> dict:
    """Tax on employer-provided loans below market rate"""
    if employee_interest_rate >= market_interest_rate: return {"fringe_benefit_tax": 0, "formatted": "No Fringe Benefit Tax (Rate >= Market)"}
    taxable_benefit = loan_amount * (market_interest_rate - employee_interest_rate)
    fbt = taxable_benefit * 0.30 # Standard 30% corporate rate applied to the benefit
    return {"fringe_benefit_tax": round(fbt, 2), "formatted": f" Fringe Benefit Tax: KES {fbt:,.2f}"}
