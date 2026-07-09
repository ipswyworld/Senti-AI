# intelligence/domain_intelligence/finance/knowledge_base.py
# Superpacks — general finance domain (broader corporate finance concepts,
# distinct from the specialized taxation/banking/lending/treasury domains).

KNOWLEDGE_BASE = {
    "financial_statement_relationships": {
        "name": "How the Three Financial Statements Connect",
        "regulatory_basis": "IFRS presentation requirements",
        "authority": "ICPAK / IFRS",
        "description": (
            "Net income from the income statement flows into retained earnings on the balance "
            "sheet; the balance sheet's cash balance must tie to the cash flow statement's "
            "ending cash — the three statements are one integrated system, not three "
            "independent reports, and gen.excel_financial_model's output should preserve these "
            "ties, not just present three disconnected tables."
        ),
        "common_edge_cases": [
            "A model where the balance sheet doesn't balance (assets ≠ liabilities + equity) after all three statements are built has a real structural error somewhere in the linkages, not just a rounding difference to shrug off.",
        ],
    },
    "capital_structure_basics": {
        "name": "Capital Structure Basics (Debt vs. Equity)",
        "regulatory_basis": "General corporate finance practice",
        "authority": "General practice",
        "description": (
            "Debt is cheaper (interest is tax-deductible, no ownership dilution) but adds "
            "fixed repayment obligations and default risk; equity has no repayment obligation "
            "but dilutes ownership and is generally more expensive — the right mix depends on "
            "cash flow stability and growth stage, not a universal 'ideal ratio.'"
        ),
        "common_edge_cases": [
            "A business with volatile/seasonal cash flows taking on debt levels appropriate for a stable-cash-flow business is a classic capital-structure mismatch that increases default risk beyond what the debt ratio alone suggests.",
        ],
    },
    "financial_ratio_interpretation": {
        "name": "Financial Ratio Interpretation Context",
        "regulatory_basis": "General financial analysis practice",
        "authority": "General practice",
        "description": (
            "Every financial ratio needs a comparison point (industry benchmark, historical "
            "trend, or a specific target) to be meaningful — a ratio in isolation (e.g. 'debt-"
            "to-equity is 1.5') carries no inherent judgment of good/bad without that context."
        ),
        "common_edge_cases": [
            "Comparing a ratio across companies in genuinely different industries (e.g. debt-to-equity for a capital-intensive manufacturer vs. an asset-light services firm) without adjusting for industry norms produces a misleading comparison.",
        ],
    },
}


def list_topics() -> list[str]:
    return list(KNOWLEDGE_BASE.keys())
