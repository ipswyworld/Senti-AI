# intelligence/domain_intelligence/derivatives/knowledge_base.py
# Superpacks — derivatives domain.

KNOWLEDGE_BASE = {
    "derivative_instrument_types": {
        "name": "Core Derivative Instrument Types",
        "regulatory_basis": "Capital Markets Act (derivatives market rules), general practice",
        "authority": "Capital Markets Authority (CMA)",
        "description": (
            "Futures (standardized, exchange-traded, daily-marked obligations), forwards "
            "(customized OTC agreements), options (a right, not an obligation), and swaps "
            "(exchanging cash flow streams) are the four base instrument types every more "
            "complex structured product is built from."
        ),
        "common_edge_cases": [
            "A forward and a future can have near-identical economic exposure but very different counterparty-risk and liquidity profiles — treating them as interchangeable for risk purposes is a common analytical error.",
        ],
    },
    "margin_and_leverage": {
        "name": "Margin and Leverage Mechanics",
        "regulatory_basis": "CMA derivatives trading rules, exchange-specific margin schedules",
        "authority": "Capital Markets Authority (CMA) / exchange rules",
        "description": (
            "Initial margin (posted to open a position) and maintenance margin (the minimum "
            "that must be maintained, triggering a margin call if breached) create leverage — "
            "a small price move against a highly-leveraged position can produce losses "
            "exceeding the original margin posted."
        ),
        "common_edge_cases": [
            "A margin call not met in time typically triggers forced liquidation at whatever price is available, which can be materially worse than the price at the moment the call was issued during fast-moving markets.",
        ],
    },
    "hedging_vs_speculation": {
        "name": "Hedging vs. Speculative Use of Derivatives",
        "regulatory_basis": "General accounting/risk-management distinction (IFRS 9 hedge accounting)",
        "authority": "General practice / IFRS 9",
        "description": (
            "The same instrument (e.g. a currency forward) can be a hedge (offsetting an "
            "existing exposure, like an importer locking in a rate for a known future payable) "
            "or pure speculation (taking on a new, unhedged directional bet) — the accounting "
            "treatment (hedge accounting vs. mark-to-market speculation) differs materially "
            "between the two even for an identical contract."
        ),
        "common_edge_cases": [
            "Hedge accounting under IFRS 9 requires formal documentation of the hedge relationship at inception — a hedge that's economically real but undocumented doesn't qualify for hedge accounting treatment regardless of intent.",
        ],
    },
}


def list_topics() -> list[str]:
    return list(KNOWLEDGE_BASE.keys())
