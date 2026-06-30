"""
Venture Capital and Startup Cap Table Math
"""

def calc_post_money_valuation(pre_money_valuation: float, investment_amount: float) -> dict:
    post_money = pre_money_valuation + investment_amount
    return {"post_money_valuation": round(post_money, 2), "formatted": f" Post-Money: {post_money:,.2f}"}

def calc_founder_dilution(investment_amount: float, post_money_valuation: float) -> dict:
    dilution = investment_amount / post_money_valuation if post_money_valuation > 0 else 0
    return {"dilution_pct": round(dilution * 100, 4), "formatted": f" Investor Equity/Dilution: {dilution*100:.2f}%"}

def calc_share_price_priced_round(pre_money_valuation: float, fully_diluted_shares_pre_money: float) -> dict:
    price = pre_money_valuation / fully_diluted_shares_pre_money if fully_diluted_shares_pre_money > 0 else 0
    return {"share_price": round(price, 4), "formatted": f" Price Per Share: {price:.4f}"}

def calc_option_pool_drag(post_money_valuation: float, target_option_pool_pct: float) -> dict:
    """Option pool is typically carved out of the pre-money valuation, effectively lowering the price for founders"""
    pool_value = post_money_valuation * target_option_pool_pct
    return {"option_pool_value_drag": round(pool_value, 2), "formatted": f" Option Pool Value: {pool_value:,.2f} (Pre-money drag)"}

def calc_effective_pre_money(pre_money_valuation: float, option_pool_drag: float) -> dict:
    effective = pre_money_valuation - option_pool_drag
    return {"effective_pre_money": round(effective, 2), "formatted": f" Effective Pre-Money (Post-Pool): {effective:,.2f}"}

def calc_convertible_note_conversion_discount(investment_amount: float, next_round_price: float, discount_rate: float) -> dict:
    conversion_price = next_round_price * (1 - discount_rate)
    shares_issued = investment_amount / conversion_price if conversion_price > 0 else 0
    return {"conversion_price": round(conversion_price, 4), "shares_issued": round(shares_issued, 0), "formatted": f" Discount Conversion\nPrice: {conversion_price:.4f}\nShares: {shares_issued:,.0f}"}

def calc_convertible_note_conversion_cap(investment_amount: float, valuation_cap: float, next_round_pre_money_shares: float) -> dict:
    capped_price = valuation_cap / next_round_pre_money_shares if next_round_pre_money_shares > 0 else 0
    shares_issued = investment_amount / capped_price if capped_price > 0 else 0
    return {"capped_price": round(capped_price, 4), "shares_issued": round(shares_issued, 0), "formatted": f" Cap Conversion\nPrice: {capped_price:.4f}\nShares: {shares_issued:,.0f}"}

def calc_safe_conversion_best_method(investment_amount: float, next_round_price: float, next_round_pre_money_shares: float, discount_rate: float, valuation_cap: float) -> dict:
    """Calculates whether the Cap or the Discount is better for the SAFE investor"""
    discount_price = next_round_price * (1 - discount_rate)
    capped_price = valuation_cap / next_round_pre_money_shares if next_round_pre_money_shares > 0 else float('inf')
    
    effective_price = min(discount_price, capped_price)
    method_used = "Discount" if effective_price == discount_price else "Valuation Cap"
    shares_issued = investment_amount / effective_price if effective_price > 0 else 0
    
    return {
        "effective_conversion_price": round(effective_price, 4),
        "shares_issued": round(shares_issued, 0),
        "method_used": method_used,
        "formatted": f" SAFE CONVERSION ({method_used})\nPrice: {effective_price:.4f}\nShares: {shares_issued:,.0f}"
    }

def calc_liquidation_preference_payout(exit_value: float, investment_amount: float, preference_multiple: float = 1.0, participating: bool = False, ownership_pct: float = 0.0) -> dict:
    """Calculates VC payout in a downside or modest exit"""
    pref_payout = min(exit_value, investment_amount * preference_multiple)
    remaining_value = exit_value - pref_payout
    
    participation_payout = 0
    if participating and remaining_value > 0:
        participation_payout = remaining_value * ownership_pct
        
    total_payout = pref_payout + participation_payout
    founder_payout = exit_value - total_payout
    
    return {
        "vc_preference_payout": round(pref_payout, 2),
        "vc_participation_payout": round(participation_payout, 2),
        "total_vc_payout": round(total_payout, 2),
        "founder_payout": round(founder_payout, 2),
        "formatted": f" LIQUIDATION PREF EXIT\nVC Payout: {total_payout:,.2f}\nFounder Payout: {founder_payout:,.2f}"
    }
