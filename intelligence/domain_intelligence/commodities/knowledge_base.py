# intelligence/domain_intelligence/commodities/knowledge_base.py
# Superpacks — commodities domain.

KNOWLEDGE_BASE = {
    "kenya_commodity_exchange": {
        "name": "Commodity Exchange Infrastructure in Kenya",
        "regulatory_basis": "Warehouse Receipt System Act 2019, Nairobi Coffee Exchange rules",
        "authority": "Kenya Agricultural Commodity Exchange (KACE) / Nairobi Coffee Exchange",
        "description": (
            "The Warehouse Receipt System allows a farmer to deposit produce at a licensed "
            "warehouse and receive a tradeable receipt usable as loan collateral, while the "
            "Nairobi Coffee Exchange runs a formal weekly coffee auction — Kenya's commodity "
            "market infrastructure is considerably more fragmented than its equity market."
        ),
        "common_edge_cases": [
            "A warehouse receipt is only as reliable as the issuing warehouse's licensing/bonding status — an unlicensed or under-bonded warehouse's receipts carry real counterparty risk not obvious from the receipt document itself.",
        ],
    },
    "commodity_price_drivers": {
        "name": "Commodity Price Driver Categories",
        "regulatory_basis": "General commodity-market practice",
        "authority": "General market practice",
        "description": (
            "Weather/harvest conditions, global supply-demand balances, currency movements "
            "(most commodities are USD-denominated globally), and storage/transport cost "
            "shifts are the dominant price drivers — distinct from equity markets where "
            "company-specific news dominates."
        ),
        "common_edge_cases": [
            "A local Kenyan commodity (e.g. maize) price can diverge sharply from the equivalent global benchmark due to local weather/logistics factors that don't affect the global price at all — a global price feed alone is insufficient for local commodity analysis.",
        ],
    },
    "agricultural_commodity_seasonality": {
        "name": "Agricultural Commodity Seasonality",
        "regulatory_basis": "General agricultural economics",
        "authority": "General market practice",
        "description": (
            "Harvest-season price troughs and pre-harvest price peaks are structural, "
            "recurring patterns for agricultural commodities that don't apply to non-seasonal "
            "commodities (e.g. metals) — a naive year-over-year comparison of prices at "
            "different points in the season is misleading without seasonal adjustment."
        ),
        "common_edge_cases": [
            "A genuinely unusual price spike can be masked by normal seasonal variation if the seasonal baseline itself is stale or wrong — seasonality models need periodic recalibration against recent years, not a fixed historical average.",
        ],
    },
}


def list_topics() -> list[str]:
    return list(KNOWLEDGE_BASE.keys())
