"""
KRA Tax and Statutory Formulas (Kenya)

Every rate, band and limit here comes from the Kenya rule version in force on the date asked about
(fee/jurisdictions/kenya/rules_*.json, through rule_versions.select_pack), the same files the Rust fee/ engine
compiles in. Nothing is hardcoded, so the two engines cannot drift and a question about a past date is answered
with the rules of that date. A date no version covers raises rule_versions.NoRuleError (code NO_RULE).

Each result carries `rule_version` (e.g. "KE-2024-12-27") and the pack's `unverified` list.
"""
from datetime import date
from typing import Optional

from .rule_versions import NoRuleError, select_pack  # noqa: F401  (NoRuleError re-exported for callers)


class RuleNotApplicableError(LookupError):
    """The rule version in force has no such charge on that date (e.g. SHIF before 1 Oct 2024)."""

    code = "NO_RULE"


def _pack(as_of: Optional[date]):
    pack = select_pack("kenya", as_of)
    return pack, pack["rules"]


def _r2(x: float) -> float:
    return round(x + 0.0, 2)


def _nssf_employee(salary: float, rules: dict) -> float:
    total, remaining = 0.0, salary
    for tier in rules["nssf_tiers"]:
        if remaining <= 0:
            break
        taxable = min(remaining, tier["to"] - tier["from"])
        total += taxable * tier["employee_rate"]
        remaining -= taxable
    return total


def _shif(salary: float, rules: dict) -> float:
    if rules["sha_rate"] <= 0:
        return 0.0
    return max(salary * rules["sha_rate"], rules.get("sha_minimum", 0.0))


def paye_kenya_2024(monthly_salary: float, currency: str = "KES", as_of: Optional[date] = None,
                    apply_deductions: bool = True) -> dict:
    """Monthly PAYE on `monthly_salary` (gross pay) under the rules in force on `as_of` (default today).

    The contributions the rule version makes deductible are taken off first: NSSF; plus SHIF and the Housing Levy
    from 27 Dec 2024 (Tax Laws (Amendment) Act 2024). Before that date the affordable housing relief (15% of the
    levy, capped) is credited against the tax. `apply_deductions=False` applies the bands to the input as given
    (no deductions, no housing relief), for band arithmetic only.
    """
    pack, rules = _pack(as_of)
    nssf = _nssf_employee(monthly_salary, rules)
    shif = _shif(monthly_salary, rules)
    levy = monthly_salary * rules["housing_levy_rate"]
    contributions = {"nssf": nssf, "shif": shif, "housing_levy": levy}
    deductible = sum(contributions[d] for d in rules.get("paye_deductions", [])) if apply_deductions else 0.0
    taxable = max(0.0, monthly_salary - deductible)

    tax, breakdown = 0.0, []
    for band in rules["paye_bands"]:
        lower, upper = band["from"], band["to"] if band["to"] is not None else float("inf")
        if taxable <= lower:
            break
        in_band = min(taxable, upper) - lower
        band_tax = in_band * band["rate"]
        tax += band_tax
        breakdown.append({
            "band": f"{currency} {lower:,.0f}-{upper:,.0f}",
            "rate": f"{band['rate'] * 100:.1f}%",
            "tax": round(band_tax, 2),
        })

    personal_relief = rules["personal_relief"]
    housing_relief = 0.0
    if apply_deductions and rules.get("housing_levy_relief_rate", 0) > 0:
        housing_relief = min(levy * rules["housing_levy_relief_rate"], rules.get("housing_levy_relief_cap", 0.0))
    net_tax = max(0.0, tax - personal_relief - housing_relief)
    net_salary = monthly_salary - net_tax
    effective_rate = (net_tax / monthly_salary * 100) if monthly_salary > 0 else 0

    return {
        "gross_salary": monthly_salary,
        "taxable_pay": _r2(taxable),
        "deductions_before_tax": {k: _r2(v) for k, v in contributions.items()
                                  if apply_deductions and k in rules.get("paye_deductions", [])},
        "gross_tax": round(tax, 2),
        "personal_relief": personal_relief,
        "housing_relief": _r2(housing_relief),
        "net_tax": round(net_tax, 2),
        "net_salary": round(net_salary, 2),
        "effective_rate_pct": round(effective_rate, 1),
        "breakdown": breakdown,
        "rule_version": pack["version"],
        "unverified": list(pack.get("unverified", [])),
        "formatted": (
            f" PAYE (Kenya, rules {pack['version']})\n"
            f"Gross salary: {currency} {monthly_salary:,.0f}\n"
            f"Taxable pay: {currency} {taxable:,.0f}\n"
            f"\n"
            f"Tax before relief: {currency} {tax:,.0f}\n"
            f"Personal relief: {currency} {personal_relief:,.0f}\n"
            + (f"Housing relief: {currency} {housing_relief:,.0f}\n" if housing_relief else "")
            + f"NET TAX: {currency} {net_tax:,.0f}\n"
            f"\n"
            f"Effective rate: {effective_rate:.1f}%"
        ),
    }


def paye_kenya(monthly_salary: float, currency: str = "KES", as_of: Optional[date] = None) -> dict:
    """Alias without the year in the name: the year comes from `as_of`."""
    return paye_kenya_2024(monthly_salary, currency, as_of)


def turnover_tax_kenya(annual_revenue: float, currency: str = "KES", as_of: Optional[date] = None) -> dict:
    """Turnover Tax on annual gross turnover, at the rate and inside the window of the version in force.

    3% until 18 Mar 2024, 1.5% from 19 Mar 2024 (KRA ToT guide, Oct 2024); window KES 1M-25M a year.
    """
    pack, rules = _pack(as_of)
    lo, hi = rules.get("tot_band_min", 0.0), rules.get("tot_band_max")
    if annual_revenue < lo:
        return {"applicable": False, "reason": f"Below KSh {lo:,.0f} threshold", "tax": 0,
                "rule_version": pack["version"]}
    if hi is not None and annual_revenue > hi:
        return {"applicable": False, "reason": f"Above KSh {hi:,.0f}: income tax applies instead", "tax": 0,
                "note": "Consult CPA-K", "rule_version": pack["version"]}

    rate = rules["tot_rate"]
    annual_tax = annual_revenue * rate
    monthly_tax = annual_tax / 12
    return {
        "applicable": True,
        "annual_revenue": annual_revenue,
        "tax_rate": f"{rate * 100:g}%",
        "rate": rate,
        "annual_tax": round(annual_tax, 2),
        "monthly_tax": round(monthly_tax, 2),
        "rule_version": pack["version"],
        "unverified": list(pack.get("unverified", [])),
        "formatted": (
            f" KRA TURNOVER TAX (rules {pack['version']})\n"
            f"Annual revenue: {currency} {annual_revenue:,.0f}\n"
            f"Rate: {rate * 100:g}%\n"
            f"\n"
            f"Annual tax: {currency} {annual_tax:,.0f}\n"
            f"Monthly payment: {currency} {monthly_tax:,.0f}\n"
        ),
    }


def vat_kenya(revenue: float, vat_rate: Optional[float] = None, vat_inclusive: bool = False,
              as_of: Optional[date] = None) -> dict:
    """VAT on `revenue`. Default (owner decision 2026-12-07, A-31): `revenue` is VAT-EXCLUSIVE, the same as the
    Rust engine and the invoicing engine (1,000 -> 160 VAT). Pass vat_inclusive=True for a VAT-inclusive amount
    (1,160 -> 160 VAT). The rate defaults to the standard rate of the version in force."""
    pack, rules = _pack(as_of)
    rate = rules["vat_standard_rate"] if vat_rate is None else vat_rate
    if not vat_inclusive:
        vat_excl, vat_amt = revenue, revenue * rate
        return {
            "gross_revenue": round(revenue + vat_amt, 2),
            "revenue_excl_vat": round(vat_excl, 2),
            "vat_collected": round(vat_amt, 2),
            "vat_rate": f"{rate * 100:.0f}%",
            "vat_inclusive": False,
            "registration_required": revenue * 12 > rules["vat_registration_threshold"],
            "rule_version": pack["version"],
            "formatted": (
                f" VAT (Kenya)\n"
                f"Net Revenue:    KES {vat_excl:,.0f}\n"
                f"VAT Collected:  KES {vat_amt:,.0f}\n"
                f"Revenue (incl): KES {vat_excl + vat_amt:,.0f}\n"
            ),
        }
    revenue_excl_vat = revenue / (1 + rate)
    vat_amount = revenue - revenue_excl_vat
    return {
        "gross_revenue": revenue,
        "revenue_excl_vat": round(revenue_excl_vat, 2),
        "vat_collected": round(vat_amount, 2),
        "vat_rate": f"{rate * 100:.0f}%",
        "vat_inclusive": True,
        "registration_required": revenue * 12 > rules["vat_registration_threshold"],
        "rule_version": pack["version"],
        "formatted": (
            f" VAT (Kenya)\n"
            f"Revenue (incl): KES {revenue:,.0f}\n"
            f"VAT Collected:  KES {vat_amount:,.0f}\n"
            f"Net Revenue:    KES {revenue_excl_vat:,.0f}\n"
        ),
    }


# Older spellings of the payment types (registry_fallback, agent tools) -> the rule-pack keys.
_WHT_ALIASES = {"dividend": "dividends", "royalty": "royalties", "management": "management_fees",
                "professional": "professional_fees", "consultancy": "professional_fees",
                "contractual": "contractual_fees"}


def wht_rates_kenya(resident: bool = True, as_of: Optional[date] = None) -> dict:
    """Every withholding rate of the version in force, by payment type. All of them come from the rule pack
    (wht_rates_resident / wht_rates_non_resident, plus the two resident rent fields), shared with the Rust engine
    (JurisdictionRules::wht_rate); none is hardcoded here any more (queue A-30)."""
    _, rules = _pack(as_of)
    if resident:
        rates = dict(rules["wht_rates_resident"])
        rates["rent"] = rates["commercial_rent"] = rules["wht_rent_commercial_resident"]
        rates["residential_rent"] = rules["rental_income_tax_residential"]
    else:
        rates = dict(rules["wht_rates_non_resident"])
        if "rent" in rates:
            rates["commercial_rent"] = rates["residential_rent"] = rates["rent"]
    return rates


def withholding_tax_kenya(payment_amount: float, payment_type: str, as_of: Optional[date] = None,
                          resident: bool = True) -> dict:
    """Withholding on a payment, at the rate of the rule version in force. Residents: "rent" / "commercial_rent"
    10%; "residential_rent" 7.5% (monthly rental income tax, from 1 Jan 2024); dividends, interest, royalties,
    management/professional/contractual fees. `resident=False` uses the non-resident rates.
    It used to charge 12% on any rent. An unknown payment type is refused instead of silently withholding 0."""
    pack, _ = _pack(as_of)
    kind = payment_type.lower().strip()
    kind = _WHT_ALIASES.get(kind, kind)
    rates = wht_rates_kenya(resident, as_of)
    if kind not in rates:
        raise ValueError(f"unknown payment type {payment_type!r}; expected one of {sorted(rates)}")
    rate = rates[kind]
    wht = payment_amount * rate
    net_payment = payment_amount - wht
    return {
        "gross_payment": payment_amount,
        "payment_type": payment_type,
        "wht_rate": f"{rate * 100:g}%",
        "wht_amount": round(wht, 2),
        "net_to_payee": round(net_payment, 2),
        "resident": resident,
        "rule_version": pack["version"],
        "formatted": (
            f" WITHHOLDING TAX (Kenya)\n"
            f"Gross Payment: KES {payment_amount:,.0f}\n"
            f"Type:          {payment_type.title()}\n"
            f"WHT Amount:    KES {wht:,.0f}\n"
            f"Net to Payee:  KES {net_payment:,.0f}"
        ),
    }


def calc_shif_deduction(monthly_salary: float, currency: str = "KES", as_of: Optional[date] = None) -> dict:
    """SHIF: 2.75% of gross pay with a KES 300 minimum, from 1 Oct 2024. Earlier dates raise
    RuleNotApplicableError (NHIF's banded table applied and is not modelled)."""
    pack, rules = _pack(as_of)
    if rules["sha_rate"] <= 0:
        raise RuleNotApplicableError(
            f"NO_RULE: SHIF did not apply under {pack['version']} (NHIF's banded contributions applied until "
            f"2024-09-30 and are not modelled)")
    rate, minimum = rules["sha_rate"], rules.get("sha_minimum", 0.0)
    deduction = max(minimum, monthly_salary * rate)
    return {
        "gross_salary": monthly_salary,
        "shif_rate_pct": rate * 100,
        "shif_minimum": minimum,
        "shif_deduction": round(deduction, 2),
        "rule_version": pack["version"],
        "formatted": f" SHIF DEDUCTION\nGross Salary: {currency} {monthly_salary:,.0f}\nSHIF ({rate * 100:g}%): {currency} {deduction:,.0f}",
    }


def calc_housing_levy(monthly_salary: float, currency: str = "KES", as_of: Optional[date] = None) -> dict:
    """Affordable Housing Levy: employee and employer each pay the rate of the version in force (1.5%)."""
    pack, rules = _pack(as_of)
    rate = rules["housing_levy_rate"]
    employee_deduction = monthly_salary * rate
    employer_contribution = monthly_salary * rate
    return {
        "gross_salary": monthly_salary,
        "employee_deduction": round(employee_deduction, 2),
        "employer_contribution": round(employer_contribution, 2),
        "total_levy_remitted": round(employee_deduction + employer_contribution, 2),
        "rule_version": pack["version"],
        "formatted": f" HOUSING LEVY\nGross Salary: {currency} {monthly_salary:,.0f}\nEmployee Deduction ({rate * 100:g}%): {currency} {employee_deduction:,.0f}\nEmployer Contribution ({rate * 100:g}%): {currency} {employer_contribution:,.0f}",
    }


def calc_nssf_tier_1_and_2(monthly_salary: float, currency: str = "KES", as_of: Optional[date] = None) -> dict:
    """NSSF Tier I and Tier II (6% employee, matched by the employer) up to the limits of the phase in force:
    Year 2 7,000/36,000; Year 3 8,000/72,000 from 1 Feb 2025; Year 4 9,000/108,000 from 1 Feb 2026.
    tests/regression/nssf_cross_engine_check.py checks Python and Rust agree on every version."""
    pack, rules = _pack(as_of)
    tiers = rules["nssf_tiers"]
    tier_1 = min(monthly_salary, tiers[0]["to"] - tiers[0]["from"]) * tiers[0]["employee_rate"]
    tier_2 = 0.0
    if len(tiers) > 1:
        t = tiers[1]
        tier_2 = max(0.0, min(monthly_salary, t["to"]) - t["from"]) * t["employee_rate"]
    total_employee_deduction = tier_1 + tier_2
    employer_contribution = total_employee_deduction
    return {
        "gross_salary": monthly_salary,
        "tier_1_employee": round(tier_1, 2),
        "tier_2_employee": round(tier_2, 2),
        "total_employee_deduction": round(total_employee_deduction, 2),
        "employer_contribution": round(employer_contribution, 2),
        "total_remitted": round(total_employee_deduction + employer_contribution, 2),
        "lower_earnings_limit": tiers[0]["to"],
        "upper_earnings_limit": tiers[-1]["to"],
        "rule_version": pack["version"],
        "formatted": f" NSSF CONTRIBUTIONS ({pack['version']})\nTier 1 Deduction: {currency} {tier_1:,.0f}\nTier 2 Deduction: {currency} {tier_2:,.0f}\nTotal Deduction: {currency} {total_employee_deduction:,.0f}\nEmployer Match: {currency} {employer_contribution:,.0f}",
    }
