"""
Real Estate Formulas (Kenya)

Stamp duty and capital gains tax rates come from the Kenya rule version in force (fee/jurisdictions/kenya/rules_*.json,
fields stamp_duty_rate_urban/rural and cgt_rate), the same files the Rust engine reads (queue A-30). A date no
version covers raises rule_versions.NoRuleError.
"""
try:  # imported as formulas.ke_real_estate (fee_engine service) or top-level (formula_registry adds this folder)
    from .rule_versions import select_pack as _select_pack
except ImportError:
    from rule_versions import select_pack as _select_pack


def calc_stamp_duty(property_value: float, is_urban: bool = True, currency: str = "KES", as_of=None) -> dict:
    """Stamp Duty on a property transfer in Kenya: the urban (4%) or rural (2%) rate of the version in force.
    Same algorithm as Rust stamp_duty_kenya / taxation::kenya_stamp_duty."""
    pack = _select_pack("kenya", as_of)
    rules = pack["rules"]
    rate = rules["stamp_duty_rate_urban"] if is_urban else rules["stamp_duty_rate_rural"]
    duty = property_value * rate
    return {
        "property_value": property_value,
        "is_urban": is_urban,
        "stamp_duty_rate": rate,
        "duty_payable": round(duty, 2),
        "rule_version": pack["version"],
        "formatted": f" STAMP DUTY\nProperty Value: {currency} {property_value:,.0f}\nRate: {rate*100:g}%\nDuty Payable: {currency} {duty:,.0f}"
    }

def calc_capital_gains_tax_property(transfer_value: float, acquisition_cost: float, incidental_costs: float = 0, currency: str = "KES", as_of=None) -> dict:
    """Capital Gains Tax on a property transfer in Kenya: max(0, transfer value - adjusted cost) x cgt_rate of the
    version in force (15%). Same algorithm as Rust capital_gains_tax with cost_basis = acquisition + incidental."""
    pack = _select_pack("kenya", as_of)
    rate = pack["rules"]["cgt_rate"]
    adjusted_cost = acquisition_cost + incidental_costs
    gain = max(0, transfer_value - adjusted_cost)
    tax = gain * rate
    return {
        "transfer_value": transfer_value,
        "adjusted_cost": adjusted_cost,
        "capital_gain": gain,
        "cgt_rate": rate,
        "cgt_payable": round(tax, 2),
        "rule_version": pack["version"],
        "formatted": f" CAPITAL GAINS TAX ({rate*100:g}%)\nTransfer Value: {currency} {transfer_value:,.0f}\nAdjusted Cost: {currency} {adjusted_cost:,.0f}\nNet Gain: {currency} {gain:,.0f}\nCGT Payable: {currency} {tax:,.0f}"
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
