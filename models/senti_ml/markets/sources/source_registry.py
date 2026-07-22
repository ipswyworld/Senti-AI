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
from .coingecko_source import CoinGeckoSource
from .twelvedata_source import TwelveDataSource
from .symbol_registry  import classify_asset, AssetClass
from .provenance       import score_provenance, ProvenanceRecord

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
            # Twelve Data is registered first and is the real primary for
            # equities/forex (see fetch_ohlcv/fetch_multi_latest routing
            # below) - a licensed, documented provider, unlike yfinance
            # (an unofficial Yahoo scraper). Fails closed to `yfinance`
            # whenever TWELVEDATA_API_KEY isn't set or a call errors, so
            # this registration is safe with no key configured yet.
            "twelvedata": TwelveDataSource(),
            "yfinance":  YFinanceSource(),
            "fred":      FREDSource(),
            "newsapi":   NewsAPISource(),
            "finnhub":   FinnhubSource(),
            "coingecko": CoinGeckoSource(),
        }

    # ── PRICE DATA ────────────────────────────────────────────────

    async def fetch_ohlcv(
        self, symbol: str, timeframe: str, start: datetime, end: datetime
    ) -> list[OHLCV]:
        """Route OHLCV requests by asset class: crypto goes to CoinGecko
        (yfinance's crypto coverage is inconsistent and CoinGecko is the
        purpose-built source for it). Equities/forex/ETFs/indices now
        route to Twelve Data first (licensed primary - real gap fix,
        production traffic was previously 100% dependent on yfinance, an
        unofficial scraper with no data license), falling back to
        yfinance only when Twelve Data has no key configured or its call
        comes back empty."""
        asset_class = classify_asset(symbol)
        if asset_class == AssetClass.CRYPTO:
            coingecko = self.sources.get("coingecko")
            if coingecko:
                data = await coingecko.fetch_ohlcv(symbol, timeframe, start, end)
                if data:
                    return data
                logger.warning(f"No OHLCV data from coingecko for crypto symbol {symbol}")
            # fall through to yfinance as a last resort even for crypto -
            # some crypto tickers (e.g. major pairs) do resolve there too

        twelvedata = self.sources.get("twelvedata")
        if isinstance(twelvedata, TwelveDataSource) and twelvedata._configured():
            data = await twelvedata.fetch_ohlcv(symbol, timeframe, start, end)
            if data:
                return data
            logger.warning(f"No OHLCV data from twelvedata for {symbol}, falling back to yfinance")

        # Fallback source — used when Twelve Data has no key configured
        # yet, or its call returned nothing.
        source = self.sources.get("yfinance")
        if not source:
            return []
        data = await source.fetch_ohlcv(symbol, timeframe, start, end)
        if data:
            return data
        logger.warning(f"No OHLCV data from yfinance for {symbol}")
        return []

    async def fetch_multi_latest(self, symbols: list[str]) -> dict[str, float]:
        """Fetch latest prices for multiple symbols, split by asset class:
        crypto goes to CoinGecko; everything else tries Twelve Data first
        (licensed primary), falling back to yfinance per-symbol for
        anything Twelve Data didn't return (no key configured, or a
        symbol it doesn't cover) - never a single blended call, since
        that would silently drop tickers any one source can't price."""
        crypto_symbols = [s for s in symbols if classify_asset(s) == AssetClass.CRYPTO]
        other_symbols  = [s for s in symbols if s not in crypto_symbols]

        results: dict[str, float] = {}

        if other_symbols:
            twelvedata = self.sources.get("twelvedata")
            remaining = list(other_symbols)
            if isinstance(twelvedata, TwelveDataSource) and twelvedata._configured():
                td_results = await twelvedata.fetch_multi_latest(other_symbols)
                results.update(td_results)
                remaining = [s for s in other_symbols if s not in td_results]

            if remaining:
                yf = self.sources.get("yfinance")
                if isinstance(yf, YFinanceSource):
                    results.update(await yf.fetch_multi_latest(remaining))

        if crypto_symbols:
            cg = self.sources.get("coingecko")
            if isinstance(cg, CoinGeckoSource):
                results.update(await cg.fetch_multi_latest(crypto_symbols))

        return results

    async def fetch_corporate_actions(self, symbol: str) -> dict:
        """Dividend/split history for `symbol`. Wires
        yfinance_source.py's existing fetch_corporate_actions (real,
        already implemented, but never routed through the registry
        before this) - not reimplemented here."""
        yf = self.sources.get("yfinance")
        if isinstance(yf, YFinanceSource) and hasattr(yf, "fetch_corporate_actions"):
            return await yf.fetch_corporate_actions(symbol)
        return {"dividends": {}, "splits": {}}

    async def fetch_ohlcv_with_provenance(
        self, symbol: str, timeframe: str, start: datetime, end: datetime
    ) -> tuple[list[OHLCV], ProvenanceRecord]:
        """Same as fetch_ohlcv, but also returns a provenance/quality
        assessment of the most recent bar - the real "freshness/provenance
        scoring on every feed" meta-capability Track 2's own Markets spec
        calls for, applied at the point of use rather than left as a
        theoretical module nothing calls."""
        data = await self.fetch_ohlcv(symbol, timeframe, start, end)
        if not data:
            record = score_provenance(source="none", source_type="price", data_timestamp=None)
            return data, record

        latest = max(data, key=lambda bar: bar.ts)
        record = score_provenance(source=latest.source, source_type="price", data_timestamp=latest.ts)
        return data, record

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
