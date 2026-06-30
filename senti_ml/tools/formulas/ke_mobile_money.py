"""
Mobile Money and SACCO Formulas (Kenya)
"""

def fuliza_true_cost(amount: float, days: int = 30, currency: str = "KES") -> dict:
    daily_fee = amount * 0.01
    total_cost = daily_fee * days
    apr = 365.0
    sacco_equivalent = amount * 0.12 / 12
    return {
      "amount": amount,
      "days": days,
      "daily_fee": round(daily_fee, 2),
      "total_cost": round(total_cost, 2),
      "true_apr_pct": apr,
      "sacco_monthly_cost": round(sacco_equivalent, 2),
      "times_more_expensive": round(total_cost / sacco_equivalent, 1),
      "formatted": (
        f" FULIZA TRUE COST\n"
        f"Amount: {currency} {amount:,.0f}\n"
        f"Period: {days} days\n"
        f"\n"
        f"Daily fee (1%): {currency} {daily_fee:,.0f}\n"
        f"Total cost: {currency} {total_cost:,.0f}\n"
        f"True APR: {apr}%\n"
        f"\n"
        f"SACCO loan same amount: "
        f"{currency} {sacco_equivalent:,.0f}/month\n"
        f"Fuliza is {total_cost/sacco_equivalent:.0f}x "
        f"more expensive"
      )
    }

def calc_sacco_dividend(share_capital: float, deposit_balance: float, interest_rate: float, dividend_rate: float, currency: str = "KES") -> dict:
    """Calculates typical SACCO payouts: Interest on deposits (subject to 5% WHT) and Dividends on Share Capital."""
    gross_interest = deposit_balance * interest_rate
    wht_tax = gross_interest * 0.05
    net_interest = gross_interest - wht_tax
    
    dividends = share_capital * dividend_rate
    
    total_payout = net_interest + dividends
    
    return {
        "share_capital": share_capital,
        "deposit_balance": deposit_balance,
        "gross_interest": round(gross_interest, 2),
        "wht_deducted": round(wht_tax, 2),
        "net_interest": round(net_interest, 2),
        "dividends": round(dividends, 2),
        "total_payout": round(total_payout, 2),
        "formatted": f" SACCO PAYOUT\nDeposits: {currency} {deposit_balance:,.0f} @ {interest_rate*100:.1f}%\nGross Interest: {currency} {gross_interest:,.0f}\nLess 5% WHT: -{currency} {wht_tax:,.0f}\nNet Interest: {currency} {net_interest:,.0f}\n\nShare Capital: {currency} {share_capital:,.0f} @ {dividend_rate*100:.1f}%\nDividends: {currency} {dividends:,.0f}\n\nTotal Direct to Account: {currency} {total_payout:,.0f}"
    }

def calc_mpesa_send_fee(amount: float) -> dict:
    """Estimates M-Pesa sending fees (to a registered user) based on generic tiers."""
    fee = 0
    if 1 <= amount <= 100:
        fee = 0
    elif 101 <= amount <= 500:
        fee = 7
    elif 501 <= amount <= 1000:
        fee = 13
    elif 1001 <= amount <= 1500:
        fee = 25
    elif 1501 <= amount <= 2500:
        fee = 33
    elif 2501 <= amount <= 3500:
        fee = 53
    elif 3501 <= amount <= 5000:
        fee = 57
    elif 5001 <= amount <= 20000:
        fee = 75
    elif amount > 20000:
        fee = 105
        
    return {
        "amount": amount,
        "send_fee": fee,
        "total_deducted": amount + fee,
        "formatted": f" M-PESA SEND FEE\nAmount: KES {amount:,.0f}\nFee: KES {fee}\nTotal Deducted: KES {amount + fee:,.0f}"
    }
