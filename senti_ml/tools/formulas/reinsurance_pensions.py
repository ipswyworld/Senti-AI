"""
Advanced Actuarial (Pensions & Reinsurance)
"""

def calc_defined_benefit_liability_puc(salary: float, years_of_service: int, accrual_rate: float, discount_rate: float, years_to_retirement: int) -> dict:
    """Projected Unit Credit (PUC) method simplified liability"""
    projected_pension = salary * years_of_service * accrual_rate
    pv_liability = projected_pension / ((1 + discount_rate) ** years_to_retirement)
    return {"db_liability_pv": round(pv_liability, 2), "formatted": f" DB Pension Liability (PV): {pv_liability:,.2f}"}

def calc_quota_share_premium(gross_premium: float, ceding_commission_pct: float, retention_pct: float) -> dict:
    """Reinsurance: Quota Share Treaty"""
    reinsurance_premium = gross_premium * (1 - retention_pct)
    commission_paid_to_cedent = reinsurance_premium * ceding_commission_pct
    net_premium_to_reinsurer = reinsurance_premium - commission_paid_to_cedent
    return {
        "reinsurance_premium": round(reinsurance_premium, 2),
        "commission": round(commission_paid_to_cedent, 2),
        "net_to_reinsurer": round(net_premium_to_reinsurer, 2),
        "formatted": f" Quota Share Net Premium: {net_premium_to_reinsurer:,.2f}"
    }

def calc_excess_of_loss_recovery(gross_loss: float, retention_deductible: float, limit: float) -> dict:
    """Reinsurance: Non-proportional XoL"""
    if gross_loss <= retention_deductible:
        recovery = 0
    else:
        recovery = min(gross_loss - retention_deductible, limit)
    cedent_net_loss = gross_loss - recovery
    return {
        "reinsurer_recovery": round(recovery, 2),
        "cedent_net_loss": round(cedent_net_loss, 2),
        "formatted": f" XoL Recovery: {recovery:,.2f}"
    }

def calc_reinstatement_premium(original_premium: float, amount_reinstated: float, coverage_limit: float, days_remaining: int, total_days: int = 365, pro_rata_time: bool = True) -> dict:
    """Cost to restore coverage limit after a claim"""
    base_reinstatement = original_premium * (amount_reinstated / coverage_limit)
    if pro_rata_time:
        base_reinstatement *= (days_remaining / total_days)
    return {"reinstatement_premium": round(base_reinstatement, 2), "formatted": f" Reinstatement Premium: {base_reinstatement:,.2f}"}

def calc_pension_funding_ratio(plan_assets: float, plan_liabilities: float) -> dict:
    ratio = plan_assets / plan_liabilities if plan_liabilities > 0 else 0
    status = "Overfunded" if ratio >= 1 else "Underfunded"
    return {"funding_ratio_pct": round(ratio * 100, 2), "status": status, "formatted": f" Pension Funding Ratio: {ratio*100:.2f}% ({status})"}
