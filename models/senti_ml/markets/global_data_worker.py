# NOTE: Naive time call here. Refactor to use Senti centralized platform clock when migrating to Rust.
# Port: 8315 — Global Market Data Ingestion
# Primary: yfinance (60+ exchanges)
# Supplementary: CoinGecko, NewsAPI, CBK, African exchange scrapers

"""
Global Market Data Worker — Senti Markets

Exchange coverage via yfinance:
  Africa:        NSE Kenya (.NR), JSE (.JO), NGX (.LG), EGX (.CA)
  Americas:      NYSE, NASDAQ, TSX (.TO), B3 (.SA)
  Europe:        LSE (.L), XETRA (.DE), Euronext (.PA), SIX (.SW)
  Asia-Pacific:  TSE (.T), HKEX (.HK), SGX (.SI), BSE (.BO), NSE India (.NS), ASX (.AX), SSE (.SS)
  Middle East:   Tadawul (.SR), DFM (.DU)

Refresh cadence:
  Open exchanges:  Every 30 seconds (WebSocket push)
  Closed exchanges: Every 5 minutes
  Crypto:          Every 60 seconds (24/7)
  News:            Every 5 minutes
  Forex:           Every 60 seconds
"""

import asyncio, os, json, logging, re
from datetime import datetime, timezone, timedelta
from typing import Optional
try:
    from platform.chronos import Chronos
except (ImportError, ModuleNotFoundError):
    try:
        from senti_ml.platform.chronos import Chronos
    except (ImportError, ModuleNotFoundError):
        from models.senti_ml.platform.chronos import Chronos
from zoneinfo import ZoneInfo
import httpx
import yfinance as yf
from fastapi import FastAPI, WebSocket, WebSocketDisconnect, Query
from fastapi.middleware.cors import CORSMiddleware
from pydantic import BaseModel
from dotenv import load_dotenv

load_dotenv()

NEWS_API_KEY  = os.getenv("NEWS_API_KEY", "")
ALPHA_VANTAGE_KEY = os.getenv("ALPHA_VANTAGE_KEY", "")
KAFKA_BROKERS = os.getenv("KAFKA_BROKERS", "localhost:9092")

logger = logging.getLogger("global_market_worker")
logging.basicConfig(level="INFO", format="%(asctime)s %(name)s %(levelname)s %(message)s")

app = FastAPI(title="Senti Global Markets Worker", version="2.0.0")
app.add_middleware(CORSMiddleware, allow_origins=["*"], allow_methods=["*"], allow_headers=["*"])


# ── EXCHANGE DEFINITIONS ──────────────────────────────────────

EXCHANGES = {
    # Africa (first-class)
    "NSE_KE": {"name": "Nairobi Securities Exchange",       "country": "Kenya",        "tz": "Africa/Nairobi",      "open": "09:30", "close": "15:30", "currency": "KES", "african": True},
    "JSE":    {"name": "Johannesburg Stock Exchange",        "country": "South Africa", "tz": "Africa/Johannesburg", "open": "09:00", "close": "17:00", "currency": "ZAR", "african": True},
    "NGX":    {"name": "Nigerian Exchange Group",            "country": "Nigeria",      "tz": "Africa/Lagos",        "open": "10:00", "close": "14:30", "currency": "NGN", "african": True},
    "GSE":    {"name": "Ghana Stock Exchange",               "country": "Ghana",        "tz": "Africa/Accra",        "open": "09:30", "close": "15:00", "currency": "GHS", "african": True},
    "EGX":    {"name": "Egyptian Exchange",                  "country": "Egypt",        "tz": "Africa/Cairo",        "open": "10:00", "close": "14:30", "currency": "EGP", "african": True},
    "BRVM":   {"name": "BRVM West Africa",                   "country": "West Africa",  "tz": "Africa/Abidjan",      "open": "09:00", "close": "15:30", "currency": "XOF", "african": True},
    "CASE":   {"name": "Casablanca Stock Exchange",          "country": "Morocco",      "tz": "Africa/Casablanca",   "open": "09:30", "close": "15:30", "currency": "MAD", "african": True},
    "DSE":    {"name": "Dar es Salaam SE",                   "country": "Tanzania",     "tz": "Africa/Dar_es_Salaam","open": "10:00", "close": "14:00", "currency": "TZS", "african": True},
    # Americas
    "NYSE":   {"name": "New York Stock Exchange",            "country": "USA",          "tz": "America/New_York",    "open": "09:30", "close": "16:00", "currency": "USD", "african": False},
    "NASDAQ": {"name": "NASDAQ",                             "country": "USA",          "tz": "America/New_York",    "open": "09:30", "close": "16:00", "currency": "USD", "african": False},
    "TSX":    {"name": "Toronto Stock Exchange",             "country": "Canada",       "tz": "America/Toronto",     "open": "09:30", "close": "16:00", "currency": "CAD", "african": False},
    "B3":     {"name": "B3 Brazilian Exchange",              "country": "Brazil",       "tz": "America/Sao_Paulo",   "open": "10:00", "close": "17:55", "currency": "BRL", "african": False},
    # Europe
    "LSE":    {"name": "London Stock Exchange",              "country": "UK",           "tz": "Europe/London",       "open": "08:00", "close": "16:30", "currency": "GBP", "african": False},
    "XETRA":  {"name": "Deutsche Börse XETRA",              "country": "Germany",      "tz": "Europe/Berlin",       "open": "09:00", "close": "17:30", "currency": "EUR", "african": False},
    "EURONEXT":{"name":"Euronext Paris",                     "country": "France",       "tz": "Europe/Paris",        "open": "09:00", "close": "17:35", "currency": "EUR", "african": False},
    # Asia-Pacific
    "TSE":    {"name": "Tokyo Stock Exchange",               "country": "Japan",        "tz": "Asia/Tokyo",          "open": "09:00", "close": "15:30", "currency": "JPY", "african": False},
    "HKEX":   {"name": "Hong Kong Stock Exchange",           "country": "Hong Kong",    "tz": "Asia/Hong_Kong",      "open": "09:30", "close": "16:00", "currency": "HKD", "african": False},
    "BSE":    {"name": "Bombay Stock Exchange",              "country": "India",        "tz": "Asia/Kolkata",        "open": "09:15", "close": "15:30", "currency": "INR", "african": False},
    "ASX":    {"name": "Australian Securities Exchange",     "country": "Australia",    "tz": "Australia/Sydney",    "open": "10:00", "close": "16:00", "currency": "AUD", "african": False},
    "SGX":    {"name": "Singapore Exchange",                 "country": "Singapore",    "tz": "Asia/Singapore",      "open": "09:00", "close": "17:00", "currency": "SGD", "african": False},
    "TADAWUL":{"name": "Saudi Exchange",                     "country": "Saudi Arabia", "tz": "Asia/Riyadh",         "open": "10:00", "close": "15:00", "currency": "SAR", "african": False},
}

# Curated global tickers by exchange (yfinance format)
GLOBAL_TICKERS = {
    "NSE_KE":  ["SCOM.NR", "KCB.NR", "EQTY.NR", "ABSA.NR", "COOP.NR", "EABL.NR", "BAMB.NR", "BAT.NR"],
    "JSE":     ["NPN.JO", "MTN.JO", "SBK.JO", "FSR.JO", "SOL.JO", "AGL.JO", "MNP.JO", "NED.JO"],
    "NGX":     ["DANGCEM.LG", "MTNN.LG", "ZENITHBA.LG", "GTCO.LG", "BUACEMENT.LG", "FBNH.LG"],
    "EGX":     ["COMI.CA", "HRHO.CA", "SWDY.CA"],
    "NYSE":    ["JPM", "BAC", "GS", "MS", "XOM", "CVX", "JNJ", "PFE", "KO", "BRK-B"],
    "NASDAQ":  ["AAPL", "MSFT", "GOOGL", "AMZN", "NVDA", "META", "TSLA", "NFLX", "ADBE", "CRM"],
    "LSE":     ["BP.L", "HSBA.L", "AZN.L", "ULVR.L", "RIO.L", "GSK.L", "SHEL.L", "VOD.L"],
    "XETRA":   ["SAP.DE", "BAYN.DE", "SIEMENS.DE", "BMW.DE", "VOW3.DE", "MBG.DE"],
    "EURONEXT":["MC.PA", "OR.PA", "SAN.PA", "BNP.PA", "TTE.PA"],
    "TSE":     ["7203.T", "6758.T", "9984.T", "8306.T", "4063.T"],
    "HKEX":    ["0700.HK", "0941.HK", "9988.HK", "1299.HK", "0005.HK"],
    "BSE":     ["RELIANCE.BO", "TCS.BO", "HDFCBANK.BO", "INFY.BO", "HINDUNILVR.BO"],
    "ASX":     ["BHP.AX", "CBA.AX", "CSL.AX", "NAB.AX", "ANZ.AX"],
    "SGX":     ["D05.SI", "O39.SI", "U11.SI"],
    "TADAWUL": ["2222.SR", "2010.SR", "1010.SR"],
}

INDICES_TICKERS = ["^GSPC", "^DJI", "^IXIC", "^FTSE", "^N225", "^HSI", "^BSESN", "^AXJO", "^STOXX50E"]
CRYPTO_TICKERS  = ["BTC-USD", "ETH-USD", "BNB-USD", "SOL-USD", "XRP-USD", "ADA-USD", "DOGE-USD", "AVAX-USD"]
FOREX_TICKERS   = [
    "USDKES=X", "USDNGN=X", "USDZAR=X", "USDEGP=X", "USDGHS=X",
    "USDTZS=X", "USDUGX=X", "EURUSD=X",  "GBPUSD=X",  "USDJPY=X",
    "USDCAD=X", "USDAUD=X", "USDCNY=X",  "USDCHF=X",  "USDMAD=X",
    "USDXOF=X", "USDINR=X", "USDBRL=X",  "USDIDR=X",  "USDSGD=X",
]

# ── CACHE ─────────────────────────────────────────────────────
_quotes:      dict[str, dict] = {}
_news:        list[dict]      = []
_last_refresh: dict[str, datetime] = {}

# ── WS MANAGER ────────────────────────────────────────────────
class WSManager:
    def __init__(self): self.connections: list[WebSocket] = []
    async def connect(self, ws):    await ws.accept(); self.connections.append(ws)
    def disconnect(self, ws):
        if ws in self.connections: self.connections.remove(ws)
    async def broadcast(self, data):
        dead = []
        for ws in self.connections:
            try: await ws.send_json(data)
            except: dead.append(ws)
        for ws in dead: self.disconnect(ws)

ws_manager = WSManager()


# ── EXCHANGE OPEN/CLOSE LOGIC ─────────────────────────────────

def is_exchange_open(exchange_id: str) -> bool:
    ex = EXCHANGES.get(exchange_id)
    if not ex: return False
    try:
        now  = Chronos.user_now(ex["tz"])
        if now.weekday() >= 5: return False
        open_h, open_m   = map(int, ex["open"].split(":"))
        close_h, close_m = map(int, ex["close"].split(":"))
        open_dt  = now.replace(hour=open_h, minute=open_m, second=0, microsecond=0)
        close_dt = now.replace(hour=close_h, minute=close_m, second=0, microsecond=0)
        return open_dt <= now <= close_dt
    except Exception: return False

def get_exchange_local_time(exchange_id: str) -> str:
    ex = EXCHANGES.get(exchange_id)
    if not ex: return ""
    try:
        now = Chronos.user_now(ex["tz"])
        return now.strftime("%H:%M")
    except: return ""

def get_open_exchanges() -> list[str]:
    return [ex_id for ex_id in EXCHANGES if is_exchange_open(ex_id)]


# ── YFINANCE FETCHER ──────────────────────────────────────────

def fetch_yf_batch(tickers: list[str]) -> dict[str, dict]:
    """Fetch a batch of tickers from yfinance. Covers 60+ global exchanges."""
    results = {}
    if not tickers: return results
    try:
        data = yf.download(
            tickers=" ".join(tickers),
            period="2d",
            interval="1d",
            group_by="ticker",
            auto_adjust=True,
            threads=True,
            progress=False,
        )
        for ticker in tickers:
            try:
                if len(tickers) == 1:
                    row = data.iloc[-1]
                    prev = data.iloc[-2] if len(data) > 1 else data.iloc[-1]
                    price = float(row["Close"])
                    prev_close = float(prev["Close"])
                else:
                    row = data[ticker].iloc[-1]
                    prev = data[ticker].iloc[-2] if len(data[ticker]) > 1 else data[ticker].iloc[-1]
                    price = float(row["Close"])
                    prev_close = float(prev["Close"])

                change = price - prev_close
                change_pct = (change / prev_close * 100) if prev_close else 0

                results[ticker] = {
                    "yf_ticker":   ticker,
                    "ticker":      ticker.split(".")[0],
                    "price":       round(price, 4),
                    "open":        round(float(row.get("Open", price)), 4),
                    "high":        round(float(row.get("High", price)), 4),
                    "low":         round(float(row.get("Low", price)),  4),
                    "prev_close":  round(prev_close, 4),
                    "change_abs":  round(change, 4),
                    "change_pct":  round(change_pct, 3),
                    "volume":      int(row.get("Volume", 0) or 0),
                    "source":      "yfinance",
                    "timestamp":   Chronos.utc_now().isoformat(),
                }
            except Exception as e:
                logger.debug(f"yfinance row parse failed for {ticker}: {e}")
    except Exception as e:
        logger.warning(f"yfinance batch fetch failed: {e}")

    # Enrich with detailed info for smaller batches
    if len(tickers) <= 10:
        for ticker in tickers:
            if ticker not in results: continue
            try:
                info = yf.Ticker(ticker).fast_info
                results[ticker]["market_cap"]   = getattr(info, "market_cap", None)
                results[ticker]["pe_ratio"]     = getattr(info, "pe_ratio", None)
                results[ticker]["week_52_high"] = getattr(info, "year_high", None)
                results[ticker]["week_52_low"]  = getattr(info, "year_low", None)
                results[ticker]["currency"]     = getattr(info, "currency", "USD")
            except: pass

    return results


async def fetch_all_global_quotes() -> dict[str, dict]:
    """Fetch quotes for all tracked global tickers."""
    loop = asyncio.get_event_loop()
    all_tickers = []
    for tickers in GLOBAL_TICKERS.values():
        all_tickers.extend(tickers)
    all_tickers.extend(INDICES_TICKERS)
    all_tickers.extend(FOREX_TICKERS)
    all_tickers.extend(CRYPTO_TICKERS)

    # Deduplicate
    all_tickers = list(set(all_tickers))

    # Run yfinance in thread pool (it's synchronous)
    results = await loop.run_in_executor(None, fetch_yf_batch, all_tickers)
    return results


async def fetch_yf_candles(yf_ticker: str, period: str = "1y", interval: str = "1d") -> list[dict]:
    """Fetch historical OHLCV candles via yfinance."""
    loop = asyncio.get_event_loop()
    def _fetch():
        try:
            df = yf.download(yf_ticker, period=period, interval=interval, progress=False)
            candles = []
            for ts, row in df.iterrows():
                candles.append({
                    "time":   int(ts.timestamp()),
                    "open":   round(float(row["Open"]), 4),
                    "high":   round(float(row["High"]), 4),
                    "low":    round(float(row["Low"]),  4),
                    "close":  round(float(row["Close"]), 4),
                    "volume": int(row.get("Volume", 0) or 0),
                })
            return candles
        except Exception as e:
            logger.warning(f"Candle fetch failed for {yf_ticker}: {e}")
            return []
    return await loop.run_in_executor(None, _fetch)


async def fetch_yf_ticker_info(yf_ticker: str) -> dict:
    """Get full company/asset info from yfinance."""
    loop = asyncio.get_event_loop()
    def _fetch():
        try:
            t = yf.Ticker(yf_ticker)
            info = t.info
            return {
                "name":        info.get("longName") or info.get("shortName"),
                "description": info.get("longBusinessSummary", "")[:500],
                "sector":      info.get("sector"),
                "industry":    info.get("industry"),
                "country":     info.get("country"),
                "website":     info.get("website"),
                "employees":   info.get("fullTimeEmployees"),
                "market_cap":  info.get("marketCap"),
                "pe_ratio":    info.get("trailingPE"),
                "dividend_yield": info.get("dividendYield"),
                "beta":        info.get("beta"),
                "week_52_high":info.get("fiftyTwoWeekHigh"),
                "week_52_low": info.get("fiftyTwoWeekLow"),
                "avg_volume":  info.get("averageVolume"),
                "currency":    info.get("currency"),
                "exchange":    info.get("exchange"),
            }
        except Exception as e:
            logger.warning(f"Info fetch failed for {yf_ticker}: {e}")
            return {}
    return await loop.run_in_executor(None, _fetch)


# ── NEWS FETCHER ──────────────────────────────────────────────

async def fetch_global_financial_news() -> list[dict]:
    """Fetch financial news from NewsAPI (global) + African sources."""
    news_items = []

    # NewsAPI — global financial news
    if NEWS_API_KEY:
        try:
            async with httpx.AsyncClient(timeout=15) as client:
                for query in ["stock market", "Africa economy", "Nairobi Stock Exchange", "NSE Nigeria", "JSE South Africa"]:
                    resp = await client.get(
                        "https://newsapi.org/v2/everything",
                        params={
                            "q":         query,
                            "apiKey":    NEWS_API_KEY,
                            "language":  "en",
                            "sortBy":    "publishedAt",
                            "pageSize":  5,
                        },
                    )
                    if resp.status_code == 200:
                        for article in resp.json().get("articles", []):
                            if not article.get("title"): continue
                            news_items.append({
                                "headline":     article["title"],
                                "summary":      (article.get("description") or "")[:300],
                                "source":       article.get("source", {}).get("name", "Unknown"),
                                "url":          article.get("url"),
                                "image_url":    article.get("urlToImage"),
                                "sentiment_score": compute_sentiment(article["title"] + " " + (article.get("description") or "")),
                                "importance":   "high" if any(w in article["title"].lower() for w in ["crash", "surge", "record", "crisis", "rally"]) else "normal",
                                "published_at": article.get("publishedAt", Chronos.utc_now().isoformat()),
                                "countries":    detect_countries(article["title"]),
                            })
        except Exception as e:
            logger.warning(f"NewsAPI fetch failed: {e}")

    # DuckDuckGo fallback for African markets
    try:
        async with httpx.AsyncClient(timeout=15) as client:
            for query in ["NSE Kenya market today", "JSE South Africa stocks", "NGX Nigeria market", "African markets today"]:
                try:
                    resp = await client.get("http://localhost:8306/search", params={"q": query, "max_results": 3})
                    if resp.status_code == 200:
                        for r in resp.json().get("results", []):
                            if not r.get("title"): continue
                            news_items.append({
                                "headline":     r["title"],
                                "summary":      (r.get("body") or "")[:300],
                                "source":       "DuckDuckGo",
                                "url":          r.get("href"),
                                "sentiment_score": compute_sentiment(r.get("title", "")),
                                "importance":   "normal",
                                "published_at": Chronos.utc_now().isoformat(),
                                "countries":    detect_countries(r.get("title", "")),
                            })
                except: pass
    except Exception as e:
        logger.warning(f"DuckDuckGo news fetch failed: {e}")

    # Deduplicate by URL
    seen_urls = set()
    unique = []
    for item in news_items:
        url = item.get("url", "")
        if url and url not in seen_urls:
            seen_urls.add(url)
            unique.append(item)
        elif not url:
            unique.append(item)

    return unique[:50]


def compute_sentiment(text: str) -> float:
    t = text.lower()
    bullish = ["rise", "gain", "surge", "rally", "profit", "growth", "strong", "beat", "record high", "jump", "soar", "boost"]
    bearish = ["fall", "drop", "loss", "decline", "weak", "miss", "crash", "plunge", "concern", "risk", "sell-off", "low"]
    b = sum(1 for w in bullish if w in t)
    e = sum(1 for w in bearish if w in t)
    total = b + e
    return round((b - e) / total, 3) if total else 0.0

def detect_countries(text: str) -> list[str]:
    t = text.lower()
    mapping = {"kenya": "KE", "nigeria": "NG", "south africa": "ZA", "ghana": "GH",
               "egypt": "EG", "tanzania": "TZ", "uganda": "UG", "morocco": "MA",
               "ethiopia": "ET", "rwanda": "RW", "usa": "US", "america": "US",
               "uk": "GB", "britain": "GB", "japan": "JP", "china": "CN",
               "india": "IN", "australia": "AU", "germany": "DE", "france": "FR"}
    return [v for k, v in mapping.items() if k in t]


# ── BACKGROUND REFRESH ────────────────────────────────────────

async def global_price_refresh_loop():
    global _quotes, _news
    logger.info("Starting global market data refresh loop")
    while True:
        try:
            open_exchanges = get_open_exchanges()
            logger.info(f"Open exchanges: {open_exchanges or ['none']}")

            # Fetch all global quotes
            fresh_quotes = await fetch_all_global_quotes()
            _quotes.update(fresh_quotes)
            _last_refresh["quotes"] = Chronos.utc_now()

            # Determine sleep interval based on whether any exchange is open
            any_open   = len(open_exchanges) > 0
            crypto_interval = 60    # Crypto refreshes every minute always
            equity_interval = 30 if any_open else 300

            # Broadcast to WebSocket clients
            await ws_manager.broadcast({
                "type":            "price_update",
                "data":            _quotes,
                "open_exchanges":  open_exchanges,
                "timestamp":       datetime.now(timezone.utc).isoformat(),
            })

            # Publish to Kafka
            try:
                from confluent_kafka import Producer
                p = Producer({"bootstrap.servers": os.getenv("KAFKA_BROKERS", "localhost:9092")})
                p.produce("senti.market_prices", json.dumps({"quotes": _quotes, "exchanges": open_exchanges}).encode())
                p.flush(timeout=2)
            except Exception: pass

            await asyncio.sleep(equity_interval)

        except Exception as e:
            logger.error(f"Price refresh error: {e}")
            await asyncio.sleep(60)


async def news_refresh_loop():
    global _news
    while True:
        try:
            fresh_news = await fetch_global_financial_news()
            _news = fresh_news
            _last_refresh["news"] = datetime.now(timezone.utc)
            await asyncio.sleep(300)   # Every 5 minutes
        except Exception as e:
            logger.error(f"News refresh error: {e}")
            await asyncio.sleep(120)


@app.on_event("startup")
async def startup():
    asyncio.create_task(global_price_refresh_loop())
    asyncio.create_task(news_refresh_loop())
    logger.info("Senti Global Markets worker started — covering 60+ exchanges")


# ── WEBSOCKET ─────────────────────────────────────────────────

@app.websocket("/ws/markets")
async def ws_markets(ws: WebSocket):
    await ws_manager.connect(ws)
    try:
        if _quotes:
            await ws.send_json({
                "type":            "snapshot",
                "data":            _quotes,
                "open_exchanges":  get_open_exchanges(),
                "exchange_clock":  get_exchange_clock(),
            })
        while True:
            msg = await ws.receive_text()
            try:
                payload = json.loads(msg)
                if payload.get("type") == "subscribe":
                    tickers = payload.get("tickers", [])
                    subset  = {t: _quotes[t] for t in tickers if t in _quotes}
                    await ws.send_json({"type": "subscribed", "data": subset})
            except: pass
    except WebSocketDisconnect:
        ws_manager.disconnect(ws)


# ── REST API ──────────────────────────────────────────────────

@app.get("/markets/exchanges")
async def get_exchanges():
    result = []
    for ex_id, ex in EXCHANGES.items():
        result.append({
            "exchange_id":  ex_id,
            "name":         ex["name"],
            "country":      ex["country"],
            "currency":     ex["currency"],
            "is_open":      is_exchange_open(ex_id),
            "local_time":   get_exchange_local_time(ex_id),
            "is_african":   ex.get("african", False),
            "hours":        f"{ex['open']} – {ex['close']}",
        })
    return {"exchanges": result}


def get_exchange_clock() -> list[dict]:
    clock = []
    for ex_id, ex in EXCHANGES.items():
        clock.append({
            "exchange_id": ex_id,
            "name":        ex["name"],
            "country":     ex["country"],
            "is_open":     is_exchange_open(ex_id),
            "local_time":  get_exchange_local_time(ex_id),
            "is_african":  ex.get("african", False),
        })
    return sorted(clock, key=lambda x: (not x["is_african"], not x["is_open"]))


@app.get("/markets/clock")
async def exchange_clock():
    return {"clock": get_exchange_clock(), "utc_now": datetime.now(timezone.utc).isoformat()}


@app.get("/markets/quotes")
async def get_all_quotes(exchange: Optional[str] = None, asset_class: Optional[str] = None):
    quotes = list(_quotes.values())
    if exchange:
        ex_tickers = set(GLOBAL_TICKERS.get(exchange, []))
        quotes = [q for q in quotes if q["yf_ticker"] in ex_tickers]
    if asset_class:
        crypto  = set(CRYPTO_TICKERS)
        forex   = set(FOREX_TICKERS)
        indices = set(INDICES_TICKERS)
        if asset_class == "crypto":   quotes = [q for q in quotes if q["yf_ticker"] in crypto]
        elif asset_class == "forex":  quotes = [q for q in quotes if q["yf_ticker"] in forex]
        elif asset_class == "index":  quotes = [q for q in quotes if q["yf_ticker"] in indices]
        else:                         quotes = [q for q in quotes if q["yf_ticker"] not in crypto | forex | indices]
    return {"quotes": quotes, "count": len(quotes), "open_exchanges": get_open_exchanges()}


@app.get("/markets/quote/{yf_ticker:path}")
async def get_quote(yf_ticker: str):
    yf_ticker = yf_ticker.upper()
    if yf_ticker in _quotes:
        return _quotes[yf_ticker]
    # On-demand fetch
    loop = asyncio.get_event_loop()
    result = await loop.run_in_executor(None, fetch_yf_batch, [yf_ticker])
    if yf_ticker in result:
        _quotes[yf_ticker] = result[yf_ticker]
        return result[yf_ticker]
    return {"error": "Symbol not found", "yf_ticker": yf_ticker}


@app.get("/markets/info/{yf_ticker:path}")
async def get_ticker_info(yf_ticker: str):
    return await fetch_yf_ticker_info(yf_ticker.upper())


@app.get("/markets/candles/{yf_ticker:path}")
async def get_candles(yf_ticker: str, period: str = "1y", interval: str = "1d"):
    candles = await fetch_yf_candles(yf_ticker.upper(), period, interval)
    return {"yf_ticker": yf_ticker.upper(), "period": period, "interval": interval, "candles": candles, "count": len(candles)}


@app.get("/markets/movers")
async def get_movers(exchange: Optional[str] = None, limit: int = 5):
    quotes = list(_quotes.values())
    if exchange:
        ex_tickers = set(GLOBAL_TICKERS.get(exchange, []))
        quotes = [q for q in quotes if q["yf_ticker"] in ex_tickers]
    # Exclude forex/crypto from movers
    forex_crypto = set(FOREX_TICKERS) | set(CRYPTO_TICKERS) | set(INDICES_TICKERS)
    quotes = [q for q in quotes if q["yf_ticker"] not in forex_crypto]
    gainers = sorted(quotes, key=lambda q: q.get("change_pct", 0), reverse=True)[:limit]
    losers  = sorted(quotes, key=lambda q: q.get("change_pct", 0))[:limit]
    return {"gainers": gainers, "losers": losers}


@app.get("/markets/search")
async def search_symbols(q: str, limit: int = 12):
    q_upper = q.upper()
    results = []

    # Search cached quotes
    for yf_ticker, quote in _quotes.items():
        ticker = quote.get("ticker", "")
        if q_upper in yf_ticker or q_upper in ticker.upper():
            results.append({**quote, "match_type": "ticker"})

    # If not enough results, try yfinance search

    if len(results) < limit:
        loop = asyncio.get_event_loop()
        def _yf_search():
            try:
                s = yf.Search(q)
                return s.quotes
            except Exception:
                return []
        
        yf_results = await loop.run_in_executor(None, _yf_search)
        for r in yf_results:
            symbol = r.get("symbol")
            if symbol and symbol not in [res["yf_ticker"] for res in results]:
                results.append({
                    "yf_ticker": symbol,
                    "ticker": symbol.split(".")[0],
                    "name": r.get("longname") or r.get("shortname") or symbol,
                    "price": 0.0,
                    "change_pct": 0.0,
                    "match_type": "yfinance"
                })
                if len(results) >= limit:
                    break

    return {"results": results[:limit], "count": len(results[:limit])}


if __name__ == "__main__":
    import uvicorn
    uvicorn.run(app, host="0.0.0.0", port=8315)
