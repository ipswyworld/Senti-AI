# senti_ml/markets/sources/coingecko_source.py
#
# Real gap this closes: despite fee/formulas/crypto/, agents/crypto/, and
# SENTI_TODO.md itself naming "CoinGecko" as an existing source, no crypto
# price source exists anywhere in this codebase before this file -
# yfinance nominally supports some crypto tickers but CoinGecko is the
# actual named, purpose-built source for it (thousands of coins, no
# scraping-adjacent rate limits, real market-cap/volume data yfinance
# doesn't reliably expose for crypto). Uses CoinGecko's free public API -
# no API key required for the endpoints this uses, so test_connection()
# genuinely works without credentials configured.

import asyncio, logging
from datetime import datetime, timezone
from typing import Optional

import httpx

from .base import MarketDataSource, OHLCV
from .symbol_registry import CRYPTO_TICKER_TO_COINGECKO_ID

logger = logging.getLogger("markets.coingecko")

BASE_URL = "https://api.coingecko.com/api/v3"


class CoinGeckoSource(MarketDataSource):
    """CoinGecko adapter - primary source for crypto price/market data.
    Free-tier public API: no key required, rate-limited (~10-30 calls/min
    depending on CoinGecko's current free-tier policy) - callers fetching
    many symbols should batch via fetch_multi_latest rather than looping
    fetch_latest_price, which this class's own methods already do."""

    def __init__(self):
        super().__init__()
        self._client = httpx.AsyncClient(base_url=BASE_URL, timeout=15.0)

    @property
    def name(self) -> str:
        return "coingecko"

    @property
    def source_type(self) -> str:
        return "price"

    async def test_connection(self) -> bool:
        try:
            resp = await self._client.get("/ping")
            return resp.status_code == 200
        except Exception:
            return False

    def _resolve_id(self, symbol: str) -> Optional[str]:
        return CRYPTO_TICKER_TO_COINGECKO_ID.get(symbol.upper())

    async def fetch_latest_price(self, symbol: str) -> Optional[float]:
        coin_id = self._resolve_id(symbol)
        if not coin_id:
            self.logger.warning(f"no known CoinGecko ID for ticker '{symbol}' - not in symbol_registry's mapping")
            return None
        try:
            resp = await self._client.get("/simple/price", params={"ids": coin_id, "vs_currencies": "usd"})
            resp.raise_for_status()
            data = resp.json()
            price = data.get(coin_id, {}).get("usd")
            return float(price) if price is not None else None
        except Exception as e:
            self.logger.error(f"CoinGecko latest price failed [{symbol}]: {e}")
            return None

    async def fetch_multi_latest(self, symbols: list[str]) -> dict[str, float]:
        """Batch fetch - a single request for every resolvable symbol,
        matching yfinance_source.py's own fetch_multi_latest efficiency
        pattern rather than N sequential calls."""
        id_to_symbol = {}
        for sym in symbols:
            coin_id = self._resolve_id(sym)
            if coin_id:
                id_to_symbol[coin_id] = sym
            else:
                self.logger.warning(f"no known CoinGecko ID for ticker '{sym}' - skipped")

        if not id_to_symbol:
            return {}

        try:
            resp = await self._client.get(
                "/simple/price",
                params={"ids": ",".join(id_to_symbol.keys()), "vs_currencies": "usd"},
            )
            resp.raise_for_status()
            data = resp.json()
            result = {}
            for coin_id, sym in id_to_symbol.items():
                price = data.get(coin_id, {}).get("usd")
                if price is not None:
                    result[sym] = float(price)
            return result
        except Exception as e:
            self.logger.error(f"CoinGecko multi-latest failed: {e}")
            return {}

    async def fetch_ohlcv(self, symbol: str, timeframe: str, start: datetime, end: datetime) -> list[OHLCV]:
        """CoinGecko's free-tier /market_chart/range endpoint returns
        (timestamp, price) pairs, not true OHLC bars - honestly reflected
        here by setting open=high=low=close to the same sampled price
        rather than fabricating a spread that doesn't exist in the free
        tier's data. A paid CoinGecko plan (OHLC endpoint) would give real
        bars; this is what the free tier actually provides."""
        coin_id = self._resolve_id(symbol)
        if not coin_id:
            self.logger.warning(f"no known CoinGecko ID for ticker '{symbol}'")
            return []
        try:
            resp = await self._client.get(
                f"/coins/{coin_id}/market_chart/range",
                params={
                    "vs_currency": "usd",
                    "from": int(start.replace(tzinfo=timezone.utc).timestamp()),
                    "to":   int(end.replace(tzinfo=timezone.utc).timestamp()),
                },
            )
            resp.raise_for_status()
            data = resp.json()
            prices = data.get("prices", [])
            volumes = dict(data.get("total_volumes", []))

            result = []
            for ts_ms, price in prices:
                ts = datetime.fromtimestamp(ts_ms / 1000, tz=timezone.utc)
                result.append(OHLCV(
                    symbol=symbol, ts=ts,
                    open=float(price), high=float(price), low=float(price), close=float(price),
                    volume=float(volumes.get(ts_ms, 0.0)),
                    adj_close=float(price),
                    source="coingecko",
                ))
            return result
        except Exception as e:
            self.logger.error(f"CoinGecko OHLCV failed [{symbol}]: {e}")
            return []

    async def fetch_market_data(self, symbol: str) -> Optional[dict]:
        """Market-cap/volume/supply data yfinance doesn't reliably expose
        for crypto - this is genuinely CoinGecko-specific value, not a
        duplicate of what fetch_latest_price already provides."""
        coin_id = self._resolve_id(symbol)
        if not coin_id:
            return None
        try:
            resp = await self._client.get(f"/coins/{coin_id}", params={
                "localization": "false", "tickers": "false",
                "community_data": "false", "developer_data": "false",
            })
            resp.raise_for_status()
            data = resp.json()
            market = data.get("market_data", {})
            return {
                "symbol":            symbol,
                "market_cap_usd":    market.get("market_cap", {}).get("usd"),
                "total_volume_usd":  market.get("total_volume", {}).get("usd"),
                "circulating_supply": market.get("circulating_supply"),
                "total_supply":      market.get("total_supply"),
                "ath_usd":           market.get("ath", {}).get("usd"),
                "price_change_pct_24h": market.get("price_change_percentage_24h"),
            }
        except Exception as e:
            self.logger.error(f"CoinGecko market data failed [{symbol}]: {e}")
            return None

    async def aclose(self):
        await self._client.aclose()
