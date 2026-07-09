# intelligence/domain_intelligence/wealth/knowledge_base.py
# Superpacks — wealth domain, backing the WealthQuery intent.

KNOWLEDGE_BASE = {
    "estate_and_succession_planning": {
        "name": "Estate and Succession Planning Basics",
        "regulatory_basis": "Law of Succession Act (Cap 160)",
        "authority": "Kenyan courts / general legal practice",
        "description": (
            "Testate (with a valid will) vs. intestate (without one) succession follow "
            "materially different distribution rules — intestate distribution follows a "
            "statutory formula that may not match what the deceased would have wanted, making "
            "the absence of a will itself a significant planning risk, not a neutral default."
        ),
        "common_edge_cases": [
            "Polygamous marriages (recognized under Kenyan customary/Islamic law in certain contexts) have distinct statutory succession provisions that a generic 'spouse and children' assumption doesn't capture correctly.",
        ],
    },
    "trust_structures": {
        "name": "Trust Structures for Wealth Preservation",
        "regulatory_basis": "Trustee Act (Cap 167), Trusts of Land Act",
        "authority": "General trust/estate law practice",
        "description": (
            "A trust separates legal ownership (held by the trustee) from beneficial ownership "
            "(held by the beneficiary) — used for succession planning, protecting assets for "
            "minors/dependents, or philanthropic giving, with real setup/administration cost "
            "that should be weighed against the specific benefit sought."
        ),
        "common_edge_cases": [
            "A poorly drafted or under-funded trust can fail to achieve its intended protection — the legal structure alone doesn't substitute for proper administration and adequate funding.",
        ],
    },
    "high_net_worth_tax_considerations": {
        "name": "High-Net-Worth Tax Considerations",
        "regulatory_basis": "Income Tax Act, Capital Gains Tax provisions",
        "authority": "Kenya Revenue Authority (KRA)",
        "description": (
            "Capital Gains Tax on the disposal of property/shares, and the tax treatment of "
            "investment income (dividends, interest) at source vs. on final assessment, are "
            "the areas where high-net-worth individuals most commonly need advisory attention "
            "beyond standard PAYE."
        ),
        "common_edge_cases": [
            "Certain transfers (e.g. between spouses, or on death for succession purposes) can have specific CGT exemptions or deferrals that a blanket 'all disposals are taxable' assumption misses.",
        ],
    },
}


def list_topics() -> list[str]:
    return list(KNOWLEDGE_BASE.keys())
