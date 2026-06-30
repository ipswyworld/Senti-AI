"""
Insurance and Actuarial Formulas
"""

def calc_loss_ratio(incurred_losses: float, earned_premiums: float) -> dict:
    ratio = (incurred_losses / earned_premiums) if earned_premiums > 0 else 0
    return {
        "incurred_losses": incurred_losses,
        "earned_premiums": earned_premiums,
        "loss_ratio_pct": round(ratio * 100, 2),
        "status": "Healthy" if ratio < 0.65 else ("Warning" if ratio < 0.80 else "Critical"),
        "formatted": f" LOSS RATIO\nRatio: {ratio*100:.2f}%"
    }

def calc_expense_ratio(underwriting_expenses: float, written_premiums: float) -> dict:
    ratio = (underwriting_expenses / written_premiums) if written_premiums > 0 else 0
    return {
        "underwriting_expenses": underwriting_expenses,
        "written_premiums": written_premiums,
        "expense_ratio_pct": round(ratio * 100, 2),
        "formatted": f" EXPENSE RATIO\nRatio: {ratio*100:.2f}%"
    }

def calc_combined_ratio(loss_ratio_pct: float, expense_ratio_pct: float) -> dict:
    combined = loss_ratio_pct + expense_ratio_pct
    return {
        "loss_ratio_pct": loss_ratio_pct,
        "expense_ratio_pct": expense_ratio_pct,
        "combined_ratio_pct": combined,
        "profitability": "Underwriting Profit" if combined < 100 else "Underwriting Loss",
        "formatted": f" COMBINED RATIO\nCombined Ratio: {combined:.2f}%\nResult: {'Profit' if combined < 100 else 'Loss'}"
    }

def calc_health_copay(claim_amount: float, copay_pct: float = 0.20, deductible: float = 0, currency: str = "KES") -> dict:
    after_deductible = max(0, claim_amount - deductible)
    patient_copay = after_deductible * copay_pct
    insurer_pays = after_deductible - patient_copay
    total_patient_cost = deductible + patient_copay
    return {
        "claim_amount": claim_amount,
        "deductible": deductible,
        "patient_copay": round(patient_copay, 2),
        "total_patient_cost": round(total_patient_cost, 2),
        "insurer_pays": round(insurer_pays, 2),
        "formatted": f" HEALTH CLAIM\nTotal Claim: {currency} {claim_amount:,.0f}\nPatient Pays: {currency} {total_patient_cost:,.0f}\nInsurer Pays: {currency} {insurer_pays:,.0f}"
    }

def calc_prorated_refund(annual_premium: float, days_used: int) -> dict:
    days_in_year = 365
    if days_used >= days_in_year:
        return {"refund": 0, "formatted": "No refund due."}
    daily_rate = annual_premium / days_in_year
    premium_used = daily_rate * days_used
    refund = annual_premium - premium_used
    # Typically insurers deduct an admin fee for cancellation, assume 10% of refund
    admin_fee = refund * 0.10
    net_refund = refund - admin_fee
    return {
        "annual_premium": annual_premium,
        "days_used": days_used,
        "gross_refund": round(refund, 2),
        "admin_fee": round(admin_fee, 2),
        "net_refund": round(net_refund, 2),
        "formatted": f" CANCELLATION REFUND\nDays Used: {days_used}/365\nGross Refund: KES {refund:,.0f}\nAdmin Fee: KES {admin_fee:,.0f}\nNet Refund: KES {net_refund:,.0f}"
    }

def calc_term_life_premium_estimate(age: int, cover_amount: float, smoker: bool = False) -> dict:
    """Rough actuarial estimate for term life annual premium."""
    base_rate_per_1000 = 2.0
    if age > 30:
        base_rate_per_1000 += (age - 30) * 0.15
    if age > 50:
        base_rate_per_1000 += (age - 50) * 0.30
        
    if smoker:
        base_rate_per_1000 *= 1.75
        
    annual_premium = (cover_amount / 1000) * base_rate_per_1000
    
    return {
        "age": age,
        "cover_amount": cover_amount,
        "smoker": smoker,
        "estimated_annual_premium": round(annual_premium, 2),
        "estimated_monthly_premium": round(annual_premium / 12, 2),
        "formatted": f" TERM LIFE ESTIMATE\nCover: KES {cover_amount:,.0f}\nEst. Annual: KES {annual_premium:,.0f}\nEst. Monthly: KES {annual_premium/12:,.0f}"
    }

def calc_solvency_margin(available_capital: float, required_capital: float) -> dict:
    ratio = (available_capital / required_capital) * 100 if required_capital > 0 else 0
    return {
        "available_capital": available_capital,
        "required_capital": required_capital,
        "solvency_ratio_pct": round(ratio, 2),
        "is_solvent": ratio >= 100,
        "formatted": f" SOLVENCY MARGIN\nRatio: {ratio:.2f}%\nStatus: {'Solvent' if ratio >= 100 else 'Insolvent'}"
    }
