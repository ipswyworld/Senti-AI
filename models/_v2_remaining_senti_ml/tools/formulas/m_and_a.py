"""
Investment Banking: Mergers and Acquisitions (M&A)
"""

def target_equity_value(offer_price_per_share: float, fully_diluted_shares_outstanding: float) -> dict:
    equity_value = offer_price_per_share * fully_diluted_shares_outstanding
    return {"target_equity_value": round(equity_value, 2), "formatted": f" Target Equity Value: {equity_value:,.2f}"}

def control_premium(offer_price: float, unaffected_pre_deal_price: float) -> dict:
    premium = (offer_price - unaffected_pre_deal_price) / unaffected_pre_deal_price if unaffected_pre_deal_price > 0 else 0
    return {"control_premium_pct": round(premium * 100, 2), "formatted": f" Control Premium: {premium*100:.2f}%"}

def synergy_value(pv_combined_firm: float, pv_acquirer_standalone: float, pv_target_standalone: float) -> dict:
    synergy = pv_combined_firm - (pv_acquirer_standalone + pv_target_standalone)
    return {"synergy_value": round(synergy, 2), "formatted": f" M&A Synergy Value: {synergy:,.2f}"}

def exchange_ratio(offer_price_per_target_share: float, acquirer_share_price: float) -> dict:
    ratio = offer_price_per_target_share / acquirer_share_price if acquirer_share_price > 0 else 0
    return {"exchange_ratio": round(ratio, 4), "formatted": f" Share Exchange Ratio: {ratio:.4f}x"}

def new_shares_issued(target_shares_outstanding: float, exchange_ratio: float) -> dict:
    new_shares = target_shares_outstanding * exchange_ratio
    return {"new_shares_issued": round(new_shares, 0), "formatted": f" New Shares Issued: {new_shares:,.0f}"}

def accretion_dilution_eps(acquirer_net_income: float, target_net_income: float, post_tax_synergies: float, acquirer_shares: float, new_shares: float, acquirer_pre_deal_eps: float) -> dict:
    combined_net_income = acquirer_net_income + target_net_income + post_tax_synergies
    combined_shares = acquirer_shares + new_shares
    post_deal_eps = combined_net_income / combined_shares if combined_shares > 0 else 0
    difference = post_deal_eps - acquirer_pre_deal_eps
    status = "Accretive" if difference > 0 else ("Dilutive" if difference < 0 else "Neutral")
    
    return {
        "combined_net_income": round(combined_net_income, 2),
        "post_deal_eps": round(post_deal_eps, 2),
        "eps_change": round(difference, 2),
        "status": status,
        "formatted": f" ACCRETION/DILUTION\nPost-Deal EPS: {post_deal_eps:.2f}\nChange: {difference:+.2f} ({status})"
    }

def post_merger_ev_to_ebitda(acquirer_ev: float, target_ev: float, acquirer_ebitda: float, target_ebitda: float, synergies_ebitda: float) -> dict:
    combined_ev = acquirer_ev + target_ev
    combined_ebitda = acquirer_ebitda + target_ebitda + synergies_ebitda
    multiple = combined_ev / combined_ebitda if combined_ebitda > 0 else 0
    return {"post_merger_ev_ebitda": round(multiple, 2), "formatted": f" Post-Merger EV/EBITDA: {multiple:.2f}x"}
