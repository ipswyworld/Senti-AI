"""
Private Equity and Real Estate Waterfall Distributions
"""

def calc_pe_management_fee(committed_capital: float, fee_rate: float = 0.02) -> dict:
    fee = committed_capital * fee_rate
    return {"management_fee": round(fee, 2), "formatted": f" PE Management Fee: {fee:,.2f}"}

def calc_european_waterfall_step1_return_of_capital(distributions: float, invested_capital: float) -> dict:
    """Step 1: 100% of distributions go to LPs until invested capital is returned."""
    lp_distribution = min(distributions, invested_capital)
    remaining_distribution = distributions - lp_distribution
    unreturned_capital = invested_capital - lp_distribution
    return {
        "lp_capital_returned": round(lp_distribution, 2),
        "remaining_distributions": round(remaining_distribution, 2),
        "unreturned_capital": round(unreturned_capital, 2),
        "formatted": f" WATERFALL TIER 1 (RoC)\nLP Gets: {lp_distribution:,.2f}\nRemaining to Distribute: {remaining_distribution:,.2f}"
    }

def calc_european_waterfall_step2_preferred_return(remaining_distributions: float, hurdle_amount_owed: float) -> dict:
    """Step 2: 100% to LPs until hurdle rate (preferred return) is met."""
    lp_distribution = min(remaining_distributions, hurdle_amount_owed)
    remaining_distribution = remaining_distributions - lp_distribution
    unmet_pref = hurdle_amount_owed - lp_distribution
    return {
        "lp_pref_returned": round(lp_distribution, 2),
        "remaining_distributions": round(remaining_distribution, 2),
        "unmet_pref": round(unmet_pref, 2),
        "formatted": f" WATERFALL TIER 2 (Pref)\nLP Gets: {lp_distribution:,.2f}\nRemaining to Distribute: {remaining_distribution:,.2f}"
    }

def calc_european_waterfall_step3_catch_up(remaining_distributions: float, total_lp_pref_paid: float, gp_catch_up_pct: float = 0.20) -> dict:
    """Step 3: 100% to GP until GP receives their carried interest split of all profits so far."""
    # If GP split is 20%, they need (Pref / 80%) * 20% to "catch up"
    lp_profit_share_pct = 1.0 - gp_catch_up_pct
    target_gp_catchup = (total_lp_pref_paid / lp_profit_share_pct) * gp_catch_up_pct
    
    gp_distribution = min(remaining_distributions, target_gp_catchup)
    remaining_distribution = remaining_distributions - gp_distribution
    return {
        "gp_catch_up_paid": round(gp_distribution, 2),
        "remaining_distributions": round(remaining_distribution, 2),
        "formatted": f" WATERFALL TIER 3 (Catch-up)\nGP Gets: {gp_distribution:,.2f}\nRemaining: {remaining_distribution:,.2f}"
    }

def calc_european_waterfall_step4_carried_interest(remaining_distributions: float, gp_carry_pct: float = 0.20) -> dict:
    """Step 4: Remaining distributions split 80/20 (or similar) between LP and GP."""
    gp_distribution = remaining_distributions * gp_carry_pct
    lp_distribution = remaining_distributions * (1 - gp_carry_pct)
    return {
        "gp_carry": round(gp_distribution, 2),
        "lp_profit": round(lp_distribution, 2),
        "formatted": f" WATERFALL TIER 4 (Carry Split)\nGP Carry: {gp_distribution:,.2f}\nLP Profit: {lp_distribution:,.2f}"
    }

def calc_multiple_on_invested_capital_lp(total_lp_distributions: float, lp_invested_capital: float) -> dict:
    moic = total_lp_distributions / lp_invested_capital if lp_invested_capital > 0 else 0
    return {"lp_moic": round(moic, 2), "formatted": f" LP MOIC: {moic:.2f}x"}

def calc_multiple_on_invested_capital_gp(total_gp_carry: float, gp_co_invest: float) -> dict:
    # GP MOIC can be infinite if no co-invest, handle gracefully
    if gp_co_invest <= 0: return {"gp_moic": float('inf'), "formatted": " GP MOIC: Infinite (No co-invest)"}
    moic = (total_gp_carry + gp_co_invest) / gp_co_invest
    return {"gp_moic": round(moic, 2), "formatted": f" GP MOIC: {moic:.2f}x"}

def calc_promote_real_estate(noi: float, exit_cap_rate: float, debt_payoff: float, equity_invested: float, hurdle_rate: float, hold_years: int, sponsor_promote_pct: float) -> dict:
    """Simplified Real Estate Promote calculation at Exit"""
    exit_value = noi / exit_cap_rate if exit_cap_rate > 0 else 0
    net_proceeds = exit_value - debt_payoff
    
    pref_return_amount = equity_invested * ((1 + hurdle_rate) ** hold_years - 1)
    capital_return = equity_invested
    
    tier_1_payout = capital_return + pref_return_amount
    excess_cash = max(0, net_proceeds - tier_1_payout)
    
    sponsor_promote = excess_cash * sponsor_promote_pct
    investor_excess = excess_cash - sponsor_promote
    
    return {
        "exit_value": round(exit_value, 2),
        "net_proceeds": round(net_proceeds, 2),
        "pref_return_amount": round(pref_return_amount, 2),
        "sponsor_promote_earned": round(sponsor_promote, 2),
        "formatted": f" RE PROMOTE AT EXIT\nExit Value: {exit_value:,.2f}\nSponsor Promote: {sponsor_promote:,.2f}"
    }
