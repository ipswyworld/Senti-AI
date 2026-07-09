# intelligence/domain_intelligence/hospitality/knowledge_base.py
# Superpacks — hospitality domain, backing the restaurant POS vertical
# referenced in this project's existing integrations.

KNOWLEDGE_BASE = {
    "hospitality_tax_obligations": {
        "name": "Hospitality-Specific Tax Obligations",
        "regulatory_basis": "Value Added Tax Act, Tourism Fund Act",
        "authority": "Kenya Revenue Authority (KRA) / Tourism Fund",
        "description": (
            "Standard VAT applies to most hospitality services, alongside sector-specific "
            "levies (e.g. the Tourism Levy on certain establishments) that don't apply to "
            "general retail/service businesses — a restaurant/hotel P&L needs to account for "
            "these sector-specific line items distinctly from standard VAT."
        ),
        "common_edge_cases": [
            "Service charges added to a bill (sometimes distributed to staff) have different VAT treatment than the underlying food/beverage sale — conflating the two in a POS system's tax logic can produce incorrect VAT filings.",
        ],
    },
    "restaurant_cost_control": {
        "name": "Restaurant Cost Control (Food Cost Percentage)",
        "regulatory_basis": "General hospitality management practice",
        "authority": "General practice",
        "description": (
            "Food cost percentage (cost of ingredients used ÷ revenue from food sales) is the "
            "core restaurant cost-control metric — a rising food cost percentage without a "
            "corresponding menu-price or portion-size change is one of the clearest early "
            "indicators of either waste, theft, or supplier price increases not yet passed "
            "through to menu pricing."
        ),
        "common_edge_cases": [
            "A high food cost percentage isn't automatically bad — a premium positioning strategy can intentionally run a higher food cost percentage offset by higher menu prices; the metric needs interpretation against the business's actual positioning.",
        ],
    },
    "pos_cash_handling_controls": {
        "name": "POS Cash Handling Controls",
        "regulatory_basis": "General internal controls practice",
        "authority": "General practice",
        "description": (
            "Shift-based cash drawer reconciliation, voided-transaction review, and "
            "discount-authorization limits are standard hospitality POS controls — voided "
            "transactions in particular are a well-known vector for staff theft (ringing up a "
            "sale, collecting cash, then voiding the transaction to hide it) and deserve "
            "specific management review, not just aggregate sales reporting."
        ),
        "common_edge_cases": [
            "A specific staff member or shift with a consistently elevated void rate relative to peers is a strong investigative signal — audit.duplicate_detect and audit.journal_risk-style anomaly detection principles apply here just as they do to journal entries.",
        ],
    },
}


def list_topics() -> list[str]:
    return list(KNOWLEDGE_BASE.keys())
