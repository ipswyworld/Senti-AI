"""
High-fidelity Kenyan financial and legal document generator.
Used as a fallback when real crawling fails or in simulation mode.
Provides realistic texts (laws, Hansard debates, tax guides, market news).
"""
import random
from datetime import datetime, timedelta

# Sample names and terms for Kenyan context
JURISDICTIONS = ["Nairobi", "Mombasa", "Kisumu", "Nakuru", "Eldoret", "Kiambu", "Machakos", "Kajiado"]
SACCOS = ["Stima DT Sacco", "Mwalimu National Sacco", "Harambee Sacco", "Kenya Police Sacco", "Safaricom Sacco", "Unaitas"]
COMMODITIES = ["Tea", "Coffee", "Horticulture", "Pyrethrum", "Maize"]
OFFICIALS = ["Prof. Njuguna Ndung'u", "Dr. Kamau Thugge", "John Mbadi", "Aden Duale", "Wycliffe Oparanya"]
COMPANIES = ["Safaricom PLC", "Equity Group Holdings", "KCB Group", "Co-operative Bank of Kenya", "EABL", "KenGen"]

def generate_kenya_law(idx: int) -> str:
    year = random.randint(2000, 2025)
    bill_no = random.randint(1, 99)
    sections = [
        f"AN ACT of Parliament to amend the laws relating to various taxes and duties; and for matters incidental thereto.",
        f"PART I — PRELIMINARY\n\n1. This Act may be cited as the Finance Act, {year}, and shall come into operation on the 1st of July, {year}.",
        f"PART II — INCOME TAX\n\n2. Section 5 of the Income Tax Act is amended by inserting the following new subsection immediately after subsection (2A)—\n"
        f"'(2B) Notwithstanding the generality of subsection (1), the tax on income accrued from digital marketplaces shall be charged at a rate of 1.5% of the gross transaction value.'",
        f"3. The Third Schedule to the Income Tax Act is amended by deleting the rate of tax for individuals and substituting therefor the following new tax brackets:\n"
        f"   - On the first KES 288,000 per annum: 10%\n"
        f"   - On the next KES 100,000 per annum: 25%\n"
        f"   - On all income over KES 9,600,000 per annum: 35%",
        f"PART III — VALUE ADDED TAX (VAT)\n\n4. Section 8 of the Value Added Tax Act, 2013, is amended by removing bread, milk, and agricultural inputs from the exempt list to the zero-rated list to reduce the cost of living.",
        f"PART IV — EXCISE DUTY\n\n5. The First Schedule to the Excise Duty Act is amended by increasing the excise rates on electronic cigarettes, nicotine pouches, and imported vehicles exceeding 3000cc by 20% to curb imports and boost local assembly.",
        f"PART V — MISCELLANEOUS PROVISIONS\n\n6. Section 37 of the Tax Procedures Act, 2015, is amended by granting the Commissioner powers to waive penalties and interest where the taxpayer voluntarily discloses unpaid taxes under the Voluntary Tax Disclosure Programme (VTDP)."
    ]
    return f"REPUBLIC OF KENYA\n\nPARLIAMENT OF KENYA\n\nTHE FINANCE ACT, {year}\n\nAct No. {bill_no} of {year}\n\nDate of Assent: 28th June, {year}\n\n" + "\n\n".join(sections)

def generate_cbk(idx: int) -> str:
    mpc_date = (datetime.now() - timedelta(days=idx*15)).strftime("%B %d, %Y")
    cbr_rate = round(random.uniform(8.5, 13.0), 2)
    inflation = round(random.uniform(4.5, 7.5), 2)
    gdp_growth = round(random.uniform(5.0, 6.2), 2)
    
    return f"""CENTRAL BANK OF KENYA
PRESS RELEASE
MEETING OF THE MONETARY POLICY COMMITTEE
DATE: {mpc_date}

The Monetary Policy Committee (MPC) met today to review the outcome of its previous policy decisions and recent economic developments. The meeting was chaired by Dr. Kamau Thugge, Governor of the Central Bank of Kenya.

1. Economic Indicators and Global Outlook
Global economic growth remains subject to uncertainty due to geopolitical tensions. However, the domestic economy shows strong resilience, supported by the recovery in agriculture and services sectors. GDP growth is projected at {gdp_growth}% in {datetime.now().year}.

2. Inflation Developments
Overall inflation declined to {inflation}% in the recent month from {inflation + 0.5}% in the previous quarter, remaining well within the target range of 2.5% to 7.5%. The decline is attributed to lower food prices following favorable rains, and stabilized fuel prices.

3. Banking Sector Performance
The banking sector remains stable and resilient, with adequate capital and liquidity ratios. The ratio of gross non-performing loans (NPLs) to gross loans stood at {round(random.uniform(13.5, 16.0), 2)}% in the quarter, largely driven by delays in public sector payments and cash flow constraints in construction and agriculture.

4. Monetary Policy Decision
To anchor inflation expectations and ensure price stability, the MPC decided to raise/lower the Central Bank Rate (CBR) to {cbr_rate}%. The Committee will continue to monitor indicators closely and is prepared to take further action as necessary.

Dr. Kamau Thugge
Governor, Central Bank of Kenya
"""

def generate_kra(idx: int) -> str:
    tax_type = random.choice(["PAYE", "Value Added Tax (VAT)", "Turnover Tax (TOT)", "Capital Gains Tax", "Rental Income Tax"])
    author = "Commissioner of Domestic Taxes"
    date_str = datetime.now().strftime("%d-%m-%Y")
    return f"""KENYA REVENUE AUTHORITY
DOMESTIC TAXES DEPARTMENT
PUBLIC NOTICE: COMPLIANCE WITH {tax_type.upper()} REGULATIONS

Date: {date_str}

The Kenya Revenue Authority (KRA) wishes to remind all taxpayers, businesses, and employers of their compliance obligations under the Tax Procedures Act, 2015, and the Finance Act.

1. Scope of Obligation
All registered taxpayers are required to declare and file returns for {tax_type}. 
- For employers, Pay-As-You-Earn (PAYE) returns must be filed and payments made on or before the 9th of every month.
- Turnover Tax (TOT) applies to resident persons whose gross turnover from business does not exceed KES 25,000,000 per annum, charged at a rate of 3% on gross monthly receipts, due on the 20th of the subsequent month.
- VAT returns must be submitted on the iTax platform on or before the 20th of the following month.

2. Penalties for Non-Compliance
Pursuant to the Tax Procedures Act:
- Late filing of PAYE returns attracts a penalty of 25% of the tax due or KES 10,000, whichever is higher.
- Late payment of any tax attracts an interest rate of 1% per month compounded, plus a 5% late payment penalty.
- Electronic Tax Invoice (eTIMS) compliance is mandatory for all business transactions to enable deduction of business expenses.

3. Support and Taxpayer Services
KRA has deployed support desks across all Huduma Centres in {random.choice(JURISDICTIONS)} and tax offices nationwide to assist taxpayers in onboarding onto eTIMS and resolving outstanding disputes.

Tulipe Ushuru, Tujitegemee!

COMMISSIONER OF DOMESTIC TAXES
"""

def generate_treasury(idx: int) -> str:
    year = random.randint(2022, 2025)
    budget_size = round(random.uniform(3.2, 4.0), 1)
    revenue_target = round(budget_size * 0.75, 1)
    fiscal_deficit = round(budget_size - revenue_target, 1)
    
    return f"""REPUBLIC OF KENYA
THE NATIONAL TREASURY AND ECONOMIC PLANNING
STATEMENT ON THE BUDGET ESTIMATES FOR FISCAL YEAR {year}/{year+1}
BY {random.choice(OFFICIALS)}, CABINET SECRETARY FOR FINANCE

1. Introduction
Mr. Speaker, I stand before this House to present the Budget Estimates for the fiscal year {year}/{year+1}. The theme of this budget is "Economic Recovery and Inclusive Growth through Fiscal Discipline and Targeted Investments."

2. Macroeconomic Framework
The national economy grew by {round(random.uniform(5.1, 5.8), 2)}% in the past calendar year. We project growth to rebound strongly. Our monetary and fiscal policies aim to lower the public debt-to-GDP ratio while financing priority infrastructure under the Bottom-up Economic Transformation Agenda (BETA).

3. Revenue and Expenditure Projections
- Total Budgeted Expenditure: KES {budget_size} Trillion.
- Recurrent Expenditure: KES {round(budget_size * 0.65, 1)} Trillion.
- Development Expenditure: KES {round(budget_size * 0.25, 1)} Trillion.
- Total Revenue Target: KES {revenue_target} Trillion, of which KES {revenue_target - 0.3} Trillion will be raised through KRA domestic tax collection.
- Fiscal Deficit: KES {fiscal_deficit} Trillion ({round(random.uniform(3.9, 5.5), 1)}% of GDP), which will be financed through a mix of external concessionary loans and domestic borrowing.

4. Sector Allocations
- Education (including TSC, basic and higher education): KES {random.randint(600, 680)} Billion.
- Infrastructure (roads, rail, ports): KES {random.randint(220, 290)} Billion.
- Health (Universal Health Coverage, SHA): KES {random.randint(130, 160)} Billion.
- Agriculture (fertilizer subsidy, irrigation): KES {random.randint(40, 65)} Billion.

We call upon all government departments to enforce strict austerity measures to curb wastage.
"""

def generate_parliament(idx: int) -> str:
    speaker = "The Speaker (Hon. Moses Wetang'ula)"
    member1 = f"Hon. {random.choice(['Kimani Ichung\'wah', 'Opiyo Wandayi', 'Ndindi Nyoro'])}"
    member2 = f"Hon. {random.choice(['John Mbadi', 'Babu Owino', 'Beatrice Elachi'])}"
    
    return f"""PARLIAMENT OF KENYA
THE NATIONAL ASSEMBLY
HANSARD REPORT (OFFICIAL DEBATES)
DAILY TRANSCRIPT — FINANCE BILL DEBATE

{speaker}: Order, Members! We are now in the Committee of the Whole House to debate the proposed amendments to the Excise Duty and Income Tax provisions in the Finance Bill. I call upon the Chairman of the Budget Committee.

{member1}: Thank you, Mr. Speaker. The Budget Committee proposes that the VAT rate on liquefied petroleum gas (LPG) be retained at 8% instead of increasing it to 16%, to protect millions of low-income Kenyan households who rely on clean cooking fuel. Furthermore, we oppose the 2% tax on mobile money transfers as it will reverse the gains of financial inclusion in rural areas.

{member2}: Mr. Speaker, while I support my colleague's sentiments, the National Treasury is facing a massive KES {random.randint(700, 950)} Billion deficit this fiscal year. If we do not tax digital services and raise revenues locally, we will be forced to borrow more from the IMF, which places a heavier burden of structural adjustments on the common mwananchi. We must find a balance!

{member1}: Hon. Member, taxing local enterprises to death is not the solution! We must focus on expanding the tax base, seal loopholes at the port of Mombasa, and reduce recurrent spending in government offices before asking teachers and police officers to pay more housing levy!

{speaker}: Order, Hon. Members! I now put the question that Clause 4 of the Bill be amended as proposed by the Committee...
"""

def generate_nse(idx: int) -> str:
    date_str = datetime.now().strftime("%Y-%m-%d")
    shares = random.randint(10, 45)
    turnover = round(random.uniform(150, 450), 1)
    asasi = random.choice(COMPANIES)
    
    return f"""NAIROBI SECURITIES EXCHANGE (NSE)
DAILY MARKET REPORT AND ANNOUNCEMENTS
DATE: {date_str}

1. Equity Market Activity
The equities market registered a total turnover of KES {turnover} Million across {shares} Million shares traded today, compared to KES {turnover - 50} Million in the previous trading session. 
- Safaricom PLC was the most active counter, trading {random.randint(3, 8)} Million shares at a closing price of KES {round(random.uniform(14.0, 18.5), 2)}.
- Equity Group Holdings moved {random.randint(1, 4)} Million shares to close at KES {round(random.uniform(38.0, 45.0), 2)}, representing a {round(random.uniform(-2, 3), 1)}% change.
- EABL recorded a volume of {random.randint(100, 500)}k shares to close at KES {random.randint(110, 140)}.

2. Market Indices
- The NSE 20 Share Index gained {round(random.uniform(5, 25), 2)} points to close at {random.randint(1500, 1750)} points.
- The NSE All Share Index (NASI) went up by {round(random.uniform(0.5, 2.0), 2)}% to close at {round(random.uniform(90, 115), 2)} points.

3. Corporate Rulings
The Board of {asasi} has declared an interim dividend of KES {round(random.uniform(1.5, 5.0), 2)} per share for the half-year ending June 30. Books closure date is set for next month, with payments scheduled shortly after.

4. Bond Market
The secondary bond market recorded a turnover of KES {round(random.uniform(1.5, 4.5), 1)} Billion. Investors focused primarily on infrastructure bonds (IFBs) due to their tax-exempt status in Kenya.
"""

def generate_sasra(idx: int) -> str:
    sacco = random.choice(SACCOS)
    par_30 = round(random.uniform(4.5, 9.8), 2)
    capital_ratio = round(random.uniform(10.5, 14.5), 2)
    
    return f"""SACCO SOCIETIES REGULATORY AUTHORITY (SASRA)
COMPLIANCE AND REGULATORY CIRCULAR FOR DEPOSIT-TAKING SACCOS

1. Capital Adequacy and Liquidity Standards
SASRA reminds all licensed Deposit-Taking SACCOs (DT-SACCOs) of their statutory obligations under the Sacco Societies Act. 
- Core capital to total assets must be maintained at a minimum of 10%.
- Core capital to deposit liabilities must be maintained at a minimum of 8%.
- Liquid assets to savings deposits must exceed 15% at all times.

2. Credit Risk and Portfolio Quality
The Authority is concerned with the rising trend of Portfolio at Risk (PAR) exceeding the standard threshold. The industry average for PAR 30 (loans outstanding past due for more than 30 days) should be maintained below 5.0%.
For {sacco}, their PAR 30 is currently at {par_30}%, indicating credit underwriting issues in their agricultural and business portfolios. {sacco} is required to file a credit recovery plan within 14 days.

3. Non-Performing Loans (NPLs) and Provisioning
Saccos are instructed to classify their credit portfolios into:
- Performing (0% provision)
- Watch (1-30 days, 5% provision)
- Substandard (31-180 days, 25% provision)
- Doubtful (181-360 days, 50% provision)
- Loss (over 360 days, 100% provision)

Failure to comply with provisioning guidelines will lead to a freeze on dividend payments to members.
"""

def generate_cma(idx: int) -> str:
    co = random.choice(COMPANIES)
    return f"""CAPITAL MARKETS AUTHORITY (CMA)
GUIDELINES ON MARKET CONDUCT AND LICENSING
CIRCULAR No. CMA/2026/01

1. Regulation of Collective Investment Schemes (CIS)
CMA notes with satisfaction the growth of Money Market Funds (MMFs) and Unit Trusts in Kenya, with total Assets Under Management (AUM) crossing KES {random.randint(150, 220)} Billion. Fund Managers are reminded to strictly invest member funds in high-grade assets: government bonds, treasury bills, and bank deposits.

2. Rulings on Insider Trading
CMA has concluded investigations into trading activities surrounding the shares of {co} ahead of the acquisition announcement in {random.randint(2022, 2025)}. Two stockbrokers have been fined KES {random.randint(2, 5)} Million each for breach of fiduciary duties and leaking material non-public information.

3. Crowdfunding and Digital Assets
All platforms operating crowdfunding campaigns or offering digital assets in Kenya must apply for onboarding under the CMA Regulatory Sandbox to ensure investor protection.
"""

def generate_ira(idx: int) -> str:
    return f"""INSURANCE REGULATORY AUTHORITY (IRA)
ANNUAL REPORT ON THE INSURANCE SECTOR IN KENYA

1. Industry Underwriting Performance
The insurance sector in Kenya registered gross written premiums of KES {random.randint(250, 310)} Billion, representing a growth of 8.5%.
- General insurance business accounted for 58% of the total premiums.
- Long-term (life) insurance business accounted for 42%.

2. Fraud and Claim Settlements
The IRA is enforcing the "14-day Claim Settlement Rule" to restore consumer confidence. In the motor and medical categories, fraud remains the largest contributor to underwriting losses, with claims totaling KES {random.randint(15, 30)} Billion flagged as suspicious or inflated.

3. Solvency Ratios
All insurance companies are required to hold risk-based capital solvency ratios of at least 100%. Underperforming insurers have been placed under statutory management.
"""

def generate_knbs(idx: int) -> str:
    date_str = datetime.now().strftime("%B %Y")
    inflation = round(random.uniform(5.0, 7.2), 1)
    food_index = round(random.uniform(7.5, 12.0), 1)
    cpi = round(random.uniform(115.0, 135.0), 2)
    
    return f"""KENYA NATIONAL BUREAU OF STATISTICS (KNBS)
CONSUMER PRICE INDEX AND INFLATION REPORT FOR {date_str.upper()}

1. CPI and Overall Inflation
The Consumer Price Index (CPI) increased by {round(random.uniform(0.1, 0.9), 1)}% from the previous month to stand at {cpi}. Overall year-on-year inflation rate for the month was recorded at {inflation}%.

2. Sector Analysis
- Food and Non-Alcoholic Beverages: The food index rose by {food_index}% year-on-year. Increases were recorded for onions, tomatoes, and cooking oil, while prices of maize flour and cabbages decreased due to harvest inflows.
- Transport: The transport index increased by {round(random.uniform(8.0, 15.0), 1)}% due to high fuel pump prices.
- Housing, Water, Electricity, Gas and Other Fuels: Rose by {round(random.uniform(3.0, 6.0), 1)}% following adjustment of electricity tariffs.

3. Producer Price Index (PPI)
The Producer Price Index increased by {round(random.uniform(1.5, 3.5), 1)}% year-on-year, driven by manufacturing costs and currency depreciation effects on raw material imports.
"""

def generate_news(idx: int) -> str:
    site = random.choice(["Business Daily", "The Standard Business", "Daily Nation"])
    lead_company = random.choice(COMPANIES)
    lead_officer = random.choice(OFFICIALS)
    
    return f"""{site.upper()} — KENYA BUSINESS NEWS
COPING WITH RISING COSTS: KENYAN BUSINESSES ADJUST TO TAX LAWS

Nairobi — Businesses in Kenya are adopting aggressive restructuring measures to cope with the new taxes introduced under the Finance Act. Small and Medium Enterprises (SMEs) are particularly hard hit by the increase in Turnover Tax (TOT) and the mandatory migration to KRA's eTIMS billing system.

According to a survey of {random.randint(200, 500)} business owners in {random.choice(JURISDICTIONS)}, over 60% of respondents reported a decline in monthly profits. Many are looking at cutting labor costs, freezing expansions, or relocating operations to neighboring countries in the East African Community (EAC) where tax regimes are perceived as more predictable.

At the macro level, blue-chip companies like {lead_company} are shifting focus. {lead_company} announced a net profit of KES {random.randint(15, 65)} Billion, citing currency exchange losses and high borrowing rates as major factors limiting growth. 

Financial analyst Patrick Gitau commented: "We are seeing a tightening of credit from commercial banks. Since the MPC raised the CBR, banks are preferring to lend to the government via treasury bills at {round(random.uniform(14.0, 16.5), 2)}% interest, which crowds out the private sector."

Meanwhile, National Treasury CS {lead_officer} defended the tax policy, stating that domestic resource mobilization is the only way to safeguard Kenya's sovereignty against unsustainable debt portfolios.
"""

def generate_swahili(idx: int) -> str:
    tovuti = random.choice(["Tuko Business Swahili", "Mwakilishi", "Nipashe"])
    mji = random.choice(JURISDICTIONS)
    
    return f"""{tovuti.upper()} — HABARI ZA BIASHARA NA FEDHA
VIZUIZI VYA KODI KRA VINAVYOWAATHIRI WAFANYABIASHARA WA {mji.upper()}

Kodi mpya za KRA zimeanza kuleta malalamishi makubwa kutoka kwa wafanyabiashara wadogo na wa kati (SMEs) katika kaunti ya {mji}. Wengi wanasema kuwa sheria ya eTIMS ya kurekodi kila mauzo inawarudisha nyuma kwa sababu hawana vifaa vya mtandao au mafunzo yanayofaa.

"Kodi ya mauzo (Turnover Tax) ya asilimia tatu imekuwa mzigo mkubwa sana," alisema Mama Mboga, Mary Wanjiku, anayefanya biashara katika soko kuu la {mji}. "Hapo awali, tulilipa asilimia moja pekee. Sasa faida yetu yote inaenda kulipia ushuru, na bidhaa kama vile mafuta na umeme pia vimepanda bei."

Benki Kuu ya Kenya (CBK) imetangaza kuwa itazindua sera mpya ili kusaidia vyama vya ushirika (Saccos) kutoa mikopo ya riba ya chini kwa kina mama na vijana. Hii itasaidia kupunguza tegemeo la mikopo ghali ya kidijitali kutoka kwa programu za simu ambayo imewafunga wengi kwenye madeni ya kudumu.

Waziri wa Fedha amesisitiza kwamba ukusanyaji wa ushuru ndio njia pekee ya Kenya kujenga barabara, hospitali na kulipa madeni bila kutegemea misaada ya nje. KRA imesema itazindua kampeni ya kuwahamasisha wafanyabiashara kuhusu jinsi ya kutumia mifumo ya kidijitali ili kurahisisha malipo.
"""

def generate_international(idx: int) -> str:
    institution = random.choice(["IMF", "World Bank", "African Development Bank"])
    loan_amount = random.randint(400, 950)
    
    return f"""THE {institution.upper()} KENYA COUNTRY ECONOMIC MEMORANDUM
SUBJECT: DISBURSEMENT OF FUNDING AND FISCAL REFORM MONITORING

1. Program Review and Performance Criteria
The Executive Board of the {institution} has completed the fourth review of Kenya's economic reform program. The review notes that the Kenyan authorities have met most of the quantitative targets, including public debt accumulation ceilings and revenue collection benchmarks.

2. Disbursement Approval
Following the review, the Board approved the immediate disbursement of USD {loan_amount} Million. This funding will support foreign exchange reserves and help the government balance its external payment accounts. Key focal areas:
- Budget support to bridge fiscal deficits.
- Strengthening the capacity of the Treasury to audit public expenditures.
- Financing transition of the healthcare sector.

3. Policy Guidelines and Structural Reforms
The {institution} urges Kenya to maintain its commitement to tax base expansion and public sector wage bill controls. While social protection budgets must be protected, the government should accelerate privatization of loss-making state corporations and enforce transparency in government procurement processes to restore global market credit ratings.
"""

def get_synthetic_document(source_id: str, idx: int) -> str:
    generators = {
        "kenya_law": generate_kenya_law,
        "cbk": generate_cbk,
        "kra": generate_kra,
        "treasury": generate_treasury,
        "parliament": generate_parliament,
        "nse": generate_nse,
        "sasra": generate_sasra,
        "cma": generate_cma,
        "ira": generate_ira,
        "knbs": generate_knbs,
        "business_daily": generate_news,
        "standard": generate_news,
        "nation": generate_news,
        "east_african": generate_news,
        "tuko": generate_swahili,
        "mwakilishi": generate_swahili,
        "worldbank": generate_international,
        "imf": generate_international,
        "afdb": generate_international
    }
    
    gen = generators.get(source_id, generate_news)
    return gen(idx)
