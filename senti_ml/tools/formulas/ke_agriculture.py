"""
Agriculture and Trade Formulas (Kenya)
"""

def calc_tea_bonus(kgs_delivered: float, factory_rate_per_kg: float, currency: str = "KES") -> dict:
    """Calculates KTDA annual tea bonus."""
    gross_bonus = kgs_delivered * factory_rate_per_kg
    # Assuming standard 1% deduction for various union/sacco dues (simplified for example)
    deductions = gross_bonus * 0.01 
    net_bonus = gross_bonus - deductions
    
    return {
        "kgs_delivered": kgs_delivered,
        "factory_rate": factory_rate_per_kg,
        "gross_bonus": round(gross_bonus, 2),
        "net_bonus": round(net_bonus, 2),
        "formatted": f" KTDA TEA BONUS\nDelivered: {kgs_delivered:,.0f} kgs\nRate: {currency} {factory_rate_per_kg}/kg\nGross Bonus: {currency} {gross_bonus:,.0f}\nNet Bonus: {currency} {net_bonus:,.0f}"
    }

def calc_import_declaration_fee(customs_value: float, currency: str = "KES") -> dict:
    """Calculates Import Declaration Fee (IDF) in Kenya (typically 2.5% of customs value)."""
    idf_rate = 0.025
    fee = customs_value * idf_rate
    return {
        "customs_value": customs_value,
        "idf_rate": idf_rate,
        "idf_payable": round(fee, 2),
        "formatted": f" IMPORT DECLARATION FEE\nCustoms Value: {currency} {customs_value:,.0f}\nRate: 2.5%\nIDF Payable: {currency} {fee:,.0f}"
    }
