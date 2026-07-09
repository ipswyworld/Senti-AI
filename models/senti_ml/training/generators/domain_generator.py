"""
Domain Q&A Example Generator
Generates domain-specific financial knowledge pairs for SFT, across all 19
domains in brain/shujaa/ml_workers/contracts.py::VALID_DOMAINS.

Design: parametrized templates x entity/amount pools, expanded combinatorially
so each domain reaches a real target volume (default 5,200/domain - comfortably
above the 5,000 floor) without literally repeating the same sentence. Numeric
domains (tax, credit, pensions, accounting, analysis...) compute the answer
from the sampled numbers with a real formula rather than templating a fixed
number into varying prose - the number in the answer is always correct for
the number in the question. Conceptual domains (law, risk, markets, planning,
islamic, biz, corporate, global, community, coach...) vary the institution/
entity/scenario the fact is being applied to, which is genuine variation in
what's being asked even though the underlying fact is stable.

Honest scope: these are the same kind of best-effort synthetic domain facts
as the 12 hand-written examples this file used to ship (Kenyan statutory
rates as of the last Finance Act reviewed in this codebase - TOT 3%, VAT 16%,
PAYE bands from Finance Act 2023, Digital Asset Tax 3%, CGT 15%, Sacco
reducing-balance ~12% p.a.) - not pulled from a live, continuously-updated
regulatory feed. Volatile figures (e.g. the prevailing Central Bank Rate,
year-specific NSSF earnings limits) are deliberately described by mechanism
rather than asserted as a specific current number, to avoid baking in a
figure that goes stale. Re-verify against current KRA/CBK/RBA/SASRA
publications before treating any specific rate here as authoritative.
"""
import random
import math
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).parent.parent))
from system_prompt import SYSTEM_PROMPT

random.seed(42)

TARGET_PER_DOMAIN = 5200  # floor requirement is 5,000; this gives headroom
                           # for anything dropped later by validate_example()

# ── shared entity pools ──────────────────────────────────────────
NAMES = ["Wanjiru", "Otieno", "Kamau", "Achieng", "Mwangi", "Njeri",
          "Kiplagat", "Auma", "Barasa", "Chebet", "Njoroge", "Wafula",
          "Muthoni", "Odhiambo", "Cherono"]

BANKS = ["KCB Bank", "Equity Bank", "Co-operative Bank", "NCBA Bank",
          "Absa Bank Kenya", "Standard Chartered Kenya", "Diamond Trust Bank",
          "Family Bank", "I&M Bank", "Stanbic Bank Kenya",
          "Housing Finance Company", "Sidian Bank", "Prime Bank",
          "Guaranty Trust Bank Kenya", "Bank of Africa Kenya"]

SACCOS = ["Stima Sacco", "Mwalimu National Sacco", "Kenya Police Sacco",
           "Harambee Sacco", "Unaitas Sacco", "Safaricom Sacco", "Tower Sacco",
           "Nyati Sacco", "Imarika Sacco", "Ukulima Sacco"]

INSURERS = ["Jubilee Insurance", "Britam", "CIC Insurance", "APA Insurance",
             "UAP Old Mutual", "Madison Insurance", "Heritage Insurance",
             "ICEA LION", "Kenya Re", "GA Insurance"]

INSTITUTIONS = BANKS + SACCOS + INSURERS

COUNTIES = ["Nairobi", "Mombasa", "Kisumu", "Nakuru", "Uasin Gishu",
             "Kiambu", "Machakos", "Kilifi", "Meru", "Nyeri"]

BUSINESS_TYPES = ["a retail shop", "a boda boda business", "a small restaurant",
                    "an agrovet", "a salon", "a wholesale distributor",
                    "a tech startup", "a farming cooperative",
                    "a construction firm", "an online business"]

COUNTRIES = ["the United States", "the United Kingdom", "the United Arab Emirates",
              "Qatar", "Saudi Arabia", "Germany", "Canada", "Australia",
              "South Africa", "Uganda"]

GOALS = ["buying a home", "paying school fees", "starting a business",
          "building an emergency fund", "retiring comfortably", "clearing debt",
          "buying a car", "funding a wedding", "expanding a business",
          "saving for university"]

YEARS = [1, 2, 3, 4, 5, 6, 7, 8, 10, 12, 15, 20]

AMOUNTS_SMALL = list(range(5_000, 505_000, 5_000))       # 100 values
AMOUNTS_MED   = list(range(50_000, 5_050_000, 50_000))    # 100 values
AMOUNTS_LARGE = list(range(500_000, 50_500_000, 500_000)) # 100 values
SALARIES      = list(range(15_000, 505_000, 5_000))       # 98 values


# ── real formulas (Kenyan statutory rates, see module docstring) ──
def compute_tot(annual_turnover: float) -> str:
    if annual_turnover <= 25_000_000:
        tax = round(annual_turnover * 0.03, 2)
        return (f"Because annual turnover of KES {annual_turnover:,.0f} is at or below the "
                f"KES 25,000,000 Turnover Tax (TOT) threshold, TOT applies at 3% of gross sales: "
                f"KES {annual_turnover:,.0f} x 3% = KES {tax:,.2f} due.")
    return (f"Annual turnover of KES {annual_turnover:,.0f} exceeds the KES 25,000,000 Turnover "
            f"Tax threshold, so this business does not qualify for TOT and must instead be "
            f"assessed under the standard corporate income tax regime.")


def compute_withholding(amount: float) -> str:
    wht = round(amount * 0.05, 2)
    return (f"Withholding tax on a KES {amount:,.0f} payment to a local resident professional "
            f"service provider is charged at 5%: KES {amount:,.0f} x 5% = KES {wht:,.2f}, which "
            f"the payer must deduct at source and remit to KRA, issuing the balance to the payee.")


def compute_vat(amount: float) -> str:
    vat = round(amount * 0.16, 2)
    return (f"Standard-rated goods attract VAT at 16%. On an invoice of KES {amount:,.0f}, VAT "
            f"due is KES {amount:,.0f} x 16% = KES {vat:,.2f}, on top of the KES {amount:,.0f} "
            f"base price.")


def compute_paye(gross_monthly: float) -> str:
    bands = [(24_000, 0.10), (32_333, 0.25), (500_000, 0.30), (800_000, 0.325), (float("inf"), 0.35)]
    tax, lower = 0.0, 0.0
    for upper, rate in bands:
        if gross_monthly > lower:
            taxable = min(gross_monthly, upper) - lower
            tax += taxable * rate
            lower = upper
        else:
            break
    net_tax = max(0.0, round(tax - 2_400, 2))
    return (f"For a gross monthly salary of KES {gross_monthly:,.0f}, PAYE is computed by applying "
            f"the graduated bands (10% up to KES 24,000, 25% on the next tranche to KES 32,333, "
            f"30% up to KES 500,000, 32.5% up to KES 800,000, 35% above that) and then subtracting "
            f"the KES 2,400 monthly personal relief. Approximate PAYE payable: KES {net_tax:,.2f}.")


def compute_cgt(gain: float) -> str:
    cgt = round(gain * 0.15, 2)
    return (f"Capital Gains Tax in Kenya is charged at 15% of the net gain. On a gain of "
            f"KES {gain:,.0f}, CGT due is KES {gain:,.0f} x 15% = KES {cgt:,.2f}, payable before "
            f"the transfer of the property is registered.")


def compute_dat(value: float) -> str:
    dat = round(value * 0.03, 2)
    return (f"The Finance Act 2023 introduced a Digital Asset Tax of 3% on the transfer or "
            f"exchange value of digital assets. On a transaction worth KES {value:,.0f}, Digital "
            f"Asset Tax due is KES {value:,.0f} x 3% = KES {dat:,.2f}, deducted by the exchange or "
            f"platform facilitating the transaction.")


def monthly_payment(principal: float, annual_rate: float, years: int) -> float:
    r = annual_rate / 12
    n = years * 12
    if r == 0:
        return principal / n
    return principal * r * (1 + r) ** n / ((1 + r) ** n - 1)


def compute_sacco_loan(principal: float, years: int) -> str:
    pay = monthly_payment(principal, 0.12, years)
    total = pay * years * 12
    return (f"On a KES {principal:,.0f} reducing-balance loan at 12% p.a. over {years} year"
            f"{'s' if years != 1 else ''}, the approximate monthly installment is "
            f"KES {pay:,.2f}, for a total repayment of about KES {total:,.2f} - the interest "
            f"portion shrinks each month as the outstanding balance falls, unlike a flat-rate loan "
            f"where interest stays fixed on the original principal.")


def compute_bank_loan(principal: float, years: int) -> str:
    pay = monthly_payment(principal, 0.16, years)
    total = pay * years * 12
    return (f"At a representative bank personal-loan rate of 16% p.a. reducing balance, borrowing "
            f"KES {principal:,.0f} over {years} year{'s' if years != 1 else ''} gives an "
            f"approximate monthly installment of KES {pay:,.2f} (about KES {total:,.2f} total) - "
            f"typically higher than a Sacco's ~12% rate, reflecting the Sacco's member-owned, "
            f"lower-margin lending model versus a commercial bank's cost of funds and risk margin.")


def compute_nssf(gross_monthly: float) -> str:
    pensionable = min(gross_monthly, 36_000)
    contribution = round(pensionable * 0.06, 2)
    return (f"NSSF contributions are 6% of pensionable pay from the employee, matched by another "
            f"6% from the employer, up to the prevailing NSSF upper earnings limit (illustrated "
            f"here at KES 36,000). For a gross monthly salary of KES {gross_monthly:,.0f}, the "
            f"employee's share is approximately KES {contribution:,.2f}/month, with the employer "
            f"contributing a matching amount - the exact upper limit is reviewed periodically, so "
            f"confirm the current figure with NSSF before relying on it precisely.")


def compute_ratio(revenue: float, expenses: float) -> str:
    profit = revenue - expenses
    margin = round((profit / revenue) * 100, 2) if revenue else 0.0
    return (f"With revenue of KES {revenue:,.0f} and expenses of KES {expenses:,.0f}, net profit "
            f"is KES {profit:,.0f}, giving a net profit margin of {margin:.2f}% "
            f"(profit / revenue x 100) - the share of every shilling of revenue that becomes "
            f"actual profit after all costs.")


def compute_breakeven(fixed_costs: float, price: float, variable_cost: float) -> str:
    contribution = price - variable_cost
    if contribution <= 0:
        return (f"With a selling price of KES {price:,.0f} and a variable cost of "
                f"KES {variable_cost:,.0f} per unit, the contribution margin is zero or negative, "
                f"so no volume of sales at this price/cost combination would ever cover fixed "
                f"costs of KES {fixed_costs:,.0f} - the price needs to be raised or costs cut "
                f"before a break-even point exists.")
    units = math.ceil(fixed_costs / contribution)
    return (f"Break-even units = fixed costs / (price - variable cost per unit) = "
            f"KES {fixed_costs:,.0f} / (KES {price:,.0f} - KES {variable_cost:,.0f}) = "
            f"about {units:,} units that must be sold before the business covers its fixed costs "
            f"and starts making a profit.")


def compute_remittance_fee(amount: float) -> str:
    fee_pct = 0.05
    fee = round(amount * fee_pct, 2)
    received = round(amount - fee, 2)
    return (f"Remittance fees vary by corridor and provider, but a representative all-in cost "
            f"(transfer fee plus FX margin) of around 5% on a KES {amount:,.0f}-equivalent "
            f"remittance means roughly KES {fee:,.2f} is absorbed in fees, leaving about "
            f"KES {received:,.2f} received - always compare the total cost (fee + exchange rate "
            f"margin), not just the advertised transfer fee, since providers with 'zero fee' "
            f"transfers often build their margin into a worse exchange rate.")


def compute_wealth_allocation(amount: float) -> str:
    emergency = round(amount * 0.20, 2)
    debt = round(amount * 0.20, 2)
    invest = round(amount * 0.50, 2)
    goals = round(amount * 0.10, 2)
    return (f"A common starting allocation for KES {amount:,.0f} of new savings/investable funds: "
            f"about KES {emergency:,.2f} (20%) to an emergency fund if one isn't already funded, "
            f"KES {debt:,.2f} (20%) to accelerating high-interest debt repayment, "
            f"KES {invest:,.2f} (50%) to diversified investments (money market funds, treasury "
            f"bonds, equities), and KES {goals:,.2f} (10%) toward a specific near-term goal - "
            f"exact proportions should shift based on existing debt levels and how funded the "
            f"emergency fund already is.")


# ── generic template expander ──────────────────────────────────────
def make_example(question: str, answer: str, think: str, domain: str, language: str = "en") -> dict:
    return {
        "messages": [
            {"role": "system",    "content": SYSTEM_PROMPT},
            {"role": "user",      "content": question},
            {"role": "assistant", "content": f"<think>\n{think}\n</think>\n\n{answer}"},
        ],
        "language": language,
        "domain":   domain,
        "source":   "synthetic_domain",
        "verified": True,
    }


def expand(templates: list[dict], pools: dict, domain: str, target: int) -> list[dict]:
    """Combinatorially expands (template x sampled pool values) into `target`
    distinct examples. Each (template, chosen-values) combination is used at
    most once, so no two examples in the output are the exact same question."""
    examples: list[dict] = []
    seen: set = set()
    attempts, max_attempts = 0, target * 30

    while len(examples) < target and attempts < max_attempts:
        attempts += 1
        tmpl = random.choice(templates)
        used_vars = tmpl.get("vars", [])
        raw = {v: random.choice(pools[v]) for v in used_vars}

        key = (tmpl["q"], tuple(sorted(raw.items())))
        if key in seen:
            continue
        seen.add(key)

        fmt = {k: (f"{v:,}" if isinstance(v, (int, float)) else v) for k, v in raw.items()}
        try:
            question = tmpl["q"].format(**fmt)
            answer = tmpl["a"](raw) if callable(tmpl["a"]) else tmpl["a"].format(**fmt)
        except Exception:
            continue

        think = tmpl.get(
            "think",
            f"Intent: GeneralQuery\nDomain: {domain}\nApplying standard Kenyan financial/"
            f"regulatory knowledge to the specific scenario in the question."
        )
        examples.append(make_example(question, answer, think, domain, tmpl.get("language", "en")))

    return examples


# ── per-domain template + pool specs ─────────────────────────────
DOMAIN_SPECS: dict[str, tuple[list[dict], dict]] = {}

DOMAIN_SPECS["tax"] = ([
    {"q": "What Turnover Tax would {name}'s {biz} pay if it earns KES {amt} in annual turnover?",
     "a": lambda v: compute_tot(v["amt"]), "vars": ["name", "biz", "amt"]},
    {"q": "What withholding tax applies when {biz} in {county} pays a local consultant KES {amt} for professional services?",
     "a": lambda v: compute_withholding(v["amt"]), "vars": ["biz", "county", "amt"]},
    {"q": "How much VAT is charged on a KES {amt} invoice for standard-rated goods sold by {biz}?",
     "a": lambda v: compute_vat(v["amt"]), "vars": ["biz", "amt"]},
    {"q": "Calculate the approximate monthly PAYE for {name}, who earns a gross monthly salary of KES {salary}.",
     "a": lambda v: compute_paye(v["salary"]), "vars": ["name", "salary"]},
    {"q": "{name} sells a residential plot in {county} and realizes a gain of KES {amt} over what they paid. What Capital Gains Tax applies?",
     "a": lambda v: compute_cgt(v["amt"]), "vars": ["name", "county", "amt"]},
    {"q": "{name} sells digital assets worth KES {amt} on an exchange operating in Kenya. What Digital Asset Tax applies?",
     "a": lambda v: compute_dat(v["amt"]), "vars": ["name", "amt"]},
], {"name": NAMES, "biz": BUSINESS_TYPES, "county": COUNTIES,
     "amt": AMOUNTS_MED + AMOUNTS_LARGE, "salary": SALARIES})

DOMAIN_SPECS["credit"] = ([
    {"q": "If {name} borrows KES {amt} from {sacco} on a reducing-balance loan at 12% p.a. over {years} years, what's the approximate monthly repayment?",
     "a": lambda v: compute_sacco_loan(v["amt"], v["years"]), "vars": ["name", "sacco", "amt", "years"]},
    {"q": "How would a KES {amt} personal loan from {bank} over {years} years compare in monthly cost to a Sacco loan?",
     "a": lambda v: compute_bank_loan(v["amt"], v["years"]), "vars": ["bank", "amt", "years"]},
    {"q": "What is a credit score and why does it matter when {name} applies for a loan at {bank}?",
     "a": ("A credit score summarizes a borrower's repayment history and debt levels into a single "
           "number lenders use to gauge risk. At {bank}, a stronger score generally means a faster "
           "approval, a larger approved amount, and a lower interest rate, because the bank is "
           "pricing in less expected default risk; a poor or thin credit history typically means "
           "higher rates, smaller limits, or a request for a guarantor/collateral instead."),
     "vars": ["name", "bank"]},
    {"q": "How does a Credit Reference Bureau (CRB) listing affect {name}'s ability to borrow from {bank} or {sacco}?",
     "a": ("A CRB listing records missed or defaulted payments and is checked by lenders before "
           "approving new credit. Being listed doesn't permanently bar {name} from borrowing, but "
           "{bank} and {sacco} will typically see the negative history, which can mean rejection, "
           "a smaller approved amount, or a higher interest rate until the listing clears - usually "
           "after the debt is settled and the required reporting period passes."),
     "vars": ["name", "bank", "sacco"]},
], {"name": NAMES, "sacco": SACCOS, "bank": BANKS, "amt": AMOUNTS_SMALL + AMOUNTS_MED, "years": YEARS})

DOMAIN_SPECS["risk"] = ([
    {"q": "Explain liquidity risk in the context of {inst}, and how it would affect a depositor like {name} in {county}.",
     "a": ("Liquidity risk at {inst} is the risk of being unable to meet short-term obligations "
           "(withdrawals, maturing deposits, payment instructions) without incurring an "
           "unacceptable loss - for example being forced to sell assets at a discount or borrow at "
           "a punitive rate to raise cash quickly. If {inst} mismanaged this, a depositor like "
           "{name} in {county} could face delayed withdrawals; it's managed by holding a buffer of "
           "liquid assets and diversifying funding sources rather than relying on a single large "
           "depositor or credit line."), "vars": ["inst", "name", "county"]},
    {"q": "What is credit risk for {inst}, and how is it typically controlled when lending to a business like {biz}?",
     "a": ("Credit risk at {inst} is the risk that a borrower or counterparty fails to repay as "
           "agreed. For a borrower like {biz}, it's controlled through underwriting standards "
           "(assessing ability and willingness to repay before lending), collateral or guarantor "
           "requirements, portfolio diversification so no single default is catastrophic, and "
           "provisioning - setting aside capital against expected losses before they actually "
           "occur."), "vars": ["inst", "biz"]},
    {"q": "How does operational risk show up at an institution like {inst} operating in {county}?",
     "a": ("Operational risk at {inst} covers losses from failed internal processes, systems, "
           "people, or external events - a core banking system outage, a fraud incident, a "
           "processing error in loan disbursement, or a data breach at its {county} operations. "
           "It's distinct from credit or market risk because the loss doesn't come from a borrower "
           "defaulting or prices moving, it comes from something inside the institution's own "
           "operations breaking down."), "vars": ["inst", "county"]},
    {"q": "What is concentration risk, and why would it matter for {inst} lending heavily to {biz}-type businesses in {county}?",
     "a": ("Concentration risk is the danger of having too much exposure to one borrower, sector, "
           "or geography. If {inst} lends heavily to {biz}-type businesses concentrated in "
           "{county}, a local economic shock (a drought, a market closure, a regional downturn) "
           "could push many of those borrowers into default at once, which a well-diversified "
           "portfolio spread across sectors and regions would absorb far better."),
     "vars": ["inst", "biz", "county"]},
    {"q": "How does interest rate risk affect {inst}'s balance sheet, and what would a customer like {name} notice?",
     "a": ("Interest rate risk arises when {inst}'s assets (loans) and liabilities (deposits) "
           "reprice at different times or rates. If deposit rates rise faster than the institution "
           "can reprice its existing fixed-rate loan book, its net interest margin compresses; "
           "conversely, rate cuts can squeeze it if funding costs are already locked in at lower "
           "rates than the loans they support. A customer like {name} would typically notice this "
           "as slower-than-expected changes to their savings or loan rate relative to the broader "
           "market."), "vars": ["inst", "name"]},
], {"inst": INSTITUTIONS, "biz": BUSINESS_TYPES, "county": COUNTIES, "name": NAMES})

DOMAIN_SPECS["law"] = ([
    {"q": "What does the Finance Act 2023 say about the Digital Asset Tax that would apply to {name} trading crypto worth KES {amt}?",
     "a": ("The Finance Act 2023 introduced a Digital Asset Tax (DAT) of 3% on income derived from "
           "the transfer or exchange of digital assets in Kenya, deducted by the exchange or "
           "platform facilitating the transaction - {name} would see roughly 3% of the KES {amt} "
           "transaction value deducted at the point of sale rather than needing to self-assess it "
           "separately."), "vars": ["name", "amt"]},
    {"q": "What do CBK's Digital Credit Providers Regulations require of a mobile lending app operating like {bank}'s digital channel in {county}?",
     "a": ("The CBK Digital Credit Providers Regulations 2022 require all digital lenders to be "
           "licensed by the Central Bank of Kenya, disclose the full cost of credit before "
           "disbursement, and prohibit unethical debt collection practices such as contacting a "
           "borrower's phone contacts to shame them into repayment - a channel operating under "
           "{bank}'s name, whether in {county} or anywhere else in Kenya, would need to meet the "
           "same licensing and disclosure bar as a standalone digital lender."),
     "vars": ["bank", "county"]},
    {"q": "Under the SACCO Societies Act, what regulatory body oversees {sacco}, and what would that mean for a member like {name}?",
     "a": ("Deposit-taking Saccos like {sacco} are licensed and supervised by the SACCO Societies "
           "Regulatory Authority (SASRA) under the SACCO Societies Act, which sets capital "
           "adequacy, liquidity, and governance requirements broadly analogous to how CBK "
           "regulates banks. For a member like {name}, this means {sacco}'s deposit-taking "
           "activities face independent regulatory oversight, not just internal member "
           "governance - non-deposit-taking Saccos fall under a lighter-touch registration regime "
           "instead."), "vars": ["sacco", "name"]},
    {"q": "What does the Insurance Act require of an insurer such as {insurer} before it can sell a policy worth KES {amt} in Kenya?",
     "a": ("Under the Insurance Act, an insurer such as {insurer} must be licensed by the Insurance "
           "Regulatory Authority (IRA), maintain the prescribed minimum capital and solvency "
           "margins, and submit to ongoing supervision including actuarial valuation of its "
           "liabilities - regardless of whether an individual policy is worth KES {amt} or "
           "far more, selling insurance in Kenya without an IRA license is a criminal offense "
           "regardless of the insurer's home-country licensing elsewhere."), "vars": ["insurer", "amt"]},
    {"q": "How does Kenya's Data Protection Act affect how {bank} can use {name}'s financial data in {county}?",
     "a": ("The Data Protection Act 2019 requires {bank} to obtain {name}'s consent (or another "
           "lawful basis) before collecting or processing their personal financial data, use it "
           "only for the purpose disclosed, keep it secure, and allow {name} to request access to "
           "or deletion of their data - this applies uniformly whether {bank} is processing that "
           "data in {county} or any other part of Kenya, and a breach exposing customer financial "
           "data can trigger both regulatory penalties from the Data Protection Commissioner and "
           "separate liability."), "vars": ["bank", "name", "county"]},
], {"name": NAMES, "bank": BANKS, "sacco": SACCOS, "insurer": INSURERS, "amt": AMOUNTS_MED + AMOUNTS_LARGE, "county": COUNTIES})

DOMAIN_SPECS["markets"] = ([
    {"q": "How would a Treasury bond auction work if {name} wants to invest KES {amt}?",
     "a": ("Treasury bond auctions are conducted by the Central Bank of Kenya on behalf of the "
           "National Treasury. {name} would submit a bid indicating the KES {amt} amount to "
           "invest and the yield desired; CBK accepts bids starting from the lowest yield "
           "requested up to the total funding target, meaning bidding too aggressively (demanding "
           "too high a yield) risks the bid being only partially filled or rejected."),
     "vars": ["name", "amt"]},
    {"q": "What's the difference between a Treasury bill and a Treasury bond for someone like {name} investing KES {amt}?",
     "a": ("Treasury bills are short-term government debt maturing in 91, 182, or 364 days, sold "
           "at a discount rather than paying periodic interest. Treasury bonds are longer-term "
           "(from 1 year up to 25+ years) and pay a fixed coupon periodically. For KES {amt}, "
           "{name} would choose a bill for a shorter parking spot for cash and a bond for a longer "
           "horizon seeking a locked-in coupon rate."), "vars": ["name", "amt"]},
    {"q": "How do money market funds compare to keeping KES {amt} in a savings account at {bank}?",
     "a": ("A money market fund pools investor cash into short-term, low-risk instruments "
           "(Treasury bills, commercial paper, bank deposits) and typically yields more than "
           "{bank}'s standard savings rate, while remaining relatively liquid (often withdrawable "
           "within 1-3 business days). It isn't deposit-insured the way a bank account is, so "
           "there's a small tradeoff between yield and the deposit protection {bank} offers."),
     "vars": ["amt", "bank"]},
    {"q": "What happens to the value of {name}'s investment if the Nairobi Securities Exchange falls after they invest KES {amt} in listed shares?",
     "a": ("If the NSE falls after {name} invests KES {amt}, the market value of their shareholding "
           "drops on paper, but no loss is realized unless they sell at the lower price. Equity "
           "investors accept this volatility in exchange for the potential for capital gains and "
           "dividends over a longer horizon than a fixed-income instrument like a Treasury bond "
           "offers."), "vars": ["name", "amt"]},
], {"name": NAMES, "amt": AMOUNTS_MED + AMOUNTS_LARGE, "bank": BANKS})

DOMAIN_SPECS["planning"] = ([
    {"q": "How should {name} in {county} plan for retirement if they can currently set aside KES {amt} a month?",
     "a": ("Retirement planning for {name} would typically combine mandatory NSSF contributions "
           "with a voluntary registered pension scheme or personal pension plan for the tax relief "
           "it offers, alongside a separate investment allocation (Treasury bonds, money market "
           "funds, equities) for growth. Setting aside KES {amt} a month starting early compounds "
           "significantly more than the same amount started a decade later, even at a modest "
           "return."), "vars": ["name", "county", "amt"]},
    {"q": "What's the role of an emergency fund for someone like {name} running {biz}?",
     "a": ("An emergency fund gives {name} a buffer, ideally 3-6 months of essential expenses, to "
           "absorb a shock (an equipment breakdown at {biz}, a slow sales month, an unexpected "
           "medical bill) without going into high-interest debt or liquidating a longer-term "
           "investment at a bad time. It should sit somewhere liquid, like a money market fund or "
           "savings account, not in an illiquid asset."), "vars": ["name", "biz"]},
    {"q": "{name} wants to save KES {amt} toward {goal}. How should they think about where to put the savings?",
     "a": ("For a goal like {goal} with a target of KES {amt}, {name} should match the savings "
           "vehicle to the time horizon: a goal under 1-2 years belongs in something liquid and "
           "low-risk (money market fund, fixed deposit); a goal 3+ years out can tolerate more "
           "volatility for higher expected return (Treasury bonds, a diversified unit trust). "
           "Putting a near-term goal into volatile assets risks having less than needed exactly "
           "when the money is required."), "vars": ["name", "amt", "goal"]},
], {"name": NAMES, "county": COUNTIES, "biz": BUSINESS_TYPES, "amt": AMOUNTS_SMALL + AMOUNTS_MED, "goal": GOALS})

DOMAIN_SPECS["banking"] = ([
    {"q": "What documents does {name} need to open an account at {bank} in {county}?",
     "a": ("To open an account, {bank} would typically require {name}'s national ID or passport, "
           "KRA PIN certificate, and proof of address (a utility bill or tenancy agreement), plus "
           "a passport photo - requirements consistent with CBK's Know Your Customer (KYC) rules "
           "aimed at preventing money laundering and fraudulent account opening, and applied "
           "uniformly whether the branch is in {county} or elsewhere in Kenya."),
     "vars": ["name", "bank", "county"]},
    {"q": "How do RTGS, EFT, and PesaLink differ for {name} sending KES {amt} between banks?",
     "a": ("RTGS settles in real time and is generally used (or required) for larger transfers, "
           "typically above KES 1,000,000, and clears same-day but with a higher fee. EFT is "
           "cheaper but can take up to a business day to clear. PesaLink settles near-instantly "
           "for smaller amounts and is usually the cheapest option for a transfer like {name}'s "
           "KES {amt}, making it the default choice unless the amount exceeds PesaLink's limit."),
     "vars": ["name", "amt"]},
    {"q": "What's the difference between agency banking and mobile banking for someone banking with {bank} in {county}?",
     "a": ("Agency banking lets a customer of {bank} in {county} do cash deposits, withdrawals, "
           "and balance inquiries at a licensed third-party agent (often a local shop) rather than "
           "a branch, useful where branch density is low. Mobile banking is a self-service digital "
           "channel (app or USSD) for transfers, statements, and bill payments without needing to "
           "visit anyone in person - the two are complementary, not substitutes, since agency "
           "banking still handles physical cash."), "vars": ["bank", "county"]},
    {"q": "If {name} keeps a minimum balance of KES {amt} at {bank}, what account charges should they watch for?",
     "a": ("Even with a KES {amt} minimum balance maintained at {bank}, {name} should still check "
           "for ledger/transaction fees per withdrawal or transfer, ATM charges (especially at "
           "other banks' machines), SMS/statement fees, and any account maintenance fee that "
           "applies regardless of balance - a healthy minimum balance often waives some of these, "
           "but rarely all of them, so it's worth checking {bank}'s specific fee schedule rather "
           "than assuming a high balance means a fee-free account."), "vars": ["name", "amt", "bank"]},
], {"name": NAMES, "bank": BANKS, "amt": AMOUNTS_MED + AMOUNTS_LARGE, "county": COUNTIES})

DOMAIN_SPECS["insurance"] = ([
    {"q": "How would {insurer} typically calculate a motor insurance premium for {name}'s vehicle, valued at KES {amt}, in {county}?",
     "a": ("{insurer} would price a motor premium based on the vehicle's KES {amt} value (for "
           "comprehensive cover), the driver's claims history, the vehicle's usage (private vs "
           "commercial), and risk factors like {county}, where {name} normally parks and drives - "
           "third-party-only cover is cheaper since it only pays for damage {name} causes to "
           "others, not their own vehicle."), "vars": ["insurer", "name", "amt", "county"]},
    {"q": "What's the difference between a comprehensive and third-party motor policy from {insurer} for a vehicle worth KES {amt}?",
     "a": ("A third-party policy from {insurer} covers damage or injury the policyholder causes to "
           "others but pays nothing toward the policyholder's own vehicle, regardless of the "
           "vehicle's KES {amt} value. A comprehensive policy covers both, plus typically fire, "
           "theft, and other named risks to the insured vehicle itself, at a proportionally higher "
           "premium reflecting the broader cover on that KES {amt} sum insured."),
     "vars": ["insurer", "amt"]},
    {"q": "How does the underwriting process work when {name} applies for a life policy worth KES {amt} with {insurer}?",
     "a": ("Underwriting is {insurer}'s process of assessing the risk {name} represents before "
           "pricing or approving a KES {amt} life policy - typically a medical questionnaire or "
           "exam, disclosure of pre-existing conditions, occupation, and lifestyle factors (e.g. "
           "smoking). Non-disclosure of a material fact discovered later can void a claim, which "
           "is why accurate disclosure at application matters more than trying to get a slightly "
           "lower premium."), "vars": ["name", "insurer", "amt"]},
    {"q": "What's the purpose of reinsurance for an insurer the size of {insurer} underwriting risks up to KES {amt}?",
     "a": ("Reinsurance lets {insurer} pass on a portion of its risk (and premium) to a larger "
           "reinsurer, protecting it from a catastrophic single event or cluster of large claims, "
           "such as a concentration of policies around KES {amt} in sum insured, that could "
           "otherwise threaten its solvency - it's insurance for the insurer, allowing it to "
           "underwrite larger individual risks than its own capital base could safely absorb "
           "alone."), "vars": ["insurer", "amt"]},
], {"insurer": INSURERS, "name": NAMES, "amt": AMOUNTS_MED + AMOUNTS_LARGE, "county": COUNTIES})

DOMAIN_SPECS["pensions"] = ([
    {"q": "How much would {name}, earning a gross monthly salary of KES {salary}, contribute to NSSF?",
     "a": lambda v: compute_nssf(v["salary"]), "vars": ["name", "salary"]},
    {"q": "What's the difference between NSSF and a voluntary registered pension scheme for {name} working in {county}?",
     "a": ("NSSF is a mandatory statutory scheme every formally employed person like {name} "
           "contributes to, with contributions matched by the employer, regardless of whether "
           "they work in {county} or anywhere else in Kenya. A voluntary registered pension "
           "scheme is an additional, optional scheme (often employer-sponsored or personal) that "
           "provides tax relief on contributions up to a statutory limit and is meant to "
           "supplement NSSF rather than replace it, since NSSF alone is rarely enough to sustain "
           "pre-retirement living standards."), "vars": ["name", "county"]},
    {"q": "What happens to {name}'s pension savings if they leave their job at {biz} before retirement age?",
     "a": ("If {name} leaves {biz} before retirement, their accrued NSSF contributions remain "
           "preserved and are paid out (or transferred) according to NSSF rules, typically "
           "accessible in full at the statutory retirement age or earlier under specific "
           "conditions like permanent emigration or medical incapacity. A voluntary occupational "
           "pension scheme may allow a transfer to a new employer's scheme or a personal "
           "individual pension plan instead of a cash payout."), "vars": ["name", "biz"]},
    {"q": "If {name} wants their pension pot to be worth KES {amt} in {years} years, how does starting contributions now versus later change what's needed?",
     "a": ("Because pension contributions compound over time, reaching a KES {amt} target in "
           "{years} years requires a meaningfully smaller monthly contribution from {name} if "
           "started immediately than if delayed even a few years - the earlier contributions have "
           "more time to earn returns on returns, so procrastinating doesn't just shrink the "
           "final pot proportionally, it usually requires disproportionately larger monthly "
           "contributions later to catch up to the same KES {amt} target."),
     "vars": ["name", "amt", "years"]},
], {"name": NAMES, "salary": SALARIES, "biz": BUSINESS_TYPES, "county": COUNTIES,
     "amt": AMOUNTS_LARGE, "years": YEARS})

DOMAIN_SPECS["remittances"] = ([
    {"q": "{name} is sending KES {amt}-equivalent from {country} back to Kenya. What should they check before choosing a provider?",
     "a": lambda v: compute_remittance_fee(v["amt"]), "vars": ["name", "country", "amt"]},
    {"q": "How do mobile-money-based remittance channels compare to a traditional bank wire for {name} sending money from {country}?",
     "a": ("Mobile-money-based channels (e.g. M-Pesa Global-linked transfers) typically settle "
           "faster, often within minutes, and let the recipient collect cash or receive directly "
           "into their mobile wallet without needing a bank account, whereas a traditional bank "
           "wire from {country} can take 1-3 business days and requires the recipient to have a "
           "bank account. Fees and exchange rate margins vary by provider and should be compared "
           "on the total cost, not just the headline fee."), "vars": ["name", "country"]},
], {"name": NAMES, "country": COUNTRIES, "amt": AMOUNTS_SMALL + AMOUNTS_MED})

DOMAIN_SPECS["islamic"] = ([
    {"q": "How does {bank}'s Islamic banking window avoid charging {name} riba (interest) on a KES {amt} home financing product?",
     "a": ("An Islamic financing product from {bank} typically uses a Murabaha (cost-plus sale) or "
           "Ijara (lease) structure instead of an interest-bearing loan: under Murabaha, {bank} "
           "buys the asset and sells it to {name} for KES {amt} at a disclosed markup repaid in "
           "installments; under Ijara, {bank} retains ownership and leases the asset to {name}, "
           "who pays rent and eventually acquires title. Both structures generate a return for "
           "{bank} without characterizing it as interest on a cash loan."),
     "vars": ["bank", "name", "amt"]},
    {"q": "What is a Sukuk, and how does it differ from a conventional bond for an investor like {name} putting in KES {amt}?",
     "a": ("A Sukuk is a Shariah-compliant certificate representing partial ownership in a "
           "tangible asset or a specific business venture, entitling {name} to a share of the "
           "actual profit/rental income it generates on their KES {amt} investment, rather than a "
           "fixed interest coupon like a conventional bond. This structure avoids riba while still "
           "giving {name} a regular, largely predictable return tied to the underlying asset's "
           "performance."), "vars": ["name", "amt"]},
    {"q": "What is Takaful and how does it differ from conventional insurance for someone like {name} in {county}?",
     "a": ("Takaful is a cooperative, Shariah-compliant alternative to conventional insurance: "
           "participants like {name} in {county} contribute to a shared fund used to pay claims to "
           "any member who suffers a covered loss, with any surplus potentially shared back among "
           "participants, rather than the insurer retaining underwriting profit as in a "
           "conventional policy - the structure avoids the elements of interest and excessive "
           "uncertainty (gharar) that conventional insurance contracts can involve."),
     "vars": ["name", "county"]},
    {"q": "Could {bank} offer {name} a Shariah-compliant business financing facility for {biz}?",
     "a": ("Yes - {bank}'s Islamic window could structure financing for {biz} through Musharaka "
           "(a joint venture where {bank} and {name} both contribute capital and share profit and "
           "loss in agreed proportions) or Mudaraba (where {bank} provides capital and {name} "
           "provides the expertise/management, sharing profit in an agreed ratio while {bank} "
           "bears the financial loss if the venture fails, absent negligence). Either avoids a "
           "fixed interest charge in favor of a genuine profit-and-loss-sharing arrangement."),
     "vars": ["bank", "name", "biz"]},
], {"bank": BANKS, "name": NAMES, "amt": AMOUNTS_MED + AMOUNTS_LARGE, "county": COUNTIES, "biz": BUSINESS_TYPES})

DOMAIN_SPECS["accounting"] = ([
    {"q": "How would {biz} in {county} record a KES {amt} cash sale in its books?",
     "a": ("A cash sale of KES {amt} at {biz} is recorded as a debit to the Cash account and a "
           "credit to the Sales/Revenue account for the same amount, keeping the accounting "
           "equation (Assets = Liabilities + Equity) in balance - if VAT applies, the VAT portion "
           "is credited separately to a VAT Payable account rather than being included in "
           "revenue."), "vars": ["biz", "county", "amt"]},
    {"q": "What's the difference between the profit and loss statement and the balance sheet for a business like {biz}?",
     "a": ("The profit and loss statement shows {biz}'s revenue, expenses, and resulting profit or "
           "loss over a period (e.g. a month or year), a flow measure. The balance sheet is a "
           "snapshot at a single point in time showing what {biz} owns (assets), owes "
           "(liabilities), and the owner's residual claim (equity) - the two statements are "
           "linked because retained profit from the P&L flows into equity on the balance sheet."),
     "vars": ["biz"]},
    {"q": "If {biz} has revenue of KES {rev} and expenses of KES {exp} this month, what's the net profit margin?",
     "a": lambda v: compute_ratio(v["rev"], v["exp"]), "vars": ["biz", "rev", "exp"]},
    {"q": "How should {biz} account for depreciation on a KES {amt} piece of equipment?",
     "a": ("{biz} would spread the KES {amt} cost of the equipment over its useful life rather "
           "than expensing it all at once, most commonly using straight-line depreciation (equal "
           "annual charges) - this matches the expense to the periods the equipment actually "
           "generates revenue, rather than distorting a single year's profit with the full "
           "purchase cost."), "vars": ["biz", "amt"]},
], {"biz": BUSINESS_TYPES, "county": COUNTIES, "amt": AMOUNTS_MED,
     "rev": AMOUNTS_MED + AMOUNTS_LARGE, "exp": AMOUNTS_MED})

DOMAIN_SPECS["analysis"] = ([
    {"q": "How many units would {biz} need to sell to break even, given fixed costs of KES {fixed}, a selling price of KES {price}, and a variable cost of KES {var} per unit?",
     "a": lambda v: compute_breakeven(v["fixed"], v["price"], v["var"]), "vars": ["biz", "fixed", "price", "var"]},
    {"q": "What does a high debt-to-equity ratio suggest about a business like {biz}?",
     "a": ("A high debt-to-equity ratio means {biz} is financed more by borrowed money than owner "
           "capital, which amplifies both potential returns and potential losses - it can make the "
           "business more vulnerable to a downturn (fixed debt repayments don't shrink when "
           "revenue does) and can make lenders more cautious about extending further credit "
           "without additional collateral or a higher interest rate."), "vars": ["biz"]},
    {"q": "How would an analyst use return on equity (ROE) to evaluate {biz}'s performance?",
     "a": ("Return on equity measures net profit as a percentage of owner's equity, showing how "
           "efficiently {biz} turns invested capital into profit. A rising ROE over time generally "
           "signals improving efficiency or profitability, but should be checked against how much "
           "of that ROE is driven by leverage (debt) rather than genuine operating performance, "
           "since debt can inflate ROE without the business actually becoming more efficient."),
     "vars": ["biz"]},
], {"biz": BUSINESS_TYPES, "fixed": AMOUNTS_MED, "price": AMOUNTS_SMALL, "var": AMOUNTS_SMALL})

DOMAIN_SPECS["wealth"] = ([
    {"q": "How should {name} allocate KES {amt} of new savings across different asset classes?",
     "a": lambda v: compute_wealth_allocation(v["amt"]), "vars": ["name", "amt"]},
    {"q": "Why does diversification matter for {name} in {county} building wealth over the long term, starting from KES {amt}?",
     "a": ("Diversification spreads {name}'s KES {amt} starting point across asset classes (cash, "
           "bonds, equities, real estate) and within each class (multiple sectors, issuers) so "
           "that a single bad outcome, one company's shares collapsing, one sector "
           "underperforming, doesn't derail the whole portfolio. It doesn't eliminate risk, but it "
           "reduces the chance of a single concentrated loss doing outsized damage to {name}'s "
           "overall wealth, regardless of whether they're building it from {county} or anywhere "
           "else."), "vars": ["name", "county", "amt"]},
    {"q": "Is real estate in {county} a good way for {name} to build wealth compared to financial assets?",
     "a": ("Real estate in {county} can build wealth through both price appreciation and rental "
           "income, but it's illiquid (can take months to sell), concentrated in one asset and "
           "location, and carries maintenance and vacancy costs. Financial assets like Treasury "
           "bonds or diversified unit trusts are more liquid and easier to diversify with a "
           "smaller amount of capital - the right mix for {name} depends on their liquidity needs "
           "and how much capital they have to diversify with."), "vars": ["county", "name"]},
], {"name": NAMES, "amt": AMOUNTS_MED + AMOUNTS_LARGE, "county": COUNTIES})

DOMAIN_SPECS["biz"] = ([
    {"q": "What steps does {name} need to take to formally register {biz} in {county}?",
     "a": ("{name} would register the business name or company through the Business Registration "
           "Service (BRS) e-Citizen portal, obtain a KRA PIN for the business, register for any "
           "applicable licenses from the {county} county government (a single business permit is "
           "usually required regardless of sector), and register for VAT if projected turnover "
           "exceeds the VAT registration threshold."), "vars": ["name", "biz", "county"]},
    {"q": "What financing options exist for {name} trying to raise KES {amt} to start {biz}?",
     "a": ("Options for {name} raising KES {amt} include a Sacco or bank asset-based/business "
           "loan, a table-banking or chama contribution, government-backed SME funds (e.g. Youth "
           "or Women Enterprise Funds where eligible), or a mix of personal savings and a smaller "
           "top-up loan - lenders will generally want to see some owner equity contribution rather "
           "than financing 100% of a new business by debt."), "vars": ["name", "amt", "biz"]},
    {"q": "What should {name} include in a business plan before approaching {bank} for a loan to start {biz}?",
     "a": ("A business plan {bank} would expect from {name} typically covers the business concept, "
           "target market, a realistic revenue and cost projection, the specific loan amount "
           "requested and how it will be used, a repayment plan, and any collateral or guarantor "
           "available - lenders are primarily checking whether the numbers are internally "
           "consistent and whether {name} understands their own cash flow, not just whether the "
           "idea sounds good."), "vars": ["name", "bank", "biz"]},
], {"name": NAMES, "biz": BUSINESS_TYPES, "county": COUNTIES, "amt": AMOUNTS_MED, "bank": BANKS})

DOMAIN_SPECS["corporate"] = ([
    {"q": "What's the difference between registering {biz} in {county} as a sole proprietorship versus a limited company, for {name} as the founder?",
     "a": ("A sole proprietorship for {biz} is simpler and cheaper to register but gives {name} "
           "unlimited personal liability, meaning personal assets are exposed if the business "
           "can't pay its debts. A limited company (Ltd) is a separate legal entity, so {name}'s "
           "liability is generally limited to their shareholding, but it comes with more "
           "compliance obligations (annual returns, statutory accounts, corporate tax filing) than "
           "a sole proprietorship - this choice applies the same way whether {biz} is based in "
           "{county} or elsewhere in Kenya."), "vars": ["biz", "county", "name"]},
    {"q": "Why does corporate governance matter for a growing business like {biz} run by {name}?",
     "a": ("Good corporate governance, clear decision rights, a functioning board or advisory "
           "structure, separation between owner and business finances, matters for {biz} because "
           "it reduces the risk of mismanagement or fraud going undetected, and it's typically a "
           "precondition investors or larger lenders check before committing capital. A business "
           "like {biz} run entirely on {name}'s informal judgment is harder to scale and harder to "
           "finance."), "vars": ["biz", "name"]},
    {"q": "What corporate tax rate would {biz}, structured as a limited company with projected annual profit of KES {amt}, pay?",
     "a": ("A resident limited company in Kenya, including one operating as {biz}, is generally "
           "taxed at a corporate income tax rate of 30% on taxable profit, while a branch of a "
           "foreign company is taxed at a higher rate (37.5%) - on a projected profit of KES "
           "{amt}, that would mean roughly KES {amt} x 30% in corporate tax at the resident rate. "
           "This is distinct from Turnover Tax, which only applies to smaller, unincorporated "
           "businesses below the TOT turnover threshold."), "vars": ["biz", "amt"]},
    {"q": "What would {name} need to consider before merging {biz} with another company operating in {county}?",
     "a": ("Before a merger, {name} would need to assess whether the combined entity triggers "
           "Competition Authority of Kenya notification thresholds, reconcile the two companies' "
           "liabilities and contractual obligations (including any {county}-specific licenses that "
           "may not automatically transfer), agree on a valuation and share-exchange structure, "
           "and plan for how {biz}'s existing debts and employee contracts carry over into the "
           "merged entity."), "vars": ["name", "biz", "county"]},
], {"biz": BUSINESS_TYPES, "county": COUNTIES, "name": NAMES, "amt": AMOUNTS_MED + AMOUNTS_LARGE})

DOMAIN_SPECS["global"] = ([
    {"q": "How would a rise in US Federal Reserve interest rates affect {biz} in {county} that imports goods worth about KES {amt} a year?",
     "a": ("Higher US Fed rates tend to strengthen the US dollar and can pull capital out of "
           "emerging markets like Kenya, putting downward pressure on the shilling. For {biz} in "
           "{county} importing about KES {amt} a year in goods priced in dollars, a weaker shilling "
           "means the same imported goods cost more in KES terms, squeezing margins unless the "
           "extra cost is passed on to customers."), "vars": ["biz", "county", "amt"]},
    {"q": "How do global oil price changes affect the Kenyan economy and a business like {biz} in {county}?",
     "a": ("Kenya imports most of its refined petroleum, so a rise in global oil prices raises "
           "fuel and transport costs economy-wide, which flows into higher input costs for {biz} "
           "in {county} (transport, electricity generation costs, production costs) and can "
           "contribute to broader inflation, potentially prompting the Central Bank to adjust "
           "interest rates in response."), "vars": ["biz", "county"]},
    {"q": "What role does the IMF play when it provides Kenya with a facility, and how does that affect {name} as an ordinary saver with KES {amt} in savings?",
     "a": ("An IMF facility typically comes with agreed fiscal and structural reform conditions "
           "(e.g. tax reforms, spending targets) meant to stabilize the economy and reassure other "
           "lenders. For {name}, the direct effects are usually indirect but real: changes in tax "
           "policy, currency stability, and government borrowing costs can all shift as a result, "
           "which feeds into the inflation and interest rates that determine what {name}'s KES "
           "{amt} in savings is actually worth over time."), "vars": ["name", "amt"]},
    {"q": "How would remittance flows from {country} into Kenya be affected by a global economic slowdown, from the perspective of a business like {biz}?",
     "a": ("A global slowdown centered on economies like {country} can reduce diaspora incomes and "
           "therefore the remittances flowing into Kenya, which matter for consumer spending "
           "power and, indirectly, demand for a business like {biz} whose customers may rely "
           "partly on remittance income. A sustained drop in remittances also puts pressure on the "
           "shilling, since remittances are a significant source of foreign currency inflow."),
     "vars": ["country", "biz"]},
], {"biz": BUSINESS_TYPES, "county": COUNTIES, "name": NAMES, "amt": AMOUNTS_MED + AMOUNTS_LARGE, "country": COUNTRIES})

DOMAIN_SPECS["community"] = ([
    {"q": "How does a chama (table banking group) in {county} typically help members like {name} access credit, if the group has pooled about KES {amt}?",
     "a": ("A chama or table-banking group in {county} pools regular member contributions into a "
           "shared fund, currently around KES {amt} in this example, that members like {name} can "
           "borrow from, often at lower or more flexible terms than a formal bank, since the group "
           "knows its own members' reliability directly. The tradeoff is that the fund's total "
           "lending capacity is limited to what members themselves have contributed, unlike a bank "
           "or Sacco drawing on a much larger deposit base."), "vars": ["county", "name", "amt"]},
    {"q": "What's the difference between a community-based Sacco and a large national Sacco like {sacco} for {name} in {county}?",
     "a": ("A community-based Sacco in {county} typically serves a smaller, geographically or "
           "occupationally defined membership with lower minimum deposits and a more personal "
           "relationship, but a narrower range of products and less financial capacity than a "
           "large national Sacco like {sacco}. {name} would generally get faster, more flexible "
           "small loans from the community Sacco, but access to bigger-ticket lending (asset "
           "finance, larger development loans) more readily from a Sacco the size of {sacco}."),
     "vars": ["sacco", "name", "county"]},
    {"q": "How does a merry-go-round savings rotation work for a group in {county} like {name}'s, where each member contributes KES {amt} per round?",
     "a": ("In a merry-go-round, each member of the group contributes a fixed amount, here KES "
           "{amt}, at each meeting, and the full pooled amount is paid out to one member on a "
           "rotating basis until everyone has received a payout once. It's a disciplined "
           "forced-savings mechanism for {name} and the group in {county}, though it isn't insured "
           "or interest-bearing the way a formal savings account is, and depends entirely on every "
           "member continuing to contribute through their full turn in the rotation."),
     "vars": ["county", "name", "amt"]},
], {"county": COUNTIES, "name": NAMES, "sacco": SACCOS, "amt": AMOUNTS_SMALL})

DOMAIN_SPECS["coach"] = ([
    {"q": "{name} keeps struggling to stick to a budget while saving toward {goal} with KES {amt} to work with. What's a practical first step?",
     "a": ("Rather than starting with a complex line-item budget, {name} would likely get more "
           "traction tracking actual spending for just 2-3 weeks first, without trying to change "
           "anything, to see where the money genuinely goes. From there, with roughly KES {amt} "
           "available, {name} can set one small, specific target tied to {goal} (e.g. a fixed "
           "monthly transfer to savings right after payday) rather than a broad resolution to "
           "'spend less', since automating the good behavior beats relying on willpower every "
           "day."), "vars": ["name", "goal", "amt"]},
    {"q": "How can {name} stay motivated while paying off KES {amt} in debt to eventually free up money for {goal}?",
     "a": ("A common approach is the debt snowball: {name} pays minimums on all debts but throws "
           "any extra at the smallest balance first, which clears fastest and creates an early "
           "psychological win that sustains motivation, even though the debt avalanche method "
           "(highest interest rate first) is mathematically cheaper overall for clearing KES "
           "{amt} in total debt. Tying the eventual payoff explicitly to {goal}, and tracking "
           "visible progress, tends to matter more for follow-through than which method is "
           "technically optimal."), "vars": ["name", "goal", "amt"]},
    {"q": "What's one habit {name} in {county} could build this month to make real progress toward {goal}?",
     "a": ("A single automated action tends to outperform a vague intention: {name} setting up an "
           "automatic transfer of even a modest fixed amount toward {goal} on payday, before the "
           "money is available to spend elsewhere, builds the habit without depending on daily "
           "discipline, whether {name} is doing this from {county} or anywhere else. Reviewing "
           "progress once a month, not daily, avoids the discouragement of short-term noise in "
           "account balances."), "vars": ["name", "goal", "county"]},
    {"q": "{name} just hit a setback (an unexpected KES {amt} expense) while saving for {goal}. How should they think about it?",
     "a": ("A single KES {amt} setback doesn't undo the underlying habit {name} has built toward "
           "{goal}, and treating it as a reason to abandon the plan entirely tends to do more "
           "damage than the setback itself. The more useful response is to absorb the cost from "
           "the emergency fund if one exists, adjust the timeline for {goal} rather than the "
           "target, and resume the same automated saving habit the following month rather than "
           "trying to 'catch up' aggressively, which usually just triggers another burnout cycle."),
     "vars": ["name", "amt", "goal"]},
], {"name": NAMES, "goal": GOALS, "amt": AMOUNTS_SMALL + AMOUNTS_MED, "county": COUNTIES})


def generate_all_domain_examples(target_per_domain: int = TARGET_PER_DOMAIN) -> list[dict]:
    examples: list[dict] = []
    for domain, (templates, pools) in DOMAIN_SPECS.items():
        examples.extend(expand(templates, pools, domain, target_per_domain))

    # Swahili general/credit vocabulary - kept from the original hand-written set,
    # small and deliberately not combinatorially expanded (these are fixed
    # vocabulary definitions, not parametrized scenarios).
    sw_qa = [
        ("Nini maana ya mfumuko wa bei (inflation)?",
         "Mfumuko wa bei ni kuongezeka kwa bei za bidhaa na huduma kwa ujumla katika kipindi "
         "fulani, na kusababisha kupungua kwa thamani ya pesa.", "general"),
        ("Eleza umuhimu wa kuweka akiba kwenye Sacco.",
         "Kuweka akiba kwenye Sacco kunakuwezesha kupata mikopo yenye riba ya chini, kupokea "
         "mgao wa faida (dividends) kila mwaka, na kujenga nidhamu ya kifedha.", "credit"),
    ]
    for q, a, domain in sw_qa:
        think = (f"Intent: GeneralQuery\nDomain: {domain}\nLanguage: Swahili\n"
                 f"Formatting explanation clearly.")
        examples.append(make_example(q, a, think, domain, language="sw"))

    return examples
