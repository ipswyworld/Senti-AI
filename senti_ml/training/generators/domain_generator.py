"""
Domain Q&A Example Generator
Generates domain-specific financial knowledge pairs for SFT.
"""
import random
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).parent.parent))
from system_prompt import SYSTEM_PROMPT

random.seed(42)

DOMAIN_TOPICS = {
    "tax": [
        ("What is Turnover Tax (TOT) in Kenya?",
         "Turnover Tax (TOT) is a tax charged on the gross sales of businesses whose turnover does not exceed KES 25 million per year. The rate is currently 3%."),
        ("Explain withholding tax requirements for Kenyan service providers.",
         "Withholding tax is an advance tax deducted at source by a withholding agent when making payments for services. The withholding rate for local professional services is generally 5% or 3% depending on registration status.")
    ],
    "credit": [
        ("What is a credit score and why is it important?",
         "A credit score is a numerical representation of a borrower's creditworthiness. It is used by lenders to assess risk and determine interest rates."),
        ("How does a Sacco loan compare to a commercial bank loan in Kenya?",
         "Sacco loans generally offer lower interest rates (often 12% per annum on reducing balance) compared to banks, but require guarantors and deposits as collateral.")
    ],
    "risk": [
        ("Explain the concept of risk management in microfinance.",
         "Risk management in microfinance involves identifying, measuring, and controlling risks (credit, operational, market) faced by microfinance institutions to protect depositor funds."),
        ("What is liquidity risk in banking?",
         "Liquidity risk is the risk that a financial institution will be unable to meet its short-term financial obligations when they fall due without incurring unacceptable losses.")
    ],
    "law": [
        ("What does the Finance Act 2023 say about digital assets?",
         "The Finance Act 2023 introduced a Digital Asset Tax (DAT) of 3% on income derived from the transfer or exchange of digital assets in Kenya."),
        ("What are CBK's regulations on Digital Credit Providers?",
         "The CBK Digital Credit Providers Regulations 2022 require all digital lenders to be licensed by the Central Bank of Kenya and prohibit unethical debt collection practices.")
    ],
    "markets": [
        ("How does a treasury bond auction work in Kenya?",
         "Treasury bond auctions are conducted by the Central Bank of Kenya. Investors submit bids indicating the amount they want to invest and the yield they require. CBK accepts bids starting from the lowest yield up to the target funding amount."),
        ("What is the difference between treasury bills and treasury bonds?",
         "Treasury bills are short-term government debt instruments maturing in 91, 182, or 364 days. Treasury bonds are long-term instruments with maturities exceeding one year.")
    ],
    "planning": [
        ("How do I plan for my retirement in Kenya?",
         "Retirement planning involves contributing to registered pension schemes, investing in treasury bonds, building emergency funds, and managing debt early in life."),
        ("What is the role of an emergency fund in personal finance?",
         "An emergency fund provides a financial buffer (ideally 3-6 months of expenses) to cover unexpected events like job loss or medical emergencies without going into debt.")
    ]
}

def make_example(question: str, answer: str, think: str, domain: str) -> dict:
    return {
        "messages": [
            {"role": "system",    "content": SYSTEM_PROMPT},
            {"role": "user",      "content": question},
            {"role": "assistant", "content": f"<think>\n{think}\n</think>\n\n{answer}"},
        ],
        "language": "en",
        "domain":   domain,
        "source":   "synthetic_domain",
        "verified": True,
    }

def generate_all_domain_examples() -> list[dict]:
    examples = []

    for domain, qa_list in DOMAIN_TOPICS.items():
        for q, a in qa_list:
            think = (
                f"Intent: GeneralQuery\n"
                f"Domain: {domain}\n"
                f"Knowledge source: Standard financial definitions and KRA/CBK guidelines.\n"
                f"Formatting response logically."
            )
            examples.append(make_example(q, a, think, domain))

    # Add general Swahili financial vocabulary Q&A
    sw_qa = [
        ("Nini maana ya mfumuko wa bei (inflation)?",
         "Mfumuko wa bei ni kuongezeka kwa bei za bidhaa na huduma kwa ujumla katika kipindi fulani, na kusababisha kupungua kwa thamani ya pesa.",
         "general"),
        ("Eleza umuhimu wa kuweka akiba kwenye Sacco.",
         "Kuweka akiba kwenye Sacco kunakuwezesha kupata mikopo yenye riba ya chini, kupokea mgao wa faida (dividends) kila mwaka, na kujenga nidhamu ya kifedha.",
         "credit")
    ]
    for q, a, domain in sw_qa:
        think = (
            f"Intent: GeneralQuery\n"
            f"Domain: {domain}\n"
            f"Language: Swahili\n"
            f"Formatting explanation clearly."
        )
        examples.append({
            "messages": [
                {"role": "system",    "content": SYSTEM_PROMPT},
                {"role": "user",      "content": q},
                {"role": "assistant", "content": f"<think>\n{think}\n</think>\n\n{a}"},
            ],
            "language": "sw",
            "domain":   domain,
            "source":   "synthetic_domain",
            "verified": True,
        })

    return examples
