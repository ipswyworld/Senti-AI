# senti_ml/markets/sources/twelvedata_source.py
# Twelve Data — licensed, production-grade REST + WS provider for
# equities/forex/crypto/ETFs/indices. Added specifically to close a real
# reliability/legal gap: prior to this file, core/api's equities/forex
# quote path ran entirely on yfinance, an unofficial scraper against
# Yahoo's undocumented internal endpoints, not a licensed API - a real
# risk for production financial traffic (both "Yahoo can and does break
# this without notice" and "this isn't a data license that covers
# redistribution to paying users"). Twelve Data is a real, documented,
# licensed REST + WebSocket market data API (https://twelvedata.com).
#
# Honest scope: this adapter is real and callable, but requires
# TWELVEDATA_API_KEY to be set - absent that, test_connection() (and
# every fetch_*) fails closed (returns False / empty / None), matching
# the existing health_check() pattern of every other source in this
# package. No fabricated data is ever returned.

import logging, os
from datetime import datetime, timezone
from typing import Optional
import httpx
from .base import MarketDataSource, OHLCV, FundamentalData

logger = logging.getLogger("markets.twelvedata")

TWELVEDATA_BASE = "https://api.twelvedata.com"

# Twelve Data's own interval vocabulary — distinct from yfinance's, hence
# a dedicated map rather than reusing yfinance_source.py's TIMEFRAME_MAP.
TIMEFRAME_MAP = {
    "1m": "1min", "5m": "5min", "15m": "15min", "30m": "30min",
    "1h": "1h", "4h": "4h", "1d": "1day", "1w": "1week", "1mo": "1month",
}


class TwelveDataSource(MarketDataSource):
    """
    Twelve Data adapter — licensed primary source for equities/forex
    price data (promoted ahead of yfinance in source_registry.py's
    routing; yfinance remains as an explicit fallback for when no API
    key is configured or a Twelve Data call fails).
    Covers: equities, ETFs, indices, forex, crypto.
    """

    @property
    def name(self) -> str:        return "twelvedata"
    @property
    def source_type(self) -> str: return "price"

    def __init__(self):
        super().__init__()
        self.api_key = os.environ.get("TWELVEDATA_API_KEY", "")
        self.client  = httpx.AsyncClient(timeout=15, base_url=TWELVEDATA_BASE)

    def _configured(self) -> bool:
        return bool(self.api_key)

    def _params(self, extra: Optional[dict] = None) -> dict:
        p = {"apikey": self.api_key}
        if extra:
            p.update(extra)
        return p

    async def test_connection(self) -> bool:
        if not self._configured():
            # Honest "not configured" behaviour — no key means no real
            # connection can be tested, so report unhealthy rather than
            # crash or fabricate a success.
            return False
        try:
            resp = await self.client.get("/price", params=self._params({"symbol": "AAPL"}))
            if resp.status_code != 200:
                return False
            data = resp.json()
            # Twelve Data returns HTTP 200 with a JSON error body
            # (`{"status": "error", ...}`) for bad/expired keys rather
            # than a 4xx — must check the payload, not just the status.
            return data.get("status") != "error" and "price" in data
        except Exception as e:
            logger.error(f"Twelve Data connection test failed: {e}")
            return False

    async def fetch_latest_price(self, symbol: str) -> Optional[float]:
        if not self._configured():
            logger.warning(f"Twelve Data latest price skipped [{symbol}]: TWELVEDATA_API_KEY not set")
            return None
        try:
            resp = await self.client.get("/price", params=self._params({"symbol": symbol}))
            if resp.status_code != 200:
                return None
            data = resp.json()
            if data.get("status") == "error" or "price" not in data:
                logger.warning(f"Twelve Data latest price error [{symbol}]: {data.get('message', data)}")
                return None
            return float(data["price"])
        except Exception as e:
            logger.error(f"Twelve Data latest price failed [{symbol}]: {e}")
            return None

    async def fetch_multi_latest(self, symbols: list[str]) -> dict[str, float]:
        """Twelve Data supports comma-joined multi-symbol /price calls
        directly - one HTTP call for the whole batch."""
        if not self._configured() or not symbols:
            return {}
        try:
            joined = ",".join(symbols)
            resp = await self.client.get("/price", params=self._params({"symbol": joined}))
            if resp.status_code != 200:
                return {}
            data = resp.json()
            result: dict[str, float] = {}
            if len(symbols) == 1:
                # Single-symbol response shape is a flat {"price": "..."} object,
                # not keyed by symbol.
                if data.get("status") != "error" and "price" in data:
                    result[symbols[0]] = float(data["price"])
                return result
            for sym, payload in data.items():
                if isinstance(payload, dict) and payload.get("status") != "error" and "price" in payload:
                    try:
                        result[sym] = float(payload["price"])
                    except (TypeError, ValueError):
                        pass
            return result
        except Exception as e:
            logger.error(f"Twelve Data multi-latest failed: {e}")
            return {}

    async def fetch_ohlcv(
        self,
        symbol:    str,
        timeframe: str,
        start:     datetime,
        end:       datetime,
    ) -> list[OHLCV]:
        if not self._configured():
            logger.warning(f"Twelve Data OHLCV skipped [{symbol}]: TWELVEDATA_API_KEY not set")
            return []
        interval = TIMEFRAME_MAP.get(timeframe, "1day")
        try:
            resp = await self.client.get("/time_series", params=self._params({
                "symbol":     symbol,
                "interval":   interval,
                "start_date": start.strftime("%Y-%m-%d %H:%M:%S"),
                "end_date":   end.strftime("%Y-%m-%d %H:%M:%S"),
                "order":      "ASC",
            }))
            if resp.status_code != 200:
                return []
            data = resp.json()
            if data.get("status") == "error":
                logger.warning(f"Twelve Data OHLCV error [{symbol}]: {data.get('message', data)}")
                return []
            values = data.get("values") or []
            result = []
            for row in values:
                try:
                    result.append(OHLCV(
                        symbol    = symbol,
                        ts        = datetime.strptime(
                                        row["datetime"],
                                        "%Y-%m-%d %H:%M:%S" if len(row["datetime"]) > 10 else "%Y-%m-%d",
                                    ).replace(tzinfo=timezone.utc),
                        open      = float(row["open"]),
                        high      = float(row["high"]),
                        low       = float(row["low"]),
                        close     = float(row["close"]),
                        volume    = float(row.get("volume") or 0.0),
                        adj_close = float(row["close"]),
                        source    = "twelvedata",
                    ))
                except (KeyError, ValueError) as row_err:
                    logger.warning(f"Twelve Data OHLCV row skipped [{symbol}]: {row_err}")
            return result
        except Exception as e:
            logger.error(f"Twelve Data OHLCV failed [{symbol}]: {e}")
            return []

    async def fetch_fundamentals(self, symbol: str) -> Optional[FundamentalData]:
        if not self._configured():
            return None
        try:
            resp = await self.client.get("/statistics", params=self._params({"symbol": symbol}))
            if resp.status_code != 200:
                return None
            data = resp.json()
            if data.get("status") == "error":
                return None
            stats = data.get("statistics", {})
            valuations = stats.get("valuations_metrics", {}) if isinstance(stats, dict) else {}
            financials = stats.get("financials", {}) if isinstance(stats, dict) else {}
            income = financials.get("income_statement", {}) if isinstance(financials, dict) else {}
            return FundamentalData(
                symbol       = symbol,
                period       = "annual",
                period_date  = datetime.now(timezone.utc),
                revenue      = income.get("revenue_ttm"),
                net_income   = income.get("net_income_ttm"),
                eps          = valuations.get("forward_pe"),
                pe_ratio     = valuations.get("trailing_pe"),
                pb_ratio     = valuations.get("price_to_book_mrq"),
                source       = "twelvedata",
            )
        except Exception as e:
            logger.error(f"Twelve Data fundamentals failed [{symbol}]: {e}")
            return None
