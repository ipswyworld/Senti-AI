"""
Real Estate Formulas (Kenya)
"""

def calc_stamp_duty(property_value: float, is_urban: bool = True, currency: str = "KES") -> dict:
    """Calculates Stamp Duty in Kenya (4% Urban, 2% Rural)."""
    rate = 0.04 if is_urban else 0.02
    duty = property_value * rate
    return {
        "property_value": property_value,
        "is_urban": is_urban,
        "stamp_duty_rate": rate,
        "duty_payable": round(duty, 2),
        "formatted": f" STAMP DUTY\nProperty Value: {currency} {property_value:,.0f}\nRate: {rate*100}%\nDuty Payable: {currency} {duty:,.0f}"
    }

def calc_capital_gains_tax_property(transfer_value: float, acquisition_cost: float, incidental_costs: float = 0, currency: str = "KES") -> dict:
    """Calculates Capital Gains Tax on property transfer in Kenya (15%)."""
    adjusted_cost = acquisition_cost + incidental_costs
    gain = max(0, transfer_value - adjusted_cost)
    tax = gain * 0.15
    return {
        "transfer_value": transfer_value,
        "adjusted_cost": adjusted_cost,
        "capital_gain": gain,
        "cgt_payable": round(tax, 2),
        "formatted": f" CAPITAL GAINS TAX (15%)\nTransfer Value: {currency} {transfer_value:,.0f}\nAdjusted Cost: {currency} {adjusted_cost:,.0f}\nNet Gain: {currency} {gain:,.0f}\nCGT Payable: {currency} {tax:,.0f}"
    }

def rental_yield(annual_rent: float, property_value: float) -> dict:
    """Calculates Gross Rental Yield."""
    yield_pct = (annual_rent / property_value) * 100 if property_value > 0 else 0
    return {
        "annual_rent": annual_rent,
        "property_value": property_value,
        "gross_yield_pct": round(yield_pct, 2),
        "formatted": f" RENTAL YIELD\nGross Yield: {yield_pct:.2f}%"
    }
