"""
Commercial and Central Banking (Basel III & Regulatory Metrics)
"""

# --- CAPITAL ADEQUACY (BASEL III) ---

def calc_risk_weighted_assets(asset_values: list[float], risk_weights: list[float]) -> dict:
    if len(asset_values) != len(risk_weights): return {"error": "Asset values and weights must match in length"}
    rwa = sum(v * w for v, w in zip(asset_values, risk_weights))
    return {"risk_weighted_assets": round(rwa, 2), "formatted": f" Risk-Weighted Assets (RWA): {rwa:,.2f}"}

def calc_cet1_capital(common_shares: float, retained_earnings: float, accumulated_other_comprehensive_income: float, regulatory_adjustments: float) -> dict:
    """Common Equity Tier 1 (CET1) Capital"""
    cet1 = common_shares + retained_earnings + accumulated_other_comprehensive_income - regulatory_adjustments
    return {"cet1_capital": round(cet1, 2), "formatted": f" CET1 Capital: {cet1:,.2f}"}

def calc_tier_1_capital(cet1_capital: float, additional_tier_1_capital: float) -> dict:
    tier1 = cet1_capital + additional_tier_1_capital
    return {"tier_1_capital": round(tier1, 2), "formatted": f" Tier 1 Capital: {tier1:,.2f}"}

def calc_total_regulatory_capital(tier_1_capital: float, tier_2_capital: float) -> dict:
    total_cap = tier_1_capital + tier_2_capital
    return {"total_regulatory_capital": round(total_cap, 2), "formatted": f" Total Regulatory Capital: {total_cap:,.2f}"}

def calc_cet1_ratio(cet1_capital: float, rwa: float, minimum_requirement: float = 0.045) -> dict:
    ratio = cet1_capital / rwa if rwa > 0 else 0
    status = "Pass" if ratio >= minimum_requirement else "Fail"
    return {"cet1_ratio_pct": round(ratio * 100, 2), "status": status, "formatted": f" CET1 Ratio: {ratio*100:.2f}% ({status})"}

def calc_tier_1_capital_ratio(tier_1_capital: float, rwa: float, minimum_requirement: float = 0.06) -> dict:
    ratio = tier_1_capital / rwa if rwa > 0 else 0
    status = "Pass" if ratio >= minimum_requirement else "Fail"
    return {"tier_1_ratio_pct": round(ratio * 100, 2), "status": status, "formatted": f" Tier 1 Capital Ratio: {ratio*100:.2f}% ({status})"}

def calc_total_capital_ratio(total_regulatory_capital: float, rwa: float, minimum_requirement: float = 0.08) -> dict:
    """Capital Adequacy Ratio (CAR)"""
    ratio = total_regulatory_capital / rwa if rwa > 0 else 0
    status = "Pass" if ratio >= minimum_requirement else "Fail"
    return {"car_pct": round(ratio * 100, 2), "status": status, "formatted": f" Capital Adequacy Ratio (CAR): {ratio*100:.2f}% ({status})"}

def calc_leverage_ratio_basel(tier_1_capital: float, total_exposure_measure: float, minimum_requirement: float = 0.03) -> dict:
    ratio = tier_1_capital / total_exposure_measure if total_exposure_measure > 0 else 0
    status = "Pass" if ratio >= minimum_requirement else "Fail"
    return {"leverage_ratio_pct": round(ratio * 100, 2), "status": status, "formatted": f" Basel Leverage Ratio: {ratio*100:.2f}% ({status})"}

# --- LIQUIDITY STANDARDS ---

def calc_liquidity_coverage_ratio(high_quality_liquid_assets: float, total_net_cash_outflows_30d: float, minimum_requirement: float = 1.0) -> dict:
    """LCR requires banks to hold enough HQLA to survive a 30-day stress scenario."""
    ratio = high_quality_liquid_assets / total_net_cash_outflows_30d if total_net_cash_outflows_30d > 0 else float('inf')
    val = ratio if ratio != float('inf') else 999.99
    status = "Pass" if val >= minimum_requirement else "Fail"
    return {"lcr": round(val, 4), "status": status, "formatted": f" Liquidity Coverage Ratio (LCR): {val*100:.1f}% ({status})"}

def calc_net_stable_funding_ratio(available_stable_funding: float, required_stable_funding: float, minimum_requirement: float = 1.0) -> dict:
    """NSFR requires banks to maintain a stable funding profile in relation to their off-balance sheet activities."""
    ratio = available_stable_funding / required_stable_funding if required_stable_funding > 0 else float('inf')
    val = ratio if ratio != float('inf') else 999.99
    status = "Pass" if val >= minimum_requirement else "Fail"
    return {"nsfr": round(val, 4), "status": status, "formatted": f" Net Stable Funding Ratio (NSFR): {val*100:.1f}% ({status})"}

def calc_loan_to_deposit_ratio(total_loans: float, total_deposits: float) -> dict:
    ratio = total_loans / total_deposits if total_deposits > 0 else 0
    return {"ldr_pct": round(ratio * 100, 2), "formatted": f" Loan-to-Deposit Ratio (LDR): {ratio*100:.2f}%"}

def calc_cash_reserve_ratio_requirement(total_deposits: float, crr_pct: float) -> dict:
    """Amount a commercial bank must hold at the Central Bank"""
    required_reserves = total_deposits * crr_pct
    return {"required_reserves": round(required_reserves, 2), "formatted": f" Required Cash Reserves: {required_reserves:,.2f}"}

# --- LENDING & ASSET QUALITY ---

def calc_net_interest_margin(interest_income: float, interest_expense: float, average_earning_assets: float) -> dict:
    nim = (interest_income - interest_expense) / average_earning_assets if average_earning_assets > 0 else 0
    return {"nim_pct": round(nim * 100, 2), "formatted": f" Net Interest Margin (NIM): {nim*100:.2f}%"}

def calc_net_interest_spread(yield_on_earning_assets: float, cost_of_interest_bearing_liabilities: float) -> dict:
    spread = yield_on_earning_assets - cost_of_interest_bearing_liabilities
    return {"net_interest_spread_pct": round(spread * 100, 2), "formatted": f" Net Interest Spread: {spread*100:.2f}%"}

def calc_non_performing_loan_ratio(npl_amount: float, total_gross_loans: float) -> dict:
    npl_ratio = npl_amount / total_gross_loans if total_gross_loans > 0 else 0
    return {"npl_ratio_pct": round(npl_ratio * 100, 2), "formatted": f" NPL Ratio: {npl_ratio*100:.2f}%"}

def calc_npl_coverage_ratio(specific_provisions: float, general_provisions: float, npl_amount: float) -> dict:
    coverage = (specific_provisions + general_provisions) / npl_amount if npl_amount > 0 else 0
    return {"npl_coverage_ratio_pct": round(coverage * 100, 2), "formatted": f" NPL Coverage Ratio: {coverage*100:.2f}%"}

def calc_cost_to_income_ratio(operating_expenses: float, operating_income: float) -> dict:
    cir = operating_expenses / operating_income if operating_income > 0 else 0
    return {"cost_to_income_ratio_pct": round(cir * 100, 2), "formatted": f" Cost-to-Income Ratio (CIR): {cir*100:.2f}%"}

def calc_provision_for_credit_losses_impact(gross_loans_originated: float, expected_default_rate: float, loss_given_default: float) -> dict:
    provision = gross_loans_originated * expected_default_rate * loss_given_default
    return {"provision_expense": round(provision, 2), "formatted": f" Provision for Credit Losses: {provision:,.2f}"}

def calc_return_on_average_assets_roaa(net_income: float, average_total_assets: float) -> dict:
    roaa = net_income / average_total_assets if average_total_assets > 0 else 0
    return {"roaa_pct": round(roaa * 100, 2), "formatted": f" ROAA: {roaa*100:.2f}%"}

def calc_return_on_average_equity_roae(net_income: float, average_shareholders_equity: float) -> dict:
    roae = net_income / average_shareholders_equity if average_shareholders_equity > 0 else 0
    return {"roae_pct": round(roae * 100, 2), "formatted": f" ROAE: {roae*100:.2f}%"}

def calc_texas_ratio(non_performing_assets: float, tangible_common_equity: float, loan_loss_reserves: float) -> dict:
    """Measures a bank's credit troubles. > 100% means potential failure."""
    denominator = tangible_common_equity + loan_loss_reserves
    ratio = non_performing_assets / denominator if denominator > 0 else float('inf')
    val = ratio if ratio != float('inf') else 999.99
    status = "Critical Risk" if val >= 1.0 else "Healthy"
    return {"texas_ratio_pct": round(val * 100, 2), "status": status, "formatted": f" Texas Ratio: {val*100:.1f}% ({status})"}
