"""
Islamic Finance and Shariah-Compliant Math
"""

def calc_mudarabah_profit_share(total_profit: float, rabb_ul_mal_ratio: float, mudarib_ratio: float) -> dict:
    """Mudarabah: Profit sharing between capital provider and manager"""
    if abs((rabb_ul_mal_ratio + mudarib_ratio) - 1.0) > 0.01:
        return {"error": "Ratios must sum to 1.0"}
    if total_profit < 0:
        return {
            "rabb_ul_mal_share": total_profit, # Capital provider bears financial loss
            "mudarib_share": 0,                # Manager loses time/effort
            "formatted": f" Loss Event. Capital Provider bears {total_profit:,.2f}"
        }
    rm_share = total_profit * rabb_ul_mal_ratio
    md_share = total_profit * mudarib_ratio
    return {
        "rabb_ul_mal_share": round(rm_share, 2),
        "mudarib_share": round(md_share, 2),
        "formatted": f" MUDARABAH PROFIT\nCapital Provider: {rm_share:,.2f}\nManager: {md_share:,.2f}"
    }

def calc_murabaha_selling_price(cost_price: float, profit_markup_pct: float, upfront_payment: float = 0) -> dict:
    """Murabaha: Cost-plus financing"""
    markup_amount = cost_price * profit_markup_pct
    selling_price = cost_price + markup_amount
    financing_amount = selling_price - upfront_payment
    return {
        "cost_price": cost_price,
        "markup_amount": round(markup_amount, 2),
        "selling_price": round(selling_price, 2),
        "financing_amount": round(financing_amount, 2),
        "formatted": f" MURABAHA PRICING\nCost: {cost_price:,.2f}\nMarkup: {markup_amount:,.2f}\nSelling Price: {selling_price:,.2f}"
    }

def calc_murabaha_installment(financing_amount: float, months: int) -> dict:
    installment = financing_amount / months if months > 0 else 0
    return {"monthly_installment": round(installment, 2), "formatted": f" Murabaha Installment: {installment:,.2f} per month"}

def calc_musharakah_profit_loss(capital_contributions: list[float], total_profit_loss: float, profit_sharing_ratios: list[float] = None) -> dict:
    """Musharakah: Joint venture partnership"""
    total_capital = sum(capital_contributions)
    if total_capital <= 0: return {"error": "Total capital must be > 0"}
    
    capital_ratios = [c / total_capital for c in capital_contributions]
    
    # In loss, it MUST be distributed strictly by capital contribution ratio
    if total_profit_loss < 0:
        distributions = [total_profit_loss * r for r in capital_ratios]
        return {"loss_distributions": [round(d, 2) for d in distributions], "formatted": " Musharakah Loss: Distributed by Capital Ratio"}
    
    # In profit, use agreed ratios (defaults to capital ratios if not provided)
    if not profit_sharing_ratios:
        profit_sharing_ratios = capital_ratios
    elif abs(sum(profit_sharing_ratios) - 1.0) > 0.01:
        return {"error": "Profit ratios must sum to 1.0"}
        
    distributions = [total_profit_loss * r for r in profit_sharing_ratios]
    return {"profit_distributions": [round(d, 2) for d in distributions], "formatted": f" Musharakah Profit Distributed"}

def calc_ijarah_rental_yield(asset_cost: float, total_rental_payments: float, residual_value: float, years: int) -> dict:
    """Ijarah: Leasing arrangement yield"""
    if asset_cost <= 0 or years <= 0: return {"error": "Invalid inputs"}
    total_inflow = total_rental_payments + residual_value
    annualized_yield = ((total_inflow / asset_cost) ** (1/years)) - 1
    return {"ijarah_yield_pct": round(annualized_yield * 100, 2), "formatted": f" Ijarah Implied Yield: {annualized_yield*100:.2f}%"}

def calc_zakat_wealth(cash: float, gold_silver_value: float, business_inventory: float, short_term_debts: float) -> dict:
    """Zakat calculation (2.5% on Nisab-eligible wealth)"""
    nisab_threshold = 50000 # Example placeholder, should be dynamically linked to gold/silver prices
    zakatable_wealth = cash + gold_silver_value + business_inventory - short_term_debts
    
    if zakatable_wealth < nisab_threshold:
        return {"zakat_due": 0, "zakatable_wealth": zakatable_wealth, "status": "Below Nisab"}
    
    zakat = zakatable_wealth * 0.025
    return {
        "zakat_due": round(zakat, 2),
        "zakatable_wealth": round(zakatable_wealth, 2),
        "formatted": f" ZAKAT DUE\nWealth: {zakatable_wealth:,.2f}\nZakat (2.5%): {zakat:,.2f}"
    }

def calc_zakat_agriculture_ushr(crop_value: float, artificially_irrigated: bool) -> dict:
    """Ushr: Zakat on agricultural produce (10% rain-fed, 5% irrigated)"""
    rate = 0.05 if artificially_irrigated else 0.10
    zakat = crop_value * rate
    return {
        "ushr_zakat_due": round(zakat, 2),
        "rate_applied": f"{rate*100}%",
        "formatted": f" USHR ZAKAT\nCrop Value: {crop_value:,.2f}\nRate: {rate*100}%\nDue: {zakat:,.2f}"
    }
