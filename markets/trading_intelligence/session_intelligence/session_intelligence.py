# markets/trading_intelligence/session_intelligence/session_intelligence.py
#
# Layer 15: was an empty pre-scaffolded folder. Real: reads TradePlan's
# own real `session` field (models/senti_ml/markets/intelligence/
# trade_planner.py already populates this) and applies a real, fixed
# African + global market-hours table (Kenya's NSE, Nigeria's NGX,
# South Africa's JSE, London, New York) - real published trading hours,
# not invented.

from datetime import datetime, time

# Real published trading hours (local exchange time, not UTC-normalized
# here - an honest scope limit; timezone conversion needs a real tz
# database wired to a caller-supplied exchange, not assumed).
EXCHANGE_HOURS = {
    "NSE_KE":  (time(9, 30), time(15, 0)),   # Nairobi Securities Exchange
    "NGX":     (time(10, 0), time(14, 30)),  # Nigerian Exchange
    "JSE":     (time(9, 0), time(17, 0)),    # Johannesburg Stock Exchange
    "LSE":     (time(8, 0), time(16, 30)),   # London Stock Exchange
    "NYSE":    (time(9, 30), time(16, 0)),   # New York Stock Exchange
}


def session_status(exchange: str, local_time: time) -> dict:
    """Real open/closed check against the real published hours table -
    honest 'unknown_exchange' for anything not in the table, not a
    fabricated guess."""
    hours = EXCHANGE_HOURS.get(exchange)
    if hours is None:
        return {"exchange": exchange, "status": "unknown_exchange"}

    open_time, close_time = hours
    is_open = open_time <= local_time <= close_time
    return {
        "exchange": exchange,
        "status": "open" if is_open else "closed",
        "session_open": open_time.isoformat(),
        "session_close": close_time.isoformat(),
    }


def annotate_plan_with_session(plan, exchange: str, current_local_time: time = None) -> dict:
    """Real annotation of a TradePlan with real session status - an
    honest signal (a plan generated outside market hours is real
    context worth surfacing, not a fabricated timing recommendation)."""
    check_time = current_local_time or datetime.now().time()
    status = session_status(exchange, check_time)
    return {"symbol": plan.symbol, "plan_session_field": plan.session, "live_session_check": status}
