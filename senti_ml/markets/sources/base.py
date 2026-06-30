# senti_ml/markets/sources/base.py

from abc import ABC, abstractmethod
from dataclasses import dataclass, field
from typing import Optional
from datetime import datetime
import logging

logger = logging.getLogger("markets.source")


@dataclass
class OHLCV:
    symbol:    str
    ts:        datetime
    open:      float
    high:      float
    low:       float
    close:     float
    volume:    float
    adj_close: Optional[float] = None
    source:    str             = "unknown"


@dataclass
class NewsItem:
    headline:    str
    published_at:datetime
    url:         Optional[str] = None
    summary:     Optional[str] = None
    source_name: Optional[str] = None
    symbols:     list          = field(default_factory=list)
    source:      str           = "unknown"


@dataclass
class MacroPoint:
    series_id: str
    name:      str
    ts:        datetime
    value:     float
    country:   str = "US"
    category:  str = "macro"
    source:    str = "fred"


@dataclass
class FundamentalData:
    symbol:       str
    period:       str  # annual|quarterly
    period_date:  datetime
    revenue:      Optional[float] = None
    net_income:   Optional[float] = None
    eps:          Optional[float] = None
    pe_ratio:     Optional[float] = None
    pb_ratio:     Optional[float] = None
    gross_margin: Optional[float] = None
    net_margin:   Optional[float] = None
    roe:          Optional[float] = None
    total_debt:   Optional[float] = None
    cash:         Optional[float] = None
    source:       str             = "unknown"


class MarketDataSource(ABC):
    """Abstract base for all market data sources."""

    def __init__(self):
        self.logger = logging.getLogger(f"markets.source.{self.name}")

    @property
    @abstractmethod
    def name(self) -> str: ...

    @property
    @abstractmethod
    def source_type(self) -> str: ...  # price|macro|news|fundamental

    @abstractmethod
    async def test_connection(self) -> bool: ...

    async def fetch_ohlcv(self, symbol: str, timeframe: str,
                           start: datetime, end: datetime) -> list[OHLCV]:
        raise NotImplementedError(f"{self.name} does not support OHLCV")

    async def fetch_latest_price(self, symbol: str) -> Optional[float]:
        raise NotImplementedError(f"{self.name} does not support latest price")

    async def fetch_news(self, query: str, limit: int = 20) -> list[NewsItem]:
        raise NotImplementedError(f"{self.name} does not support news")

    async def fetch_macro(self, series_ids: list[str]) -> list[MacroPoint]:
        raise NotImplementedError(f"{self.name} does not support macro")

    async def fetch_fundamentals(self, symbol: str) -> Optional[FundamentalData]:
        raise NotImplementedError(f"{self.name} does not support fundamentals")
