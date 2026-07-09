# intelligence/domain_intelligence/stocks/knowledge_base.py
# Superpacks — stocks domain, backing markets ingestion (NSE/global equities).

KNOWLEDGE_BASE = {
    "nse_listing_and_trading": {
        "name": "Nairobi Securities Exchange (NSE) Structure",
        "regulatory_basis": "Capital Markets Act, NSE listing rules",
        "authority": "Capital Markets Authority (CMA) / Nairobi Securities Exchange (NSE)",
        "description": (
            "The NSE operates Main Investment Market Segment (MIMS) and Growth Enterprise "
            "Market Segment (GEMS) with different listing requirements (minimum capital, "
            "track record, disclosure) — a GEMS-listed company generally has a lighter "
            "compliance burden but correspondingly less liquidity/investor confidence than a "
            "MIMS listing."
        ),
        "common_edge_cases": [
            "Trading suspensions on the NSE (for a company under investigation or in financial distress) can last extended periods — a stale 'last traded price' from before a suspension is not a current valuation.",
        ],
    },
    "corporate_actions": {
        "name": "Corporate Actions and Price Adjustment",
        "regulatory_basis": "NSE/CMA disclosure requirements",
        "authority": "Capital Markets Authority (CMA) / NSE",
        "description": (
            "Stock splits, bonus issues, rights issues, and dividend payments all require "
            "historical price series to be adjusted for comparability — an unadjusted series "
            "will show a misleading 'crash' on a split ex-date that isn't a real value change."
        ),
        "common_edge_cases": [
            "Rights issues in particular are easy to mishandle in backtesting — the theoretical ex-rights price adjustment differs from a simple split adjustment.",
        ],
    },
    "market_capitalization_tiers": {
        "name": "Market Capitalization Tiers and Liquidity",
        "regulatory_basis": "General market practice, not statute",
        "authority": "General market practice",
        "description": (
            "Large-cap NSE stocks (Safaricom, EABL, KCB, Equity) have materially different "
            "liquidity/volatility characteristics than small-cap/GEMS names — the same "
            "technical-analysis approach doesn't transfer cleanly between tiers given how thin "
            "small-cap trading volume actually is."
        ),
        "common_edge_cases": [
            "A single large trade in a thinly-traded small-cap stock can move the price dramatically without reflecting any change in fundamental value — volume context matters before reading a price move as informative.",
        ],
    },
}


def list_topics() -> list[str]:
    return list(KNOWLEDGE_BASE.keys())
