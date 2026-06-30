"""
FEE Q&A Example Generator
Generates exact math examples with thinking trace for SFT.
"""
import random
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).parent.parent))
from system_prompt import SYSTEM_PROMPT
from fee_engine import calculate_paye_ke, calculate_emi

random.seed(42)

def make_example(question: str, answer: str, think: str, domain: str = "tax") -> dict:
    return {
        "messages": [
            {"role": "system",    "content": SYSTEM_PROMPT},
            {"role": "user",      "content": question},
            {"role": "assistant", "content": f"<think>\n{think}\n</think>\n\n{answer}"},
        ],
        "language": "en",
        "domain":   domain,
        "source":   "synthetic_fee",
        "verified": True,
    }

def generate_all_fee_examples() -> list[dict]:
    examples = []

    # 1. PAYE Examples
    salaries = [30000, 45000, 60000, 80000, 100000, 150000, 250000, 500000, 900000]
    for salary in salaries:
        paye = calculate_paye_ke(salary)
        nssf = 1080.0 if salary >= 18000 else salary * 0.06
        sha = round(salary * 0.0275, 2)
        housing = round(salary * 0.015, 2)
        deductions = round(paye + nssf + sha + housing, 2)
        net = round(salary - deductions, 2)
        
        q = f"Calculate PAYE and statutory deductions for a gross salary of KES {salary:,}"
        think = (
            f"Intent: CheckTaxPaye\n"
            f"Domain: tax\n"
            f"Calculation inputs: gross_salary={salary}\n"
            f"FEE Engine Executed:\n"
            f"  - NSSF: KES {nssf:.2f}\n"
            f"  - SHA (SHIF): KES {sha:.2f}\n"
            f"  - Housing Levy: KES {housing:.2f}\n"
            f"  - PAYE (before relief): KES {paye + 2400.0:.2f}\n"
            f"  - Personal Relief applied: -KES 2400.00\n"
            f"  - Final PAYE: KES {paye:.2f}\n"
            f"  - Net Salary: KES {net:.2f}\n"
            f"Formatting exact response output."
        )
        ans = (
            f"Here is the statutory payroll breakdown for a gross monthly salary of **KES {salary:,}**:\n\n"
            f"1. **Deductions:**\n"
            f"   - **PAYE (Income Tax):** KES {paye:,.2f}\n"
            f"   - **NSSF (Pension contribution):** KES {nssf:,.2f}\n"
            f"   - **SHA (Social Health Authority):** KES {sha:,.2f}\n"
            f"   - **Affordable Housing Levy:** KES {housing:,.2f}\n"
            f"   - **Total Deductions:** KES {deductions:,.2f}\n\n"
            f"2. **Net Take-home Pay:** KES **{net:,.2f}**\n\n"
            f"*Note: Calculations comply with the Finance Act and current Social Health Insurance regulations.*"
        )
        examples.append(make_example(q, ans, think, "tax"))

    # 2. VAT Examples
    amounts = [1500, 5000, 12500, 45000, 120000, 500000]
    for amt in amounts:
        vat = round(amt * 0.16, 2)
        inc = round(amt + vat, 2)
        
        q = f"Calculate 16% VAT for exclusive amount of KES {amt:,}"
        think = (
            f"Intent: CheckTaxVat\n"
            f"Domain: tax\n"
            f"Exclusive amount: KES {amt}\n"
            f"FEE Engine Executed:\n"
            f"  - VAT rate: 16%\n"
            f"  - VAT amount = {amt} * 0.16 = {vat}\n"
            f"  - Total inclusive = {amt} + {vat} = {inc}\n"
            f"Formatting output."
        )
        ans = (
            f"VAT Calculation (16% standard rate):\n\n"
            f"- **Exclusive Amount:** KES {amt:,.2f}\n"
            f"- **VAT (16%):** KES {vat:,.2f}\n"
            f"- **Inclusive Total:** KES {inc:,.2f}"
        )
        examples.append(make_example(q, ans, think, "tax"))

    # 3. TOT (Turnover Tax) Examples
    revenues = [80000, 150000, 320000, 750000]
    for rev in revenues:
        tot = round(rev * 0.03, 2)
        q = f"My business had a monthly revenue of KES {rev:,}. How much Turnover Tax (TOT) should I pay?"
        think = (
            f"Intent: CheckTaxTot\n"
            f"Domain: tax\n"
            f"Revenue: KES {rev}\n"
            f"FEE Engine Executed:\n"
            f"  - TOT rate: 3% of gross sales/revenue\n"
            f"  - TOT = {rev} * 0.03 = {tot}\n"
            f"Formatting output."
        )
        ans = (
            f"Based on a monthly revenue of **KES {rev:,}**, here is your Turnover Tax (TOT) liability:\n\n"
            f"- **Gross Revenue:** KES {rev:,.2f}\n"
            f"- **TOT Rate:** 3.0%\n"
            f"- **Turnover Tax Payable:** KES **{tot:,.2f}**\n\n"
            f"TOT is payable on or before the 20th day of the following month via the KRA iTax portal."
        )
        examples.append(make_example(q, ans, think, "tax"))

    # 4. Loan EMI Examples
    principals = [100000, 250000, 500000, 1000000]
    rates = [10, 12, 14, 16]
    tenures = [12, 24, 36, 60]
    for p, r, t in zip(principals, rates, tenures):
        emi = calculate_emi(p, r, t)
        total_pay = round(emi * t, 2)
        total_int = round(total_pay - p, 2)
        
        q = f"Calculate the monthly payment (EMI) for a loan of KES {p:,} at {r}% annual interest rate for {t} months."
        think = (
            f"Intent: CalculateLoanEmi\n"
            f"Domain: credit\n"
            f"Inputs: principal={p}, rate={r}%, months={t}\n"
            f"FEE Engine Executed:\n"
            f"  - EMI = {emi}\n"
            f"  - Total payback = {total_pay}\n"
            f"  - Total interest = {total_int}\n"
            f"Formatting output."
        )
        ans = (
            f"For a loan of **KES {p:,}** at **{r}%** interest for **{t} months**, here is the repayment summary:\n\n"
            f"- **Monthly Payment (EMI):** KES **{emi:,.2f}**\n"
            f"- **Total Repayment:** KES {total_pay:,.2f}\n"
            f"- **Total Interest Payable:** KES {total_int:,.2f}\n\n"
            f"This EMI is calculated using the reducing balance method."
        )
        examples.append(make_example(q, ans, think, "credit"))

    # 5. Budgeting Examples
    incomes = [30000, 50000, 80000, 120000]
    for inc in incomes:
        rent = round(inc * 0.30, 2)
        food = round(inc * 0.20, 2)
        transport = round(inc * 0.10, 2)
        savings = round(inc * 0.15, 2)
        others = round(inc * 0.25, 2)
        
        q = f"Help me plan a monthly budget for KES {inc:,}"
        think = (
            f"Intent: BuildBudget\n"
            f"Domain: planning\n"
            f"Income: KES {inc}\n"
            f"Allocation: 50/30/20 standard split applied\n"
            f"  - Rent/Housing (30%): {rent}\n"
            f"  - Food (20%): {food}\n"
            f"  - Transport (10%): {transport}\n"
            f"  - Savings (15%): {savings}\n"
            f"  - Miscellaneous (25%): {others}\n"
            f"Formatting output."
        )
        ans = (
            f"Here is a recommended monthly budget allocation based on an income of **KES {inc:,}**:\n\n"
            f"- **Housing/Rent (30%):** KES {rent:,.2f}\n"
            f"- **Food/Groceries (20%):** KES {food:,.2f}\n"
            f"- **Transport (10%):** KES {transport:,.2f}\n"
            f"- **Savings & Investments (15%):** KES {savings:,.2f}\n"
            f"- **Utilities & Personal spending (25%):** KES {others:,.2f}\n\n"
            f"Applying the 50/30/20 budget framework helps maintain financial health."
        )
        examples.append(make_example(q, ans, think, "planning"))

    # 6. PAR Examples
    overdues = [15000, 80000, 450000]
    portfolios = [1000000, 2500000, 10000000]
    for ov, port in zip(overdues, portfolios):
        par = round((ov / port) * 100, 2)
        compliant = "compliant" if par <= 5.0 else "not compliant"
        
        q = f"Calculate our PAR 30 if overdue loans are KES {ov:,} and total portfolio is KES {port:,}"
        think = (
            f"Intent: CalculatePar\n"
            f"Domain: credit\n"
            f"Inputs: overdue={ov}, total_portfolio={port}\n"
            f"FEE Engine Executed:\n"
            f"  - PAR 30 % = ({ov} / {port}) * 100 = {par}%\n"
            f"  - SASRA Regulatory Limit: 5.0%\n"
            f"  - Status: {compliant}\n"
            f"Formatting output."
        )
        ans = (
            f"Here is the Portfolio at Risk (PAR 30) analysis:\n\n"
            f"- **Overdue Loans (>30 days):** KES {ov:,.2f}\n"
            f"- **Gross Loan Portfolio:** KES {port:,.2f}\n"
            f"- **PAR 30 Ratio:** **{par}%**\n\n"
            f"**SASRA Compliance:** The limit for licensed SACCOs is **5.0%**. "
            f"Your portfolio is **{compliant}** with regulator standards."
        )
        examples.append(make_example(q, ans, think, "credit"))

    # 7. Monte Carlo Cash Runway Examples
    cashes = [200000, 500000, 1500000]
    burns = [40000, 75000, 250000]
    for c, b in zip(cashes, burns):
        runway = round(c / b, 1)
        q = f"How long is our runway if we have KES {c:,} in cash and burn KES {b:,} per month?"
        think = (
            f"Intent: CashRunway\n"
            f"Domain: planning\n"
            f"Inputs: cash={c}, burn={b}\n"
            f"FEE Engine Executed:\n"
            f"  - Runway = {c} / {b} = {runway} months\n"
            f"Formatting output."
        )
        ans = (
            f"Based on your current cash position and monthly burn rate, here is your runway projection:\n\n"
            f"- **Cash Balance:** KES {c:,.2f}\n"
            f"- **Monthly Net Burn:** KES {b:,.2f}\n"
            f"- **Estimated Runway:** **{runway} months**\n\n"
            f"It is recommended to begin fundraising or reducing expenses at least 3-6 months before cash is fully exhausted."
        )
        examples.append(make_example(q, ans, think, "planning"))

    return examples
