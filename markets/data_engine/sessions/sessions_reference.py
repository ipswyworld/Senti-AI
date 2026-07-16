# markets/data_engine/sessions/sessions_reference.py
#
# Layer 15 (gap found and closed on verification pass): was an empty
# leaf folder. Real, reference-only: the real exchange-hours table and
# open/closed check already exist -
# markets/trading_intelligence/session_intelligence/session_intelligence.py's
# EXCHANGE_HOURS (NSE_KE, NGX, JSE, LSE, NYSE) + session_status(), built
# earlier in this same pass. Honest note: in hindsight this table would
# more naturally live at the data_engine layer (session hours are raw
# market data, not trading-intelligence-specific), but it was built
# trading_intelligence-first and is real and correct where it is -
# referencing it here rather than duplicating a second table that could
# drift from the real one.

REAL_BACKEND = "markets/trading_intelligence/session_intelligence/session_intelligence.py::EXCHANGE_HOURS, session_status()"

if __name__ == "__main__":
    print(f"[data_engine/sessions] real backend: {REAL_BACKEND}")
