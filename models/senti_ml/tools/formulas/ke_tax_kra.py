"""
KRA Tax and Statutory Formulas (Kenya)
"""

def paye_kenya_2024(monthly_salary: float, currency: str = "KES") -> dict:
    bands = [
      (24000, 0.10),
      (32333, 0.25),
      (500000, 0.30),
      (800000, 0.325),
      (float('inf'), 0.35)
    ]
    
    tax = 0
    prev_limit = 0
    breakdown = []
    
    for limit, rate in bands:
      if monthly_salary <= prev_limit:
        break
      taxable = min(monthly_salary, limit) - prev_limit
      band_tax = taxable * rate
      tax += band_tax
      breakdown.append({
        "band": f"{currency} {prev_limit:,.0f}-{limit:,.0f}",
        "rate": f"{rate*100:.1f}%",
        "tax": round(band_tax, 2)
      })
      prev_limit = limit
    
    personal_relief = 2400
    net_tax = max(0, tax - personal_relief)
    net_salary = monthly_salary - net_tax
    effective_rate = (net_tax / monthly_salary * 100) if monthly_salary > 0 else 0
    
    return {
      "gross_salary": monthly_salary,
      "gross_tax": round(tax, 2),
      "personal_relief": personal_relief,
      "net_tax": round(net_tax, 2),
      "net_salary": round(net_salary, 2),
      "effective_rate_pct": round(effective_rate, 1),
      "breakdown": breakdown,
      "formatted": (
        f" PAYE (Kenya 2024)\n"
        f"Gross salary: {currency} {monthly_salary:,.0f}\n"
        f"\n"
        f"Tax before relief: {currency} {tax:,.0f}\n"
        f"Personal relief: {currency} {personal_relief:,.0f}\n"
        f"NET TAX: {currency} {net_tax:,.0f}\n"
        f"\n"
        f"Net salary: {currency} {net_salary:,.0f}\n"
        f"Effective rate: {effective_rate:.1f}%"
      )
    }

def turnover_tax_kenya(annual_revenue: float, currency: str = "KES") -> dict:
    # AUDIT FIX (audit Part J2): the 2023 Finance Act raised the Turnover Tax
    # lower threshold from KES 500,000 to KES 1,000,000. Businesses between
    # 500k and 1M are NOT liable for ToT and were previously charged 3%.
    if annual_revenue < 1000000:
      return {"applicable": False, "reason": "Below KSh 1,000,000 threshold", "tax": 0}
    if annual_revenue > 25000000:
      return {"applicable": False, "reason": "Above KSh 25M — use Corporate Tax", "tax": 0, "note": "Consult CPA-K"}
    
    annual_tax = annual_revenue * 0.03
    monthly_tax = annual_tax / 12
    return {
      "applicable": True,
      "annual_revenue": annual_revenue,
      "tax_rate": "3%",
      "annual_tax": round(annual_tax, 2),
      "monthly_tax": round(monthly_tax, 2),
      "formatted": (
        f" KRA TURNOVER TAX\n"
        f"Annual revenue: {currency} {annual_revenue:,.0f}\n"
        f"Rate: 3%\n"
        f"\n"
        f"Annual tax: {currency} {annual_tax:,.0f}\n"
        f"Monthly payment: {currency} {monthly_tax:,.0f}\n"
      )
    }

def vat_kenya(revenue: float, vat_rate: float = 0.16, vat_inclusive: bool = True) -> dict:
    # A-31 (cross-engine parity): the Rust fee/ engine's `vat_kenya` treats its
    # amount as VAT-EXCLUSIVE (vat = amount * 16%, total = amount + vat), while
    # this function's audited default treats `revenue` as VAT-INCLUSIVE. Same
    # name, two conventions. The default is unchanged (callers rely on it);
    # pass vat_inclusive=False to get the Rust-engine convention.
    if not vat_inclusive:
      vat_excl = revenue
      vat_amt = revenue * vat_rate
      return {
        "gross_revenue": round(revenue + vat_amt, 2),
        "revenue_excl_vat": round(vat_excl, 2),
        "vat_collected": round(vat_amt, 2),
        "vat_rate": f"{vat_rate*100:.0f}%",
        "registration_required": revenue * 12 > 5000000,
        "formatted": (
          f" VAT (Kenya)\n"
          f"Net Revenue:    KES {vat_excl:,.0f}\n"
          f"VAT Collected:  KES {vat_amt:,.0f}\n"
          f"Revenue (incl): KES {vat_excl + vat_amt:,.0f}\n"
        )
      }
    # AUDIT FIX (audit Part J2): previously computed vat_amount = revenue * rate
    # (exclusive convention) while also computing revenue_excl_vat = revenue /
    # (1+rate) (inclusive convention). The two contradicted, overstating VAT by
    # ~16% on a VAT-inclusive sale (1,160 -> reported 185.60 instead of 160).
    # The formatted output labels revenue as "(incl)", so treat it as VAT-
    # inclusive and derive VAT as the difference — now internally consistent:
    # gross - net == vat_collected.
    revenue_excl_vat = revenue / (1 + vat_rate)
    vat_amount = revenue - revenue_excl_vat
    return {
      "gross_revenue": revenue,
      "revenue_excl_vat": round(revenue_excl_vat, 2),
      "vat_collected": round(vat_amount, 2),
      "vat_rate": f"{vat_rate*100:.0f}%",
      "registration_required": revenue * 12 > 5000000,
      "formatted": (
        f" VAT (Kenya)\n"
        f"Revenue (incl): KES {revenue:,.0f}\n"
        f"VAT Collected:  KES {vat_amount:,.0f}\n"
        f"Net Revenue:    KES {revenue_excl_vat:,.0f}\n"
      )
    }

def withholding_tax_kenya(payment_amount: float, payment_type: str) -> dict:
    rates = {
      "rent": 0.12, "dividends": 0.05, "interest": 0.15,
      "royalties": 0.05, "management_fees": 0.05, "professional_fees": 0.05, "contractual_fees": 0.03
    }
    rate = rates.get(payment_type.lower(), 0)
    wht = payment_amount * rate
    net_payment = payment_amount - wht
    return {
      "gross_payment": payment_amount,
      "payment_type": payment_type,
      "wht_rate": f"{rate*100:.0f}%",
      "wht_amount": round(wht, 2),
      "net_to_payee": round(net_payment, 2),
      "formatted": (
        f" WITHHOLDING TAX (Kenya)\n"
        f"Gross Payment: KES {payment_amount:,.0f}\n"
        f"Type:          {payment_type.title()}\n"
        f"WHT Amount:    KES {wht:,.0f}\n"
        f"Net to Payee:  KES {net_payment:,.0f}"
      )
    }

def calc_shif_deduction(monthly_salary: float, currency: str = "KES") -> dict:
    """Calculates the Social Health Insurance Fund (SHIF) deduction at 2.75% of gross pay."""
    # AUDIT FIX (audit Part J2): SHIF has a statutory minimum contribution of
    # KES 300/month. Previously low earners were under-deducted (e.g. a 1,000
    # salary returned 27.50). Apply the floor.
    rate = 0.0275
    SHIF_MIN = 300.0
    deduction = max(SHIF_MIN, monthly_salary * rate)
    return {
        "gross_salary": monthly_salary,
        "shif_rate_pct": rate * 100,
        "shif_minimum": SHIF_MIN,
        "shif_deduction": round(deduction, 2),
        "formatted": f" SHIF DEDUCTION\nGross Salary: {currency} {monthly_salary:,.0f}\nSHIF (2.75%): {currency} {deduction:,.0f}"
    }

def calc_housing_levy(monthly_salary: float, currency: str = "KES") -> dict:
    """Calculates the Affordable Housing Levy (1.5% employee, 1.5% employer)."""
    rate = 0.015
    employee_deduction = monthly_salary * rate
    employer_contribution = monthly_salary * rate
    return {
        "gross_salary": monthly_salary,
        "employee_deduction": round(employee_deduction, 2),
        "employer_contribution": round(employer_contribution, 2),
        "total_levy_remitted": round(employee_deduction + employer_contribution, 2),
        "formatted": f" HOUSING LEVY\nGross Salary: {currency} {monthly_salary:,.0f}\nEmployee Deduction (1.5%): {currency} {employee_deduction:,.0f}\nEmployer Contribution (1.5%): {currency} {employer_contribution:,.0f}"
    }

def calc_nssf_tier_1_and_2(monthly_salary: float, currency: str = "KES") -> dict:
    """Calculates the 2024 NSSF Tier 1 and Tier 2 contributions (6% matched by employer).

    Real fix (multi-persona audit, verified live 2026-08-12): this and the
    Rust fee/ engine (fee/jurisdictions/kenya/rules_2025.json, used by chat)
    used to independently hardcode two DIFFERENT NSSF tier schedules - same
    product, two different statutory answers depending on which surface a
    customer hit. fee/jurisdictions/kenya/rules_2025.json's `_nssf_tiers_note`
    is now the canonical explanation; this file's constants are kept in sync
    with it manually (7,000/36,000 as of this fix) since Python and Rust
    don't share a config loader. If you change one, change the other -
    tests/regression/nssf_cross_engine_check.py asserts they still agree.
    """
    # 2024 Lower Limit = 7000, Upper Limit = 36000
    lower_limit = 7000
    upper_limit = 36000
    rate = 0.06

    tier_1_pensionable = min(monthly_salary, lower_limit)
    tier_1_deduction = tier_1_pensionable * rate

    tier_2_pensionable = max(0, min(monthly_salary, upper_limit) - lower_limit)
    tier_2_deduction = tier_2_pensionable * rate

    total_employee_deduction = tier_1_deduction + tier_2_deduction
    employer_contribution = total_employee_deduction

    return {
        "gross_salary": monthly_salary,
        "tier_1_employee": round(tier_1_deduction, 2),
        "tier_2_employee": round(tier_2_deduction, 2),
        "total_employee_deduction": round(total_employee_deduction, 2),
        "employer_contribution": round(employer_contribution, 2),
        "total_remitted": round(total_employee_deduction + employer_contribution, 2),
        "formatted": f" NSSF CONTRIBUTIONS (2024)\nTier 1 Deduction: {currency} {tier_1_deduction:,.0f}\nTier 2 Deduction: {currency} {tier_2_deduction:,.0f}\nTotal Deduction: {currency} {total_employee_deduction:,.0f}\nEmployer Match: {currency} {employer_contribution:,.0f}"
    }
