# senti_ml/markets/sources/source_registry.py
# Source registry — manages all adapters, routing, fallback, quality

import logging, asyncio
from typing import Optional
from datetime import datetime
from .base import MarketDataSource, OHLCV, NewsItem, MacroPoint
from .yfinance_source  import YFinanceSource
from .fred_source      import FREDSource
from .news_source      import NewsAPISource
from .finnhub_source   import FinnhubSource

logger = logging.getLogger("markets.source_registry")


class SourceRegistry:
    """
    Central registry for all market data sources.
    Handles: routing, fallback, health monitoring, quality scoring.
    Rule: always prefer highest-quality source. Fall back gracefully.
    """

    def __init__(self):
        self.sources: dict[str, MarketDataSource] = {}
        self._init_sources()

    def _init_sources(self):
        self.sources = {
            "yfinance":  YFinanceSource(),
            "fred":      FREDSource(),
            "newsapi":   NewsAPISource(),
            "finnhub":   FinnhubSource(),
        }

    # ── PRICE DATA ────────────────────────────────────────────────

    async def fetch_ohlcv(
        self, symbol: str, timeframe: str, start: datetime, end: datetime
    ) -> list[OHLCV]:
        """Route OHLCV requests. yfinance is primary for all assets."""
        source = self.sources.get("yfinance")
        if not source:
            return []
        data = await source.fetch_ohlcv(symbol, timeframe, start, end)
        if data:
            return data
        logger.warning(f"No OHLCV data from yfinance for {symbol}")
        return []

    async def fetch_multi_latest(self, symbols: list[str]) -> dict[str, float]:
        """Fetch latest prices for multiple symbols."""
        yf = self.sources.get("yfinance")
        if isinstance(yf, YFinanceSource):
            return await yf.fetch_multi_latest(symbols)
        return {}

    # ── FUNDAMENTALS ──────────────────────────────────────────────

    async def fetch_fundamentals(self, symbol: str):
        yf = self.sources.get("yfinance")
        if yf:
            return await yf.fetch_fundamentals(symbol)
        return None

    # ── MACRO DATA ────────────────────────────────────────────────

    async def fetch_macro(
        self, series_ids: list[str] = None, start_date: str = "2020-01-01"
    ) -> list[MacroPoint]:
        fred = self.sources.get("fred")
        if isinstance(fred, FREDSource):
            return await fred.fetch_macro(series_ids, start_date)
        return []

    # ── NEWS ──────────────────────────────────────────────────────

    async def fetch_news(self, query: str, symbol: str = None, limit: int = 20) -> list[NewsItem]:
        """Fetch news from multiple sources, deduplicate, rank."""
        results = []

        # NewsAPI for broad queries
        newsapi = self.sources.get("newsapi")
        if newsapi:
            items = await newsapi.fetch_news(query, limit)
            results.extend(items)

        # Finnhub for symbol-specific news
        if symbol:
            finnhub = self.sources.get("finnhub")
            if finnhub:
                items = await finnhub.fetch_news(symbol, limit=10)
                results.extend(items)

        # Deduplicate by headline similarity
        seen_headlines = set()
        unique = []
        for item in sorted(results, key=lambda x: x.published_at, reverse=True):
            key = item.headline[:80].lower()
            if key not in seen_headlines:
                seen_headlines.add(key)
                unique.append(item)

        return unique[:limit]

    # ── EVENTS ────────────────────────────────────────────────────

    async def fetch_earnings_calendar(
        self, from_date: str, to_date: str
    ) -> list[dict]:
        finnhub = self.sources.get("finnhub")
        if isinstance(finnhub, FinnhubSource):
            return await finnhub.fetch_earnings_calendar(from_date, to_date)
        return []

    async def fetch_economic_calendar(self) -> list[dict]:
        finnhub = self.sources.get("finnhub")
        if isinstance(finnhub, FinnhubSource):
            return await finnhub.fetch_economic_calendar()
        return []

    # ── HEALTH ────────────────────────────────────────────────────

    async def health_check(self) -> dict[str, bool]:
        results = {}
        for name, source in self.sources.items():
            try:
                results[name] = await asyncio.wait_for(source.test_connection(), timeout=10)
            except Exception:
                results[name] = False
        return results
