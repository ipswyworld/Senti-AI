"""
knowledge/cag/market_summaries/manager.py

Market Closing Summaries Cache Manager for Senti CAG.
Caches periodic market performance indices, top movers, and textual closing reports.
Implements compression for large narrative reports and memory-saving projections.
"""

import zlib
import json
import logging
from dataclasses import dataclass, field, fields, asdict
from datetime import datetime, timezone
from typing import Any, Dict, List, Optional

try:
    from knowledge.cag.ttl_manager import TTLManager
except ImportError:
    from ..ttl_manager import TTLManager

logger = logging.getLogger("senti.knowledge.cag.market_summaries")

# Default TTL: 7 days for historical summaries (daily closing summaries do not change but can be pruned)
DEFAULT_SUMMARY_TTL = 7 * 24 * 3600


@dataclass
class MarketSummary:
    """Structured daily closing report for a financial market."""
    market_code: str  # e.g., "NSE", "NYSE"
    date_str: str  # YYYY-MM-DD
    indices: Dict[str, Dict[str, float]]  # index_name -> {"value": float, "change_pct": float}
    volume: int
    turnover: float
    top_gainers: List[Dict[str, Any]]  # List of {"symbol": str, "price": float, "change_pct": float}
    top_losers: List[Dict[str, Any]]  # List of {"symbol": str, "price": float, "change_pct": float}
    most_active: List[Dict[str, Any]]  # List of {"symbol": str, "volume": int, "turnover": float}
    summary_text: str  # Text narrative of market events
    generated_at: str = field(default_factory=lambda: datetime.now(timezone.utc).isoformat())
    metadata: Dict[str, Any] = field(default_factory=dict)

    def to_dict(self) -> Dict[str, Any]:
        return asdict(self)

    @classmethod
    def from_dict(cls, data: Dict[str, Any]) -> "MarketSummary":
        valid_keys = {f.name for f in fields(cls)}
        filtered = {k: v for k, v in data.items() if k in valid_keys}
        return cls(**filtered)


class MarketSummaryManager:
    """Manages market summaries in the CAG layer with compression and projections."""

    def __init__(self, ttl_manager: Optional[TTLManager] = None):
        # Use namespace senti:cag:market_summaries
        self.ttl_manager = ttl_manager or TTLManager(namespace="senti:cag:market_summaries")
        self.compress_threshold = 1024  # compress text if over 1KB

    def _serialize(self, data: Dict[str, Any]) -> Dict[str, Any]:
        """Serializes dictionary, compressing if size exceeds threshold."""
        raw_json = json.dumps(data)
        if len(raw_json) > self.compress_threshold:
            compressed = zlib.compress(raw_json.encode("utf-8"))
            return {"_c": True, "data": compressed.hex()}
        return {"_c": False, "data": data}

    def _deserialize(self, wrapper: Dict[str, Any]) -> Dict[str, Any]:
        """Deserializes wrapper dictionary, checking for compression."""
        if not wrapper:
            return {}
        if wrapper.get("_c", False):
            compressed_data = bytes.fromhex(wrapper["data"])
            decompressed = zlib.decompress(compressed_data).decode("utf-8")
            return json.loads(decompressed)
        return wrapper["data"]

    async def get_summary(self, market_code: str, date_str: str) -> Optional[MarketSummary]:
        """Fetch the full MarketSummary for a given market and date."""
        market = market_code.upper()
        wrapped = await self.ttl_manager.get(f"report:{market}:{date_str}")
        if not wrapped:
            return None
        try:
            data = self._deserialize(wrapped)
            return MarketSummary.from_dict(data)
        except Exception as e:
            logger.error(f"Failed to deserialize market summary for {market} on {date_str}: {e}")
            return None

    async def get_summary_projection(self, market_code: str, date_str: str, fields: List[str]) -> Optional[Dict[str, Any]]:
        """
        Memory-saving lookup. Deserializes the summary and returns only requested fields.
        Useful when only index levels or top movers are needed, saving system memory.
        """
        market = market_code.upper()
        wrapped = await self.ttl_manager.get(f"report:{market}:{date_str}")
        if not wrapped:
            return None
        try:
            data = self._deserialize(wrapped)
            return {f: data[f] for f in fields if f in data}
        except Exception as e:
            logger.error(f"Failed to project market summary for {market} on {date_str}: {e}")
            return None

    async def set_summary(self, summary: MarketSummary, ttl: Optional[int] = DEFAULT_SUMMARY_TTL) -> None:
        """Cache a market summary. Updates the 'latest' pointer for that market."""
        market = summary.market_code.upper()
        date_str = summary.date_str
        summary_dict = summary.to_dict()
        wrapped = self._serialize(summary_dict)

        # Store main report
        await self.ttl_manager.set(f"report:{market}:{date_str}", wrapped, ttl)

        # Update latest pointer (memory-saving: store just the date string, not the whole object)
        await self.ttl_manager.set(f"latest_date:{market}", date_str, ttl)

    async def get_latest_summary(self, market_code: str) -> Optional[MarketSummary]:
        """Fetch the latest available MarketSummary for the specified market."""
        market = market_code.upper()
        latest_date = await self.ttl_manager.get(f"latest_date:{market}")
        if not latest_date:
            return None
        return await self.get_summary(market, latest_date)

    async def delete_summary(self, market_code: str, date_str: str) -> bool:
        """Remove a market summary from cache."""
        market = market_code.upper()
        deleted = await self.ttl_manager.delete(f"report:{market}:{date_str}")
        
        # If this was the latest pointer, delete it too
        latest_date = await self.ttl_manager.get(f"latest_date:{market}")
        if latest_date == date_str:
            await self.ttl_manager.delete(f"latest_date:{market}")
            
        return deleted
