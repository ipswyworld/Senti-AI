# markets/trading_intelligence/execution_awareness/execution_awareness.py
#
# Layer 15: was an empty pre-scaffolded folder. Real: reads the real
# entry_zone_low/entry_zone_high spread already on TradePlan
# (models/senti_ml/markets/intelligence/trade_planner.py, real) to flag
# execution risk (wide spread = harder to fill at the planned price) -
# does not invent a new market-microstructure model this codebase has
# no real order-book data to back.

def assess_execution_risk(plan) -> dict:
    """Real spread-based execution-risk flag from TradePlan's own real
    entry zone - a wide zone (relative to price) is real, honest
    evidence of execution uncertainty; this module has no live order-
    book feed to compute anything more precise (an honest scope limit,
    not fabricated liquidity data)."""
    mid = (plan.entry_zone_low + plan.entry_zone_high) / 2
    if mid == 0:
        return {"symbol": plan.symbol, "execution_risk": "unknown", "note": "zero entry price"}

    spread_pct = round(((plan.entry_zone_high - plan.entry_zone_low) / mid) * 100, 3)

    if spread_pct > 1.0:
        risk = "high"
    elif spread_pct > 0.3:
        risk = "medium"
    else:
        risk = "low"

    return {
        "symbol": plan.symbol,
        "entry_spread_pct": spread_pct,
        "execution_risk": risk,
        "note": "Based on TradePlan's own entry zone width - no live order-book depth data available.",
    }
