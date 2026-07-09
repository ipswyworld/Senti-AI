# intelligence/domain_intelligence/markets/knowledge_base.py
# Superpacks — markets domain (general market structure concepts, distinct
# from stocks/crypto/commodities/derivatives' asset-class-specific content).

KNOWLEDGE_BASE = {
    "market_regime_concepts": {
        "name": "Market Regime Concepts",
        "regulatory_basis": "General quantitative finance practice, not statute",
        "authority": "General market practice",
        "description": (
            "Trending, ranging, and high-volatility regimes call for structurally different "
            "strategies — a mean-reversion strategy that performs well in a ranging regime "
            "typically underperforms badly once a trend regime begins, and vice versa for "
            "trend-following strategies."
        ),
        "common_edge_cases": [
            "Regime shifts are usually only confirmed in hindsight — a strategy relying on real-time regime detection carries genuine lag/false-positive risk, a caveat that should accompany any regime-aware recommendation.",
        ],
    },
    "backtesting_pitfalls": {
        "name": "Common Backtesting Pitfalls",
        "regulatory_basis": "General quantitative finance practice",
        "authority": "General market practice",
        "description": (
            "Survivorship bias (only testing against currently-listed instruments, missing "
            "delisted/failed ones), look-ahead bias (using information not actually available "
            "at the simulated decision point), and unrealistic cost assumptions (ignoring "
            "slippage/spread) are the three most common ways a backtest overstates real "
            "performance."
        ),
        "common_edge_cases": [
            "A backtest that looks too good (unusually smooth equity curve, minimal drawdowns) is a signal to check for these biases before trusting the result, not a reason for confidence.",
        ],
    },
    "liquidity_and_market_impact": {
        "name": "Liquidity and Market Impact",
        "regulatory_basis": "General market microstructure concept",
        "authority": "General market practice",
        "description": (
            "A strategy that looks profitable at small size can become unprofitable at real "
            "trading size once market impact (the price movement caused by the trade itself) "
            "is accounted for — backtested returns computed at zero size systematically "
            "overstate what's actually achievable."
        ),
        "common_edge_cases": [
            "Market impact is proportionally worse for less liquid instruments — a strategy validated on a liquid large-cap can fail entirely when applied to a thinly-traded small-cap at the same trade size.",
        ],
    },
}


def list_topics() -> list[str]:
    return list(KNOWLEDGE_BASE.keys())
