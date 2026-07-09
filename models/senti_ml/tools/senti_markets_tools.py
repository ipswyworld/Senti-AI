# senti_ml/tools/senti_markets_tools.py
# Tool definitions for Senti AI to call Senti Markets
# These integrate with the existing Tool Intelligence Layer

SENTI_MARKETS_TOOLS = [
    {
        "name":        "senti_markets_analyze",
        "description": "Comprehensive market analysis for any symbol: technical indicators, regime detection, news sentiment, and optional trade plan generation. Use for any market intelligence request.",
        "parameters": {
            "symbol":    {"type":"string", "description":"Ticker symbol (AAPL, EURUSD, BTC-USD, ^GSPC, GC=F)"},
            "timeframe": {"type":"string", "enum":["1m","5m","15m","30m","1h","4h","1d","1w"], "default":"1d"},
            "include":   {"type":"array",  "items":{"type":"string"}, "description":"What to include: technical, regime, news, trade_plan"},
            "direction": {"type":"string", "enum":["long","short"],    "description":"If trade plan needed: direction"},
        },
        "required": ["symbol"],
    },
    {
        "name":        "senti_markets_backtest",
        "description": "Backtest a trading strategy on any symbol with realistic costs (commission, slippage). Returns Sharpe, drawdown, win rate, equity curve.",
        "parameters": {
            "symbol":        {"type":"string"},
            "strategy":      {"type":"string", "description":"Strategy key: momentum_ma_crossover|momentum_breakout|rsi_momentum|bollinger_mean_reversion|rsi_oversold_reversion|bb_squeeze_breakout"},
            "timeframe":     {"type":"string", "default":"1d"},
            "periods":       {"type":"integer","default":500},
            "walk_forward":  {"type":"boolean","default":True},
            "monte_carlo":   {"type":"boolean","default":True},
            "commission_pct":{"type":"number", "default":0.001},
        },
        "required": ["symbol","strategy"],
    },
    {
        "name":        "senti_markets_generate_strategy",
        "description": "Generate and validate new trading strategy candidates for a symbol based on current market regime. All strategies are backtested before being returned.",
        "parameters": {
            "symbol":       {"type":"string"},
            "timeframe":    {"type":"string","default":"1d"},
            "n_candidates": {"type":"integer","default":3,"maximum":5},
        },
        "required": ["symbol"],
    },
    {
        "name":        "senti_markets_screener",
        "description": "Scan a market universe and filter by technical conditions. Find stocks/forex/crypto matching criteria like oversold RSI, trending, breakout signals.",
        "parameters": {
            "asset_class": {"type":"string","enum":["equity","forex","crypto","index","commodity"],"default":"equity"},
            "region":      {"type":"string","enum":["us","europe","asia","africa","global"],"default":"us"},
            "filters": {
                "type": "object",
                "properties": {
                    "rsi_max":  {"type":"number"},
                    "rsi_min":  {"type":"number"},
                    "trend":    {"type":"string"},
                    "signal":   {"type":"string"},
                    "adx_min":  {"type":"number"},
                },
            },
            "max_results": {"type":"integer","default":20},
        },
        "required": [],
    },
    {
        "name":        "senti_markets_macro",
        "description": "Fetch macro economic indicators (Fed rates, CPI, GDP, unemployment, yield curves) from FRED. Essential for macro-aware trading and strategy context.",
        "parameters": {
            "series":  {"type":"string", "description":"Comma-separated FRED series IDs: FEDFUNDS,CPIAUCSL,UNRATE,DGS10"},
            "country": {"type":"string", "default":"US"},
        },
        "required": [],
    },
    {
        "name":        "senti_markets_news",
        "description": "Fetch and analyze market news with sentiment scoring, impact assessment, and topic classification. Use for market context and news-driven analysis.",
        "parameters": {
            "query":  {"type":"string", "description":"Search query or topic"},
            "symbol": {"type":"string", "description":"Optional: filter news for specific symbol"},
            "limit":  {"type":"integer","default":10},
        },
        "required": ["query"],
    },
    {
        "name":        "senti_markets_trade_plan",
        "description": "Generate a complete risk-aware trade plan: entry zone, stop loss, take profit levels, position sizing, regime fit, event risk, and full narrative explanation.",
        "parameters": {
            "symbol":          {"type":"string"},
            "timeframe":       {"type":"string","default":"4h"},
            "direction":       {"type":"string","enum":["long","short"]},
            "account_balance": {"type":"number","default":10000},
            "risk_per_trade":  {"type":"number","default":0.01, "description":"Fraction of capital to risk, e.g. 0.01 = 1%"},
        },
        "required": ["symbol","direction"],
    },
    {
        "name":        "senti_markets_knowledge",
        "description": "Search the Senti Markets knowledge base for information about indicators, strategies, patterns, market structure, and trading concepts.",
        "parameters": {
            "query": {"type":"string"},
        },
        "required": ["query"],
    },
    {
        "name":        "senti_markets_earnings_calendar",
        "description": "Get the earnings calendar for upcoming company results. Essential for event-driven trading and avoiding earnings risk.",
        "parameters": {
            "from_date": {"type":"string","description":"YYYY-MM-DD"},
            "to_date":   {"type":"string","description":"YYYY-MM-DD"},
        },
        "required": [],
    },
]

# Track 3 Wave 3.5: diagnostic-only check against the shared cross-language
# tool name registry (shared/schemas/tool_names.json, synced from Rust's
# core::tools::registry::TOOL_REGISTRY). These senti_markets_* names are
# Track 2 Wave 4 (Senti Markets v2) territory — deliberately not renamed or
# reconciled here (Wave 4 is explicitly out of scope for this pass) — this
# only surfaces the drift so it's visible instead of silent. Never raises:
# a missing shared/ import must not break this worker.
try:
    from shared.python_lib.tool_names import check_python_tool_names
    check_python_tool_names([t["name"] for t in SENTI_MARKETS_TOOLS])
except Exception:
    pass


async def route_markets_tool(tool_name: str, params: dict, markets_url: str) -> dict:
    """
    Routes Senti AI tool calls to the Senti Markets engine.
    Called from the Tool Intelligence Layer when a markets tool is invoked.
    """
    import httpx
    client  = httpx.AsyncClient(timeout=30)

    route_map = {
        "senti_markets_analyze":          ("POST", f"{markets_url}/ai/analyze"),
        "senti_markets_backtest":         ("POST", f"{markets_url}/strategy/backtest"),
        "senti_markets_generate_strategy":("POST", f"{markets_url}/strategy/generate"),
        "senti_markets_screener":         ("POST", f"{markets_url}/screener/scan"),
        "senti_markets_macro":            ("GET",  f"{markets_url}/intelligence/macro"),
        "senti_markets_news":             ("GET",  f"{markets_url}/intelligence/news"),
        "senti_markets_trade_plan":       ("POST", f"{markets_url}/tradeplanner/generate"),
        "senti_markets_knowledge":        ("GET",  f"{markets_url}/knowledge/search"),
        "senti_markets_earnings_calendar":("GET",  f"{markets_url}/calendar/earnings"),
    }

    if tool_name not in route_map:
        return {"error": f"Unknown markets tool: {tool_name}"}

    method, url = route_map[tool_name]
    try:
        if method == "POST":
            resp = await client.post(url, json=params)
        else:
            resp = await client.get(url, params=params)
        return resp.json()
    except Exception as e:
        return {"error": str(e), "tool": tool_name}
