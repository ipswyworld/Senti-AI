"""
Microfinance and SACCO Institutional Metrics
"""

def portfolio_at_risk(outstanding_balance_in_arrears: float, gross_loan_portfolio: float, days: int = 30) -> dict:
    par = outstanding_balance_in_arrears / gross_loan_portfolio if gross_loan_portfolio > 0 else 0
    return {
        "par_pct": round(par, 4),
        "days": days,
        "formatted": f" PAR{days}: {par*100:.2f}%"
    }

def write_off_ratio(loans_written_off: float, average_gross_loan_portfolio: float) -> dict:
    ratio = loans_written_off / average_gross_loan_portfolio if average_gross_loan_portfolio > 0 else 0
    return {"write_off_ratio": round(ratio, 4), "formatted": f" Write-Off Ratio: {ratio*100:.2f}%"}

def operational_self_sufficiency(financial_revenue: float, financial_expense: float, impairment_loss: float, operating_expense: float) -> dict:
    total_expense = financial_expense + impairment_loss + operating_expense
    oss = financial_revenue / total_expense if total_expense > 0 else 0
    return {
        "oss_pct": round(oss, 4),
        "is_sustainable": oss >= 1.0,
        "formatted": f" Operational Self-Sufficiency (OSS): {oss*100:.2f}%"
    }

def financial_self_sufficiency(financial_revenue: float, adjusted_total_expenses: float) -> dict:
    fss = financial_revenue / adjusted_total_expenses if adjusted_total_expenses > 0 else 0
    return {"fss_pct": round(fss, 4), "formatted": f" Financial Self-Sufficiency (FSS): {fss*100:.2f}%"}

def yield_on_gross_portfolio(financial_revenue_from_loans: float, average_gross_loan_portfolio: float) -> dict:
    yield_rate = financial_revenue_from_loans / average_gross_loan_portfolio if average_gross_loan_portfolio > 0 else 0
    return {"yield_on_portfolio": round(yield_rate, 4), "formatted": f" Portfolio Yield: {yield_rate*100:.2f}%"}

def cost_of_funds_ratio(financial_expense: float, average_funding_liabilities: float) -> dict:
    cof = financial_expense / average_funding_liabilities if average_funding_liabilities > 0 else 0
    return {"cost_of_funds": round(cof, 4), "formatted": f" Cost of Funds: {cof*100:.2f}%"}

def operating_expense_ratio_mfi(operating_expense: float, average_gross_loan_portfolio: float) -> dict:
    oer = operating_expense / average_gross_loan_portfolio if average_gross_loan_portfolio > 0 else 0
    return {"oer": round(oer, 4), "formatted": f" Operating Expense Ratio: {oer*100:.2f}%"}

def loan_loss_provision_ratio(loan_loss_provision_expense: float, average_gross_loan_portfolio: float) -> dict:
    llpr = loan_loss_provision_expense / average_gross_loan_portfolio if average_gross_loan_portfolio > 0 else 0
    return {"llpr": round(llpr, 4), "formatted": f" Loan Loss Provision Ratio: {llpr*100:.2f}%"}

def risk_coverage_ratio(loan_loss_reserves: float, outstanding_balance_in_arrears_par30: float) -> dict:
    coverage = loan_loss_reserves / outstanding_balance_in_arrears_par30 if outstanding_balance_in_arrears_par30 > 0 else 0
    return {"risk_coverage_ratio": round(coverage, 4), "formatted": f" Risk Coverage Ratio: {coverage*100:.2f}%"}

def liquidity_ratio_mfi(cash_and_equivalents: float, short_term_liabilities: float) -> dict:
    liquidity = cash_and_equivalents / short_term_liabilities if short_term_liabilities > 0 else 0
    return {"liquidity_ratio": round(liquidity, 4), "formatted": f" Liquidity Ratio: {liquidity*100:.2f}%"}
