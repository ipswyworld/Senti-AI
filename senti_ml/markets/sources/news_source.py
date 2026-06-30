# senti_ml/markets/sources/news_source.py
# Multi-source news adapter with NLP processing

import asyncio, logging, re, os
from datetime import datetime, timezone
from typing import Optional
import httpx
from .base import MarketDataSource, NewsItem

logger = logging.getLogger("markets.news")


class NewsAPISource(MarketDataSource):

    @property
    def name(self) -> str:        return "newsapi"
    @property
    def source_type(self) -> str: return "news"

    def __init__(self):
        super().__init__()
        self.api_key = os.getenv("NEWSAPI_KEY", "")
        self.client  = httpx.AsyncClient(timeout=15)

    async def test_connection(self) -> bool:
        try:
            resp = await self.client.get(
                "https://newsapi.org/v2/top-headlines",
                params={"category":"business","pageSize":1,"apiKey":self.api_key},
            )
            return resp.status_code == 200
        except Exception:
            return False

    async def fetch_news(self, query: str, limit: int = 20) -> list[NewsItem]:
        try:
            resp = await self.client.get(
                "https://newsapi.org/v2/everything",
                params={
                    "q":        query,
                    "language": "en",
                    "sortBy":   "publishedAt",
                    "pageSize": min(limit, 100),
                    "apiKey":   self.api_key,
                },
            )
            if resp.status_code != 200:
                return []

            articles = resp.json().get("articles", [])
            results  = []
            for a in articles:
                try:
                    results.append(NewsItem(
                        headline     = a.get("title", ""),
                        published_at = datetime.fromisoformat(
                            a.get("publishedAt", "").replace("Z", "+00:00")
                        ),
                        url          = a.get("url"),
                        summary      = a.get("description") or a.get("content", "")[:300],
                        source_name  = a.get("source", {}).get("name"),
                        symbols      = extract_tickers_from_text(a.get("title","") + " " + (a.get("description") or "")),
                        source       = "newsapi",
                    ))
                except Exception:
                    continue
            return results
        except Exception as e:
            logger.error(f"NewsAPI failed [{query}]: {e}")
            return []


def extract_tickers_from_text(text: str) -> list[str]:
    """Extract likely stock tickers from text (heuristic)."""
    # Match patterns like $AAPL, (AAPL), or standalone uppercase 2-5 char words
    patterns = [
        r'\$([A-Z]{1,5})\b',
        r'\b([A-Z]{2,5})\b',
    ]
    found   = set()
    for pattern in patterns:
        matches = re.findall(pattern, text)
        found.update(matches)

    # Filter common non-ticker uppercase words
    common_words = {"THE","AND","FOR","ARE","BUT","NOT","YOU","ALL","CAN","HER",
                    "WAS","ONE","OUR","OUT","DAY","GET","HAS","HIM","HIS","HOW",
                    "ITS","MAY","NEW","NOW","OLD","SEE","TWO","WHO","USD","EUR",
                    "GBP","JPY","CEO","CFO","IPO","GDP","CPI","PMI","NFP","ETF",
                    "Fed","EPS","LTD","INC","LLC","US","UK","EU","UN","IMF","WTO"}
    return [t for t in found if t not in common_words and len(t) >= 2]
