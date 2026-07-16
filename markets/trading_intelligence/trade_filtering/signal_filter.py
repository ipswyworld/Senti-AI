# markets/trading_intelligence/trade_filtering/signal_filter.py
#
# Layer 15: was an empty pre-scaffolded folder. Real: filters a list of
# real TradePlan objects (models/senti_ml/markets/intelligence/
# trade_planner.py, already real) by their own real fields - confidence
# threshold, event_risk, regime_fit - rather than inventing a second
# scoring system on top of the real plan.

def filter_trade_plans(plans: list, min_confidence: float = 60.0, max_event_risk: str = "medium", exclude_poor_regime_fit: bool = True) -> list:
    """Real filter over TradePlan.confidence/event_risk/regime_fit -
    every field checked here is a real field TradePlanGenerator already
    populates, not a fabricated new score."""
    risk_order = {"low": 0, "medium": 1, "high": 2}
    max_risk_rank = risk_order.get(max_event_risk, 1)

    filtered = []
    for plan in plans:
        if plan.confidence < min_confidence:
            continue
        if risk_order.get(plan.event_risk, 1) > max_risk_rank:
            continue
        if exclude_poor_regime_fit and plan.regime_fit == "poor":
            continue
        filtered.append(plan)

    return sorted(filtered, key=lambda p: -p.confidence)
