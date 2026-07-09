# intelligence/domain_intelligence/retail/knowledge_base.py
# Superpacks — retail domain.

KNOWLEDGE_BASE = {
    "retail_margin_structure": {
        "name": "Retail Margin Structure (Gross vs. Net Margin)",
        "regulatory_basis": "General retail/accounting practice",
        "authority": "General practice",
        "description": (
            "Gross margin (revenue minus cost of goods sold) measures merchandising "
            "performance in isolation; net margin subtracts all operating costs (rent, staff, "
            "utilities) on top — a healthy gross margin with a weak net margin points to an "
            "operating-cost problem, not a pricing/sourcing problem, and the two shouldn't be "
            "conflated when diagnosing a profitability issue."
        ),
        "common_edge_cases": [
            "Comparing gross margin percentages across product categories with fundamentally different margin structures (e.g. groceries vs. electronics) as if they should be similar is a common retail analysis error.",
        ],
    },
    "inventory_turnover_retail": {
        "name": "Inventory Turnover in Retail",
        "regulatory_basis": "General retail practice",
        "authority": "General practice",
        "description": (
            "Inventory turnover (cost of goods sold ÷ average inventory) measures how quickly "
            "stock sells through — too low indicates overstocking/slow-moving inventory tying "
            "up capital, too high can indicate stockouts and lost sales; the 'right' turnover "
            "rate is category-specific (fast-moving perishables vs. durable goods have very "
            "different natural turnover rates)."
        ),
        "common_edge_cases": [
            "A retailer chasing an aggressively high turnover target across all categories can end up understocked on slower-moving but still-profitable items, trading away real margin for an inventory-efficiency metric that doesn't actually serve the business's profitability goal.",
        ],
    },
    "retail_pos_reconciliation": {
        "name": "Retail POS Daily Reconciliation",
        "regulatory_basis": "General retail internal controls practice",
        "authority": "General practice",
        "description": (
            "Daily reconciliation of POS-recorded sales against actual cash/mobile-money "
            "received, and periodic physical stock counts against system-recorded inventory "
            "levels, are the two core retail reconciliation controls — gaps in either are the "
            "earliest detectable signal of shrinkage (see inventory/ domain) or cash handling "
            "issues."
        ),
        "common_edge_cases": [
            "A retailer accepting multiple payment methods (cash, M-Pesa, card) needs reconciliation performed separately per payment method, not just against a single blended total — a shortfall in one method can be masked by a surplus in another when reconciled only in aggregate.",
        ],
    },
}


def list_topics() -> list[str]:
    return list(KNOWLEDGE_BASE.keys())
