# NOTE: Naive time call here. Refactor to use Senti centralized platform clock when migrating to Rust.
# senti_ml/markets/markets_main.py
# Port: 8315 — Extended Senti Markets

import os, json, logging, uuid, asyncio
from datetime import datetime, timezone, timedelta
from typing import Optional
try:
    from platform.chronos import Chronos
except (ImportError, ModuleNotFoundError):
    try:
        from senti_ml.platform.chronos import Chronos
    except (ImportError, ModuleNotFoundError):
        from models.senti_ml.platform.chronos import Chronos
import asyncpg
import pandas as pd
from fastapi import FastAPI, Query, HTTPException, BackgroundTasks
from fastapi.middleware.cors import CORSMiddleware
from pydantic import BaseModel
from dotenv import load_dotenv

load_dotenv()

from .sources.source_registry   import SourceRegistry
from .analysis.technical        import TechnicalAnalysisEngine
from .analysis.regime           import RegimeDetector
from .strategy.backtester       import EventDrivenBacktester, BacktestConfig
from .strategy.library          import StrategyLibrary
from .strategy.generator        import StrategyGenerator
from .intelligence.news_nlp     import NewsNLPEngine
from .intelligence.trade_planner import TradePlanGenerator

logger = logging.getLogger("markets_engine")
logging.basicConfig(level="INFO", format="%(asctime)s %(name)s %(levelname)s %(message)s")

DATABASE_URL  = os.getenv("DATABASE_URL", "")
KAFKA_BROKERS = os.getenv("KAFKA_BROKERS", "localhost:9092")

app = FastAPI(title="Senti Markets Intelligence Engine", version="3.0.0")
app.add_middleware(CORSMiddleware, allow_origins=["*"], allow_methods=["*"], allow_headers=["*"])

# ── SERVICE INSTANCES ─────────────────────────────────────────

_db:         Optional[asyncpg.Pool]       = None
_sources:    Optional[SourceRegistry]     = None
_ta:         Optional[TechnicalAnalysisEngine] = None
_regime:     Optional[RegimeDetector]     = None
_backtester: Optional[EventDrivenBacktester]  = None
_strategy_gen: Optional[StrategyGenerator]    = None
_news_nlp:   Optional[NewsNLPEngine]      = None
_trade_planner: Optional[TradePlanGenerator] = None


@app.on_event("startup")
async def startup():
    global _db, _sources, _ta, _regime, _backtester, _strategy_gen, _news_nlp, _trade_planner
    if DATABASE_URL:
        _db = await asyncpg.create_pool(DATABASE_URL, min_size=2, max_size=10)

    _sources      = SourceRegistry()
    _ta           = TechnicalAnalysisEngine()
    _regime       = RegimeDetector()
    _backtester   = EventDrivenBacktester()
    _strategy_gen = StrategyGenerator(_backtester)
    _news_nlp     = NewsNLPEngine()
    _trade_planner= TradePlanGenerator()

    logger.info("Senti Markets Intelligence Engine v3 started — port 8315")


# ── HEALTH ────────────────────────────────────────────────────

@app.get("/health")
async def health():
    source_health = await _sources.health_check() if _sources else {}
    return {
        "status":  "ok",
        "service": "Senti Markets v3",
        "sources": source_health,
        "capabilities": [
            "global_price_data", "technical_analysis", "regime_detection",
            "strategy_backtesting", "strategy_generation", "news_nlp",
            "trade_plan_generation", "macro_data", "fundamentals",
            "earnings_calendar", "economic_calendar", "screener",
        ],
    }

# ── INSTRUMENT REGISTRY ───────────────────────────────────────

@app.get("/instruments/search")
async def search_instruments(
    q:           str = Query(..., min_length=1),
    asset_class: str = Query(default=None),
    region:      str = Query(default=None),
    limit:       int = Query(default=20),
):
    if not _db:
        return {"instruments": []}
    conditions = ["(symbol ILIKE $1 OR name ILIKE $1 OR ticker ILIKE $1) AND is_active = TRUE"]
    params     = [f"%{q}%"]
    if asset_class:
        params.append(asset_class)
        conditions.append(f"asset_class = ${len(params)}")
    if region:
        params.append(region)
        conditions.append(f"region = ${len(params)}")
    params.append(limit)
    rows = await _db.fetch(
        f"SELECT * FROM instruments WHERE {' AND '.join(conditions)} ORDER BY symbol LIMIT ${len(params)}",
        *params,
    )
    return {"instruments": [dict(r) for r in rows], "count": len(rows)}


@app.get("/instruments/{symbol}")
async def get_instrument(symbol: str, exchange: str = Query(default=None)):
    if not _db:
        raise HTTPException(404, "DB not available")
    row = await _db.fetchrow(
        "SELECT * FROM instruments WHERE symbol = $1 AND is_active = TRUE LIMIT 1",
        symbol.upper(),
    )
    if not row:
        raise HTTPException(404, f"Instrument {symbol} not found")
    return dict(row)

# ── PRICE DATA ────────────────────────────────────────────────

@app.get("/prices/{symbol}")
async def get_prices(
    symbol:    str,
    timeframe: str = Query(default="1d"),
    periods:   int = Query(default=200),
):
    """Fetch OHLCV data for any symbol — equities, forex, crypto, indices, commodities."""
    end   = Chronos.utc_now()
    delta = {
        "1m":timedelta(minutes=periods),"5m":timedelta(minutes=periods*5),
        "15m":timedelta(minutes=periods*15),"30m":timedelta(minutes=periods*30),
        "1h":timedelta(hours=periods),"4h":timedelta(hours=periods*4),
        "1d":timedelta(days=periods),"1w":timedelta(weeks=periods),
        "1mo":timedelta(days=periods*30),
    }.get(timeframe, timedelta(days=periods))
    start = end - delta

    data = await _sources.fetch_ohlcv(symbol.upper(), timeframe, start, end)
    return {
        "symbol":    symbol.upper(),
        "timeframe": timeframe,
        "count":     len(data),
        "data": [{
            "ts":        d.ts.isoformat(),
            "open":      d.open,
            "high":      d.high,
            "low":       d.low,
            "close":     d.close,
            "volume":    d.volume,
            "adj_close": d.adj_close,
        } for d in data],
    }


@app.post("/prices/multi-latest")
async def multi_latest_prices(body: dict):
    """Fetch latest prices for a list of symbols."""
    symbols = body.get("symbols", [])
    if not symbols or len(symbols) > 100:
        raise HTTPException(400, "Provide 1-100 symbols")
    prices = await _sources.fetch_multi_latest(symbols)
    return {"prices": prices, "count": len(prices)}

# ── TECHNICAL ANALYSIS ────────────────────────────────────────

@app.get("/analysis/technical/{symbol}")
async def technical_analysis(
    symbol:    str,
    timeframe: str = Query(default="1d"),
    periods:   int = Query(default=200),
):
    """Full technical analysis for any symbol."""
    end   = Chronos.utc_now()
    start = end - timedelta(days=periods if timeframe in ("1d","1w","1mo") else periods//10)

    data = await _sources.fetch_ohlcv(symbol.upper(), timeframe, start, end)
    if not data:
        raise HTTPException(404, f"No data for {symbol}")

    df = pd.DataFrame([{
        "ts": d.ts, "open": d.open, "high": d.high,
        "low": d.low, "close": d.close, "volume": d.volume,
    } for d in data])

    suite = _ta.analyze(df, symbol.upper(), timeframe)

    return {
        "symbol":         suite.symbol,
        "timeframe":      suite.timeframe,
        "price":          suite.price,
        "trend":          suite.trend,
        "momentum":       suite.momentum,
        "overall_signal": suite.overall_signal,
        "signal_strength":suite.signal_strength,
        "bias":           suite.bias,
        "indicators": {
            "sma_20":    suite.sma_20,    "sma_50":   suite.sma_50,   "sma_200":  suite.sma_200,
            "ema_21":    suite.ema_21,    "ema_50":   suite.ema_50,   "ema_200":  suite.ema_200,
            "rsi_14":    suite.rsi_14,    "rsi_signal":suite.rsi_signal,
            "macd":      suite.macd,      "macd_signal":suite.macd_signal, "macd_hist":suite.macd_hist,
            "macd_cross":suite.macd_cross,"stoch_k":  suite.stoch_k,  "stoch_d":  suite.stoch_d,
            "bb_upper":  suite.bb_upper,  "bb_mid":   suite.bb_mid,   "bb_lower": suite.bb_lower,
            "bb_width":  suite.bb_width,  "bb_pct":   suite.bb_pct,
            "atr_14":    suite.atr_14,    "atr_pct":  suite.atr_pct,
            "adx_14":    suite.adx_14,    "adx_signal":suite.adx_signal,
            "vwap":      suite.vwap,      "obv":      suite.obv,      "volume_ratio":suite.volume_ratio,
        },
        "levels": {
            "support_1": suite.support_1, "support_2": suite.support_2,
            "resist_1":  suite.resist_1,  "resist_2":  suite.resist_2,
            "pivot":     suite.pivot,
        },
        "patterns": suite.patterns,
    }

# ── REGIME DETECTION ──────────────────────────────────────────

@app.get("/analysis/regime/{symbol}")
async def detect_regime(
    symbol:    str,
    timeframe: str = Query(default="1d"),
):
    """Detect market regime for a symbol."""
    end   = Chronos.utc_now()
    start = end - timedelta(days=300)

    data = await _sources.fetch_ohlcv(symbol.upper(), timeframe, start, end)
    if not data:
        raise HTTPException(404, f"No data for {symbol}")

    df = pd.DataFrame([{
        "ts": d.ts, "open": d.open, "high": d.high,
        "low": d.low, "close": d.close, "volume": d.volume,
    } for d in data])

    # Get VIX for context (if available)
    vix = None
    if symbol.upper() not in ["VIX","^VIX"]:
        vix_data = await _sources.fetch_ohlcv("^VIX", "1d", start, end)
        if vix_data:
            vix = vix_data[-1].close

    suite  = _ta.analyze(df, symbol.upper(), timeframe)
    regime = _regime.detect(df, symbol.upper(), timeframe, vix, suite)

    return {
        "symbol":            regime.symbol,
        "timeframe":         regime.timeframe,
        "trend":             regime.trend,
        "trend_strength":    regime.trend_strength,
        "vol_regime":        regime.vol_regime,
        "realized_vol_pct":  round(regime.realized_vol, 2),
        "market_regime":     regime.market_regime,
        "session":           regime.session,
        "confidence":        regime.confidence,
        "description":       regime.description,
        "best_strategies":   regime.best_strategies,
        "avoid_strategies":  regime.avoid_strategies,
        "vix":               vix,
    }

# ── STRATEGY OPERATIONS ───────────────────────────────────────

@app.post("/strategy/backtest")
async def run_backtest(body: dict):
    """Backtest any strategy from the library."""
    symbol       = body.get("symbol", "AAPL")
    timeframe    = body.get("timeframe", "1d")
    strategy_key = body.get("strategy", "momentum_ma_crossover")
    periods      = body.get("periods", 500)
    walk_forward = body.get("walk_forward", True)
    monte_carlo  = body.get("monte_carlo", True)

    strategies = StrategyLibrary.get_all_strategies()
    if strategy_key not in strategies:
        raise HTTPException(400, f"Unknown strategy. Available: {list(strategies.keys())}")

    end   = Chronos.utc_now()
    start = end - timedelta(days=periods)
    data  = await _sources.fetch_ohlcv(symbol.upper(), timeframe, start, end)
    if len(data) < 50:
        raise HTTPException(400, f"Insufficient data for {symbol}")

    df = pd.DataFrame([{
        "ts": d.ts, "open": d.open, "high": d.high,
        "low": d.low, "close": d.close, "volume": d.volume,
    } for d in data])

    commission = float(body.get("commission_pct", 0.001))
    slippage   = float(body.get("slippage_pct",   0.0005))
    config     = BacktestConfig(commission_pct=commission, slippage_pct=slippage)
    bt         = EventDrivenBacktester(config)

    result = bt.run(
        df           = df,
        signal_fn    = strategies[strategy_key]["fn"],
        symbol       = symbol.upper(),
        timeframe    = timeframe,
        walk_forward = walk_forward,
        monte_carlo  = monte_carlo,
    )

    return {
        "symbol":            result.symbol,
        "strategy":          strategy_key,
        "period_from":       result.period_from,
        "period_to":         result.period_to,
        "total_return_pct":  round(result.total_return * 100, 2),
        "annualized_return": round(result.annualized_return * 100, 2),
        "sharpe_ratio":      round(result.sharpe_ratio, 3),
        "sortino_ratio":     round(result.sortino_ratio, 3),
        "calmar_ratio":      round(result.calmar_ratio, 3),
        "max_drawdown_pct":  round(result.max_drawdown * 100, 2),
        "win_rate_pct":      round(result.win_rate * 100, 1),
        "profit_factor":     round(result.profit_factor, 3),
        "expectancy":        round(result.expectancy, 2),
        "total_trades":      result.total_trades,
        "robustness_score":  round(result.robustness_score, 1),
        "oos_sharpe":        round(result.oos_sharpe, 3) if result.oos_sharpe else None,
        "mc_95th_drawdown":  round(result.mc_95th_drawdown * 100, 2) if result.mc_95th_drawdown else None,
        "costs": {
            "commission_pct": commission,
            "slippage_pct":   slippage,
            "total_paid":     round(result.commission_paid, 2),
        },
        "equity_curve": result.equity_curve[-200:],
        "recent_trades": result.trades[-20:],
        "monthly_returns": result.monthly_returns,
    }


@app.post("/strategy/generate")
async def generate_strategies(body: dict):
    """
    AI-generated strategy candidates for a symbol.
    All candidates are validated before being returned.
    Requires human review before live use.
    """
    symbol    = body.get("symbol", "EURUSD")
    timeframe = body.get("timeframe", "1d")
    periods   = body.get("periods", 500)
    n_candidates = min(int(body.get("n_candidates", 3)), 5)

    end   = Chronos.utc_now()
    start = end - timedelta(days=periods)
    data  = await _sources.fetch_ohlcv(symbol.upper(), timeframe, start, end)
    if len(data) < 50:
        raise HTTPException(400, "Insufficient data for strategy generation")

    df = pd.DataFrame([{
        "ts": d.ts, "open": d.open, "high": d.high,
        "low": d.low, "close": d.close, "volume": d.volume,
    } for d in data])

    # Get regime context
    regime_result = await detect_regime(symbol, timeframe)
    regime = regime_result.get("market_regime", "mixed")

    candidates = _strategy_gen.generate_candidates(
        df=df, symbol=symbol.upper(), timeframe=timeframe,
        regime=regime, n_candidates=n_candidates,
    )

    validated = []
    for c in candidates:
        validation = _strategy_gen.validate_strategy(c, df, symbol.upper(), timeframe)
        if validation["is_valid"]:
            validated.append({
                "strategy_id":      c.strategy_id,
                "name":             c.name,
                "description":      c.description,
                "strategy_type":    c.strategy_type,
                "confidence":       round(c.confidence, 1),
                "validation":       {k: round(v, 3) if isinstance(v, float) else v
                                     for k, v in validation.items()},
                "best_regimes":     c.best_regimes,
                "generation_notes": c.generation_notes,
                "requires_review":  True,
            })

    return {
        "symbol":    symbol.upper(),
        "timeframe": timeframe,
        "regime":    regime,
        "generated": len(candidates),
        "validated": len(validated),
        "strategies":validated,
        "disclaimer":"All generated strategies require human review before live trading. Past backtest performance does not guarantee future results.",
    }

# ── NEWS + INTELLIGENCE ───────────────────────────────────────

@app.get("/intelligence/news")
async def get_market_news(
    query:  str = Query(default="markets finance"),
    symbol: str = Query(default=None),
    limit:  int = Query(default=20),
):
    news    = await _sources.fetch_news(query, symbol, limit)
    results = []
    for item in news:
        analysis = _news_nlp.analyze(item.headline, item.summary or "")
        results.append({
            "headline":       item.headline,
            "published_at":   item.published_at.isoformat(),
            "url":            item.url,
            "source":         item.source_name,
            "sentiment":      analysis.sentiment_label,
            "sentiment_score":analysis.sentiment_score,
            "impact_score":   analysis.impact_score,
            "topics":         analysis.topics,
            "related_symbols":analysis.related_symbols,
            "event_type":     analysis.event_type,
            "market_relevance":analysis.market_relevance,
        })
    return {"news": results, "count": len(results)}


@app.get("/intelligence/macro")
async def get_macro_data(
    series: str = Query(default=None),
    country:str = Query(default="US"),
):
    """Fetch macro indicators from FRED."""
    series_ids = series.split(",") if series else None
    data       = await _sources.fetch_macro(series_ids)
    grouped    = {}
    for point in data:
        if point.country == country or not country:
            if point.series_id not in grouped:
                grouped[point.series_id] = {
                    "name":    point.name,
                    "series":  point.series_id,
                    "country": point.country,
                    "category":point.category,
                    "values":  [],
                }
            grouped[point.series_id]["values"].append({
                "date":  point.ts.strftime("%Y-%m-%d"),
                "value": point.value,
            })
    # Sort values by date desc
    for s in grouped.values():
        s["values"].sort(key=lambda x: x["date"], reverse=True)
        s["latest"] = s["values"][0] if s["values"] else None

    return {"macro": list(grouped.values()), "count": len(grouped)}


@app.get("/intelligence/fundamentals/{symbol}")
async def get_fundamentals(symbol: str):
    """Get fundamental data for an equity."""
    data = await _sources.fetch_fundamentals(symbol.upper())
    if not data:
        raise HTTPException(404, f"No fundamental data for {symbol}")
    return {
        "symbol":       data.symbol,
        "period":       data.period,
        "period_date":  data.period_date.isoformat() if data.period_date else None,
        "income_statement": {
            "revenue":       data.revenue,
            "net_income":    data.net_income,
            "eps":           data.eps,
            "gross_margin":  data.gross_margin,
            "net_margin":    data.net_margin,
        },
        "balance_sheet": {
            "total_debt":    data.total_debt,
            "cash":          data.cash,
            "roe":           data.roe,
        },
        "valuation": {
            "pe_ratio":      data.pe_ratio,
            "pb_ratio":      data.pb_ratio,
        },
    }

# ── CALENDAR ──────────────────────────────────────────────────

@app.get("/calendar/earnings")
async def earnings_calendar(
    from_date: str = Query(default=None),
    to_date:   str = Query(default=None),
):
    today   = Chronos.utc_now()
    from_dt = from_date or today.strftime("%Y-%m-%d")
    to_dt   = to_date   or (today + timedelta(days=7)).strftime("%Y-%m-%d")
    events  = await _sources.fetch_earnings_calendar(from_dt, to_dt)
    return {"earnings": events, "count": len(events), "from": from_dt, "to": to_dt}


@app.get("/calendar/economic")
async def economic_calendar():
    events = await _sources.fetch_economic_calendar()
    return {"events": events, "count": len(events)}

# ── SCREENER ──────────────────────────────────────────────────

@app.post("/screener/scan")
async def screener_scan(body: dict):
    """
    Multi-factor screener across any instrument universe.
    Filters: rsi_max, rsi_min, trend, adx_min, signal, vol_regime, asset_class.
    """
    filters      = body.get("filters", {})
    asset_class  = body.get("asset_class", "equity")
    region       = body.get("region", "us")
    max_results  = min(int(body.get("max_results", 20)), 50)

    # Get symbol universe
    if _db:
        rows = await _db.fetch(
            "SELECT symbol, yf_symbol FROM instruments WHERE asset_class = $1 AND region = $2 AND is_active = TRUE LIMIT 100",
            asset_class, region,
        )
        symbols = [r["symbol"] for r in rows]
    else:
        symbols = ["AAPL","MSFT","GOOGL","AMZN","NVDA","META","TSLA","JPM"]

    results  = []
    end      = Chronos.utc_now()
    start    = end - timedelta(days=100)

    for symbol in symbols[:30]:  # Cap to avoid timeout
        try:
            data = await _sources.fetch_ohlcv(symbol, "1d", start, end)
            if len(data) < 20:
                continue

            df    = pd.DataFrame([{"ts":d.ts,"open":d.open,"high":d.high,"low":d.low,"close":d.close,"volume":d.volume} for d in data])
            suite = _ta.analyze(df, symbol, "1d")

            # Apply filters
            if filters.get("rsi_max") and suite.rsi_14 and suite.rsi_14 > filters["rsi_max"]:
                continue
            if filters.get("rsi_min") and suite.rsi_14 and suite.rsi_14 < filters["rsi_min"]:
                continue
            if filters.get("signal") and suite.overall_signal != filters["signal"]:
                continue
            if filters.get("trend") and suite.trend != filters["trend"]:
                continue
            if filters.get("adx_min") and suite.adx_14 and suite.adx_14 < filters["adx_min"]:
                continue

            results.append({
                "symbol":          symbol,
                "price":           suite.price,
                "signal":          suite.overall_signal,
                "signal_strength": suite.signal_strength,
                "trend":           suite.trend,
                "rsi_14":          suite.rsi_14,
                "adx_14":          suite.adx_14,
                "macd_cross":      suite.macd_cross,
                "patterns":        suite.patterns[:3],
                "bias":            suite.bias,
            })
        except Exception as e:
            logger.debug(f"Screener error [{symbol}]: {e}")
            continue

    # Sort by signal strength
    results.sort(key=lambda x: x["signal_strength"], reverse=True)
    return {"results": results[:max_results], "scanned": len(symbols), "matched": len(results)}

# ── TRADE PLAN ────────────────────────────────────────────────

@app.post("/tradeplanner/generate")
async def generate_trade_plan(body: dict):
    """
    Generate a complete risk-aware trade plan.
    Requires: symbol, timeframe, direction (long|short).
    """
    symbol    = body.get("symbol", "EURUSD")
    timeframe = body.get("timeframe", "4h")
    direction = body.get("direction", "long")
    balance   = float(body.get("account_balance", 10_000))
    risk_pct  = float(body.get("risk_per_trade", 0.01))

    if direction not in ("long","short"):
        raise HTTPException(400, "direction must be long or short")

    end   = Chronos.utc_now()
    start = end - timedelta(days=200)
    data  = await _sources.fetch_ohlcv(symbol.upper(), timeframe, start, end)
    if len(data) < 20:
        raise HTTPException(400, f"Insufficient data for {symbol}")

    df = pd.DataFrame([{"ts":d.ts,"open":d.open,"high":d.high,"low":d.low,"close":d.close,"volume":d.volume} for d in data])

    suite  = _ta.analyze(df, symbol.upper(), timeframe)

    # VIX
    vix_data = await _sources.fetch_ohlcv("^VIX", "1d", end - timedelta(days=5), end)
    vix      = vix_data[-1].close if vix_data else None

    regime = _regime.detect(df, symbol.upper(), timeframe, vix, suite)

    # Events
    today = Chronos.utc_now().strftime("%Y-%m-%d")
    events = await _sources.fetch_economic_calendar()

    plan = _trade_planner.generate(
        symbol          = symbol.upper(),
        timeframe       = timeframe,
        direction       = direction,
        tech_suite      = suite,
        regime_state    = regime,
        signal_strength = suite.signal_strength,
        upcoming_events = events[:5],
        account_balance = balance,
        risk_per_trade  = risk_pct,
    )

    return {
        "symbol":         plan.symbol,
        "timeframe":      plan.timeframe,
        "direction":      plan.direction,
        "confidence":     plan.confidence,
        "regime_fit":     plan.regime_fit,
        "event_risk":     plan.event_risk,
        "levels": {
            "entry_zone": [plan.entry_zone_low, plan.entry_zone_high],
            "stop_loss":  plan.stop_loss,
            "targets":    [t for t in [plan.take_profit_1, plan.take_profit_2, plan.take_profit_3] if t],
        },
        "risk_reward":  [plan.risk_reward_1, plan.risk_reward_2],
        "sizing":       plan.suggested_size,
        "regime":       plan.regime,
        "session":      plan.session,
        "warnings":     plan.warnings,
        "invalidation": plan.invalidation,
        "narrative":    plan.narrative,
    }

# ── KNOWLEDGE BASE ────────────────────────────────────────────

@app.get("/knowledge/search")
async def search_knowledge(q: str = Query(..., min_length=2)):
    if not _db:
        return {"results": []}
    rows = await _db.fetch(
        "SELECT * FROM market_knowledge WHERE title ILIKE $1 OR summary ILIKE $1 OR key ILIKE $1 ORDER BY key LIMIT 10",
        f"%{q}%",
    )
    return {"results": [dict(r) for r in rows]}


@app.get("/knowledge/{key}")
async def get_knowledge(key: str):
    if not _db:
        raise HTTPException(404, "DB not available")
    row = await _db.fetchrow("SELECT * FROM market_knowledge WHERE key = $1", key)
    if not row:
        raise HTTPException(404, f"Knowledge entry '{key}' not found")
    return dict(row)

# ── SENTI AI INTEGRATION TOOLS ────────────────────────────────

@app.post("/ai/analyze")
async def ai_comprehensive_analysis(body: dict):
    """
    Single endpoint for Senti AI to call for comprehensive market analysis.
    Returns: price + technical + regime + news + trade plan in one response.
    Used by Senti AI tool: senti_markets_analyze
    """
    symbol    = body.get("symbol", "AAPL")
    timeframe = body.get("timeframe", "1d")
    include   = body.get("include", ["technical","regime","news","trade_plan"])
    direction = body.get("direction")  # if provided, generate trade plan

    end   = Chronos.utc_now()
    start = end - timedelta(days=300)
    data  = await _sources.fetch_ohlcv(symbol.upper(), timeframe, start, end)

    response = {"symbol": symbol.upper(), "timeframe": timeframe}

    if not data:
        return {**response, "error": f"No data available for {symbol}"}

    df     = pd.DataFrame([{"ts":d.ts,"open":d.open,"high":d.high,"low":d.low,"close":d.close,"volume":d.volume} for d in data])
    suite  = _ta.analyze(df, symbol.upper(), timeframe)

    response["price"]  = suite.price
    response["signal"] = suite.overall_signal
    response["bias"]   = suite.bias

    if "technical" in include:
        response["technical"] = {
            "trend": suite.trend, "momentum": suite.momentum,
            "rsi": suite.rsi_14, "macd_cross": suite.macd_cross,
            "adx": suite.adx_14, "patterns": suite.patterns,
            "signal_strength": suite.signal_strength,
        }

    if "regime" in include:
        vix_data = await _sources.fetch_ohlcv("^VIX", "1d", end-timedelta(days=5), end)
        vix      = vix_data[-1].close if vix_data else None
        regime   = _regime.detect(df, symbol.upper(), timeframe, vix, suite)
        response["regime"] = {
            "trend":      regime.trend, "vol_regime": regime.vol_regime,
            "market":     regime.market_regime, "session":    regime.session,
            "description":regime.description,
            "best_strategies":regime.best_strategies,
        }
    else:
        regime = None

    if "news" in include:
        news      = await _sources.fetch_news(symbol.upper(), symbol.upper(), 5)
        analyzed  = []
        for item in news[:5]:
            a = _news_nlp.analyze(item.headline, item.summary or "")
            analyzed.append({
                "headline":  item.headline,
                "sentiment": a.sentiment_label,
                "impact":    a.impact_score,
                "topics":    a.topics,
            })
        response["news"] = analyzed

    if "trade_plan" in include and direction and regime:
        events = await _sources.fetch_economic_calendar()
        plan   = _trade_planner.generate(
            symbol=symbol.upper(), timeframe=timeframe, direction=direction,
            tech_suite=suite, regime_state=regime,
            signal_strength=suite.signal_strength,
            upcoming_events=events[:3],
        )
        response["trade_plan"] = {
            "direction":  plan.direction,
            "entry_zone": [plan.entry_zone_low, plan.entry_zone_high],
            "stop_loss":  plan.stop_loss,
            "target_1":   plan.take_profit_1,
            "target_2":   plan.take_profit_2,
            "rr_1":       plan.risk_reward_1,
            "confidence": plan.confidence,
            "warnings":   plan.warnings,
            "narrative":  plan.narrative[:500] + "..." if len(plan.narrative) > 500 else plan.narrative,
        }

    return response


if __name__ == "__main__":
    import uvicorn
    uvicorn.run(app, host="0.0.0.0", port=8315, log_level="info")
