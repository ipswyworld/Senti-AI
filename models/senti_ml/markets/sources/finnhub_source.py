# senti_ml/markets/sources/finnhub_source.py
# Finnhub free tier — earnings calendar, basic fundamentals, news

import logging, os
from datetime import datetime, timezone
from typing import Optional
import httpx
from .base import MarketDataSource, NewsItem

logger = logging.getLogger("markets.finnhub")

FINNHUB_BASE = "https://finnhub.io/api/v1"


class FinnhubSource(MarketDataSource):
    """
    Finnhub free tier adapter.
    Provides: earnings calendar, company news, basic quotes, economic calendar.
    """

    @property
    def name(self) -> str:        return "finnhub"
    @property
    def source_type(self) -> str: return "fundamental"

    def __init__(self):
        super().__init__()
        self.token  = os.getenv("FINNHUB_TOKEN", "")
        self.client = httpx.AsyncClient(timeout=15, base_url=FINNHUB_BASE)

    def _params(self, extra: dict = None) -> dict:
        p = {"token": self.token}
        if extra: p.update(extra)
        return p

    async def test_connection(self) -> bool:
        try:
            resp = await self.client.get("/quote", params=self._params({"symbol":"AAPL"}))
            return resp.status_code == 200
        except Exception:
            return False

    async def fetch_news(self, symbol: str, limit: int = 10) -> list[NewsItem]:
        try:
            resp = await self.client.get(
                "/company-news",
                params=self._params({"symbol":symbol,"from":"2024-01-01","to":"2030-01-01"}),
            )
            if resp.status_code != 200:
                return []
            articles = resp.json()[:limit]
            return [NewsItem(
                headline    = a.get("headline",""),
                published_at= datetime.fromtimestamp(a.get("datetime",0), tz=timezone.utc),
                url         = a.get("url"),
                summary     = a.get("summary","")[:300],
                source_name = a.get("source"),
                symbols     = [symbol],
                source      = "finnhub",
            ) for a in articles]
        except Exception as e:
            logger.error(f"Finnhub news failed [{symbol}]: {e}")
            return []

    async def fetch_earnings_calendar(
        self, from_date: str, to_date: str
    ) -> list[dict]:
        try:
            resp = await self.client.get(
                "/calendar/earnings",
                params=self._params({"from":from_date,"to":to_date}),
            )
            if resp.status_code != 200:
                return []
            return resp.json().get("earningsCalendar", [])
        except Exception as e:
            logger.error(f"Finnhub earnings calendar failed: {e}")
            return []

    async def fetch_economic_calendar(self) -> list[dict]:
        try:
            resp = await self.client.get(
                "/calendar/economic",
                params=self._params(),
            )
            return resp.json().get("economicCalendar", []) if resp.status_code == 200 else []
        except Exception as e:
            logger.error(f"Finnhub economic calendar failed: {e}")
            return []

    async def fetch_quote(self, symbol: str) -> Optional[dict]:
        try:
            resp = await self.client.get("/quote", params=self._params({"symbol":symbol}))
            return resp.json() if resp.status_code == 200 else None
        except Exception as e:
            logger.error(f"Finnhub quote failed [{symbol}]: {e}")
            return None
