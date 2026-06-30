"""
Stream 2 Generator: Domain Classification Data.
Generates (query, domain, relevant: bool) examples for 19 router domains.
Utilizes combinatorial generation templates to produce 10,000+ queries per domain.
"""
import sys
from pathlib import Path
sys.path.append(str(Path(__file__).parent.parent))

import asyncio
import random
from config import SUPERPACK_DOMAINS, SUPER_DIR
from pipeline.formatter import format_superpack_doc


# Specific templates for each of the 19 domains
TEMPLATES = {
    "tax": [
        "How do I compute my PAYE tax in Kenya for a salary of KES {val}?",
        "What are the KRA penalty rates for late filing of TOT for a business turning over KES {val}?",
        "Explain the VAT exemption rules on agricultural inputs in the Finance Act {year}.",
        "I need a guide to onboard onto KRA eTIMS for my small shop in {town}.",
        "Is the housing levy of 1.5% deducted from gross or net pay?",
        "How do I apply for a tax waiver on iTax for KES {val} penalty?",
        "What is the current withholding tax rate for consultancy services in Kenya?",
        "Can a resident person claim a relief on home ownership under KRA rules?"
    ],
    "credit": [
        "What is the maximum loan amount I can borrow from {sacco} with deposits of KES {val}?",
        "How is the interest rate of {rate}% calculated on reducing balance for Sacco loans?",
        "Who is legally liable if a guarantor defaults on a Sacco loan in Kenya?",
        "What are the requirements to qualify for emergency loan of KES {val} at {sacco}?",
        "Can I use my land title deed in {town} as security for a bank credit line?",
        "How does mobile loan borrowing affect my CRB rating?",
        "I need to calculate the repayment schedule for KES {val} credit at {rate}% APR.",
        "What credit facilities are available for Chamas in Kenya?"
    ],
    "risk": [
        "How does SASRA define Portfolio at Risk (PAR 30) for Saccos?",
        "What are the risk indicators for a Sacco with NPL ratio of {rate}%?",
        "How do we perform credit risk profiling on agricultural borrowers?",
        "What provisions are required for substandard loans past due {val} days?",
        "Explain the risk mitigation strategies for credit default in table banking.",
        "How do macro-economic shocks in Kenya affect Sacco liquidity risk?",
        "What is the impact of non-performing loans on a Chama's cash flow?",
        "How can a Sacco reduce its credit risk using CRB reports?"
    ],
    "law": [
        "What does the Sacco Societies Act say about member withdrawal notice period?",
        "Can a Sacco legally freeze member deposits if they default on a guaranteed loan?",
        "Explain the provisions of the Companies Act on capital reduction for local firms.",
        "How do I draft a legally binding Chama investment agreement in Kenya?",
        "What are the legal steps to recover bad debts under the Tax Procedures Act?",
        "Are digital credit providers regulated by the Central Bank of Kenya under the new laws?",
        "What legal recourse does a guarantor have against a principal debtor in {town}?",
        "What is the legal framework for registering a Sacco branch in Kaunti ya {town}?"
    ],
    "markets": [
        "What was the closing share price of Safaricom PLC on the NSE today?",
        "How do I invest in Treasury bills (T-bills) in Kenya with KES {val}?",
        "Explain the difference between NSE 20 Share Index and NSE All Share Index.",
        "When is the dividend payment date for Equity Bank shares?",
        "Are infrastructure bonds (IFBs) exempt from tax under KRA rules?",
        "How do I open a CDS account to start trading stocks in Nairobi?",
        "What is the current yield on the 10-year treasury bond in Kenya?",
        "How do interest rate movements at CBK affect bond yields on the NSE?"
    ],
    "planning": [
        "How do I build a budget for my family in {town} with income of KES {val}?",
        "Calculate the cash runway for a startup spending KES {val} per month with capital of KES {val}000.",
        "I need a saving plan to raise KES {val} in {year} for land purchase.",
        "What is the best way to allocate personal savings using the 50/30/20 rule?",
        "How can a small business manage its cashflow during high inflation?",
        "Provide a retirement financial planning worksheet for a {val} year old.",
        "What investment options are best for short-term emergency funds in Kenya?",
        "How do I structure my personal budget to pay off debt of KES {val}?"
    ],
    "banking": [
        "What are the CBK prudential guidelines on liquidity ratios for commercial banks?",
        "Explain how agency banking operates in rural areas like {town}.",
        "What are the transaction charges for sending KES {val} from M-Pesa to KCB Bank?",
        "How long does it take for a cheque of KES {val} to clear in Kenya?",
        "What is the daily transaction limit for mobile money transfers in Kenya?",
        "Can I open a bank account online without physical documents under KYC rules?",
        "What is the process of reversing an accidental M-Pesa payment of KES {val}?",
        "How do banks calculate their base lending rate following CBK CBR updates?"
    ],
    "insurance": [
        "What is the average premium rate for motor commercial insurance in Kenya?",
        "How does medical underwriting work for private health insurance policies?",
        "Explain the process of filing a life insurance claim with the IRA.",
        "What are the benefits of buying a comprehensive motor insurance policy for a car valued at KES {val}?",
        "Are insurance premiums tax-deductible under KRA rules?",
        "What is the solvency ratio requirement for insurance firms under IRA?",
        "Explain key terms: premium, underwriter, deductible, and claim in insurance.",
        "How do agricultural weather-index insurance policies work for maize farmers in {town}?"
    ],
    "pensions": [
        "What are the new statutory NSSF deduction rates for employers under the 2013 Act?",
        "How do I check my accumulated NSSF balance using my mobile phone?",
        "What is the tax exemption limit on pension lump sum payouts at retirement?",
        "Explain the differences between a provident fund and a pension scheme in Kenya.",
        "How are pension fund assets in Kenya invested according to RBA guidelines?",
        "Can I withdraw my voluntary NSSF savings before the age of 50?",
        "How do I calculate the gratuity payout for an employee earning KES {val} for 5 years?",
        "What happens to my pension benefits if I change employers in Kenya?"
    ],
    "remittances": [
        "What is the cheapest way to send USD {val} from the US to M-Pesa in Kenya?",
        "How do transaction fees compare between WorldRemit, Sendwave, and Western Union?",
        "What are the KRA tax implications on diaspora remittances invested in real estate?",
        "How do I receive money from overseas directly into my Equity Bank account?",
        "What is the exchange rate for KES to USD when receiving remittances?",
        "Are there regulatory limits on receiving remittances through mobile wallets?",
        "How much diaspora remittance did Kenya receive in {year} according to CBK reports?",
        "Explain how to use M-Pesa Global to transfer KES {val} to Uganda."
    ],
    "islamic": [
        "What are the principles of Shariah-compliant (Halal) banking in Kenya?",
        "How does a Murabaha contract work for financing a vehicle purchase?",
        "Are there any banks offering Islamic financial products in {town}?",
        "What is a Sukuk bond and how can I invest in it in Kenya?",
        "Explain how Takaful (Islamic insurance) differs from conventional insurance.",
        "What is the ruling on interest (Riba) in Islamic banking?",
        "How do Mudarabah savings accounts distribute profits?",
        "What guidelines does CMA have for Shariah-compliant collective investment schemes?"
    ],
    "accounting": [
        "How do I prepare a profit and loss statement for my hardware shop in {town}?",
        "What is the double-entry bookkeeping rule for recording cash sales of KES {val}?",
        "Explain how to reconcile a bank statement with a cash book in a company.",
        "How do we depreciate asset values (e.g. computer equipment) under accounting standards?",
        "What is the difference between accounts receivable and accounts payable?",
        "Can you show me a sample balance sheet structure for a Sacco?",
        "How do I record accrued expenses of KES {val} at the end of the financial year?",
        "What accounting software is best for small Kenyan retail businesses?"
    ],
    "analysis": [
        "What is the current CPI inflation rate in Kenya as reported by KNBS?",
        "Explain the impact of currency depreciation on imports and national debt.",
        "What are the main drivers of GDP growth in Kenya this quarter?",
        "How does the CBK interest rate hike affect consumer spending and inflation?",
        "Can I get a report on the economic performance of Kaunti ya {town}?",
        "Analyze the trend of fuel prices in Kenya over the last 12 months.",
        "What is the current fiscal deficit as a percentage of GDP in the budget?",
        "How do global oil price shocks affect the Kenyan macroeconomic outlook?"
    ],
    "wealth": [
        "What are the top-performing Money Market Funds (MMFs) in Kenya this year?",
        "How do I build a diversified investment portfolio with KES {val}?",
        "What is the average annual yield for unit trusts in Kenya?",
        "Explain the risks and returns of investing in real estate vs government bonds.",
        "How do I invest in a mutual fund and what are the management fees?",
        "What wealth management advice would you give to a high-earning youth in Nairobi?",
        "How do I compute compounding interest on KES {val} invested for 5 years?",
        "What are the tax implications of investing in unit trusts under KRA rules?"
    ],
    "biz": [
        "What is the cost of registering a private limited company in Kenya?",
        "How do I get a single business permit in {town} county and what are the fees?",
        "I need a business plan template for opening a poultry farm in {town}.",
        "What government funding options are available for youth-owned SMEs (e.g. Youth Fund)?",
        "How do I register a business name on the eCitizen portal?",
        "What are the licensing requirements for opening a chemist shop in Nairobi?",
        "How do I manage supplier credit agreements for wholesale inventory of KES {val}?",
        "What challenges do SMEs face in Kenya regarding tax compliance?"
    ],
    "corporate": [
        "Explain the regulatory approvals needed for a merger between two listed companies in Kenya.",
        "What is the role of the Capital Markets Authority in corporate governance?",
        "How do companies structure rights issues or IPOs on the NSE?",
        "What are the requirements for corporate disclosure of financial results?",
        "Explain corporate tax rate rules for resident vs non-resident companies.",
        "How do commercial papers function as short-term corporate debt instruments?",
        "What is the legal process of winding up a company in Kenya?",
        "How do board members protect shareholder value during acquisitions?"
    ],
    "global": [
        "What structural adjustments does the IMF recommend in its program for Kenya?",
        "Explain the World Bank funded development projects in Kaunti ya {town}.",
        "How does the East African Community (EAC) Common Market treaty affect trade tariffs?",
        "What is the role of the African Development Bank (AfDB) in financing infrastructure?",
        "How do international credit rating downgrades affect Kenya's borrowing costs?",
        "Explain the terms of the bilateral trade agreement between Kenya and the US.",
        "How do COMESA rules of origin affect agricultural exports?",
        "What is the impact of global currency fluctuations on Kenya's external debt service?"
    ],
    "community": [
        "How do we structure monthly contributions in a Chama of {val} members?",
        "Explain how table banking operates in self-help groups in rural Kenya.",
        "What is the best way to handle defaults on Chama loans without causing conflict?",
        "How do we register a self-help group with the Social Development department?",
        "What Saccos are best suited for community-based group investments?",
        "Can a Chama register as a limited liability partnership (LLP) to buy land in {town}?",
        "What rules should a Chama have regarding dividend distribution and exits?",
        "How do mobile money apps support group contributions (Chama wallets)?"
    ],
    "coach": [
        "I am struggling with debts of KES {val}. How can I create a debt payoff plan?",
        "What financial habits should I develop to achieve financial independence?",
        "Explain the difference between good debt and bad debt to a student.",
        "How do I overcome impulse spending and learn to save consistently?",
        "What financial literacy courses are recommended for beginners in Nairobi?",
        "Provide a cashflow coaching plan for a salary earner struggling mid-month.",
        "How do I set realistic financial goals for the next 5 years?",
        "How do I teach my children about money, budgeting, and savings?"
    ]
}

# Distractor templates that are irrelevant to finance (used to generate False relevance labels)
IRRELEVANT_TEMPLATES = [
    "Who is your favorite celebrity in Kenya right now?",
    "Which football team won the Kenya Premier League matches in {year}?",
    "Can you share a recipe for cooking beef pilau at home?",
    "What are the top tourist destinations in {town} for a weekend getaway?",
    "How do I treat a common cold using home remedies?",
    "What is the capital city of {town} county?",
    "Which music artist released the hit song in Kenya this month?",
    "What are the latest fashion trends in Nairobi for {year}?",
    "How do I install a software update on my mobile phone?",
    "What is the history of the ruins in {town}?"
]

TOWNS = ["Nairobi", "Mombasa", "Kisumu", "Nakuru", "Eldoret", "Kiambu", "Thika", "Nyeri", "Kakamega", "Machakos", "Meru", "Kericho"]
SACCO_LIST = ["Stima Sacco", "Mwalimu National Sacco", "Harambee Sacco", "Unaitas", "Tower Sacco", "Police Sacco"]


class SuperpackDataGenerator:
    def __init__(self, writer=None):
        self.writer = writer

    def generate_examples(self, limit_per_domain: int = 10000) -> int:
        print(f"[Superpack Generator] Starting generation. Target per domain: {limit_per_domain}")
        total_generated = 0

        for domain in SUPERPACK_DOMAINS:
            domain_generated = 0
            
            # Generate positive (relevant) queries
            templates = TEMPLATES.get(domain, TEMPLATES["coach"])
            
            while domain_generated < limit_per_domain:
                # 50% positive, 50% negative (either irrelevant, or relevant to a different domain but labeled False for this specific classifier)
                is_positive = (domain_generated % 2 == 0)
                
                if is_positive:
                    # Positive query
                    tmpl = random.choice(templates)
                    query = self._fill_template(tmpl)
                    relevant = True
                    context = f"This document represents a transaction or inquiry regarding the {domain} domain, specifically addressing Kenyan financial questions."
                else:
                    # Negative query
                    if random.random() < 0.5:
                        # 1. Completely irrelevant query (distractor)
                        tmpl = random.choice(IRRELEVANT_TEMPLATES)
                        query = self._fill_template(tmpl)
                        relevant = False
                        context = "General discussion, lifestyle, sports, or culture query, with no financial relevance."
                    else:
                        # 2. Confusing query (relevant to another financial domain, but False for this specific domain)
                        other_domain = random.choice([d for d in SUPERPACK_DOMAINS if d != domain])
                        tmpl = random.choice(TEMPLATES[other_domain])
                        query = self._fill_template(tmpl)
                        relevant = False
                        context = f"This query belongs to the {other_domain} domain and is not relevant to {domain}."
                
                # Format
                formatted = format_superpack_doc(
                    query=query,
                    domain=domain,
                    relevant=relevant,
                    context=context,
                    source="synthetic_generator",
                    score=1.0 if relevant else 0.0
                )
                
                if self.writer:
                    # Blocking write via sync run in loop or async caller
                    # Since generate_examples is sync, we run it or schedule it
                    # We will resolve this in orchestrator or by writing sync wrapper
                    pass
                
                domain_generated += 1
                total_generated += 1
                
            print(f"[Superpack Generator] Generated {domain_generated} examples for domain: {domain}")

        return total_generated

    def _fill_template(self, tmpl: str) -> str:
        return tmpl.format(
            val=random.choice(["15,000", "45,000", "80,000", "120,000", "250,000", "1,200,000"]),
            year=random.choice(["2023", "2024", "2025", "2026"]),
            town=random.choice(TOWNS),
            sacco=random.choice(SACCO_LIST),
            rate=random.choice(["6.5", "8.0", "9.5", "12.0", "14.5"])
        )


async def run_generation_async(writer, limit_per_domain: int = 10000):
    """Async wrapper for the generator to run in orchestrator."""
    generator = SuperpackDataGenerator(writer=None) # We handle writing in loop to writer
    total = 0
    batch = []
    batch_size = 500
    
    for domain in SUPERPACK_DOMAINS:
        templates = TEMPLATES.get(domain, TEMPLATES["coach"])
        for i in range(limit_per_domain):
            # Pos
            tmpl = random.choice(templates)
            q_pos = generator._fill_template(tmpl)
            doc_pos = format_superpack_doc(
                query=q_pos, domain=domain, relevant=True,
                context=f"Positive training case for Senti AI domain classification classifier in {domain}.",
                source="synthetic_superpack", score=1.0
            )
            batch.append(doc_pos)
            
            # Neg (irrelevant or other domain)
            if i % 2 == 0:
                tmpl = random.choice(IRRELEVANT_TEMPLATES)
                q_neg = generator._fill_template(tmpl)
                context = "Irrelevant distractor case."
            else:
                other = random.choice([d for d in SUPERPACK_DOMAINS if d != domain])
                tmpl = random.choice(TEMPLATES[other])
                q_neg = generator._fill_template(tmpl)
                context = f"Cross-domain negative case (belongs to {other})."
                
            doc_neg = format_superpack_doc(
                query=q_neg, domain=domain, relevant=False,
                context=context, source="synthetic_superpack", score=0.0
            )
            batch.append(doc_neg)
            total += 2
            
            if len(batch) >= batch_size:
                await writer.write(b"".join(batch))
                batch.clear()
                await asyncio.sleep(0.001)  # Yield to event loop
                
        print(f"[Superpack Async] Written {limit_per_domain * 2} cases for domain: {domain}")
        
    if batch:
        await writer.write(b"".join(batch))
        batch.clear()
        
    return total

