"""
knowledge/cag/exchange_rates/manager.py

Exchange Rate Cache Manager for Senti CAG.
Caches latest and historical exchange rates relative to base currencies (e.g., USD, KES).
Implements a memory-saving cross-rate calculator to resolve arbitrary currency conversions
on-the-fly, avoiding O(N^2) pair caching.
"""

import logging
from datetime import datetime, timezone
from typing import Dict, Optional

try:
    from knowledge.cag.ttl_manager import TTLManager
except ImportError:
    from ..ttl_manager import TTLManager

logger = logging.getLogger("senti.knowledge.cag.exchange_rates")

# Default TTL for latest rates: 1 hour (3600 seconds)
DEFAULT_LATEST_TTL = 3600
# Default TTL for historical rates: 30 days (historical data doesn't change, but can be cleaned)
DEFAULT_HISTORICAL_TTL = 30 * 24 * 3600


class ExchangeRateManager:
    """Manages real-time and historical exchange rates in the CAG layer."""

    def __init__(self, ttl_manager: Optional[TTLManager] = None):
        # Use namespace senti:cag:rates
        self.ttl_manager = ttl_manager or TTLManager(namespace="senti:cag:rates")

    async def get_latest_rates(self, base: str = "USD") -> Optional[Dict[str, float]]:
        """Retrieve latest rates for a base currency from cache."""
        base = base.upper()
        return await self.ttl_manager.get(f"latest:{base}")

    async def set_latest_rates(self, base: str, rates: Dict[str, float], ttl: int = DEFAULT_LATEST_TTL) -> None:
        """Cache latest rates for a base currency."""
        base = base.upper()
        # Ensure base-to-base rate is exactly 1.0
        normalized_rates = {k.upper(): float(v) for k, v in rates.items()}
        normalized_rates[base] = 1.0
        await self.ttl_manager.set(f"latest:{base}", normalized_rates, ttl)

    async def get_historical_rates(self, base: str, date_str: str) -> Optional[Dict[str, float]]:
        """
        Retrieve historical rates for a base currency and date from cache.
        date_str should be in "YYYY-MM-DD" format.
        """
        base = base.upper()
        return await self.ttl_manager.get(f"historical:{base}:{date_str}")

    async def set_historical_rates(self, base: str, date_str: str, rates: Dict[str, float], ttl: int = DEFAULT_HISTORICAL_TTL) -> None:
        """Cache historical rates for a base currency and date."""
        base = base.upper()
        normalized_rates = {k.upper(): float(v) for k, v in rates.items()}
        normalized_rates[base] = 1.0
        await self.ttl_manager.set(f"historical:{base}:{date_str}", normalized_rates, ttl)

    async def get_conversion_rate(self, from_currency: str, to_currency: str, date_str: Optional[str] = None) -> Optional[float]:
        """
        Get conversion rate from_currency -> to_currency.
        If date_str is provided, uses historical cache (format: YYYY-MM-DD), otherwise latest.
        Resolves via base cross-rate computation to save cache space (caches 1-to-N instead of N-to-N).
        """
        from_curr = from_currency.upper()
        to_curr = to_currency.upper()

        if from_curr == to_curr:
            return 1.0

        # Retrieve rates for common bases
        for base in ["USD", "KES", "EUR"]:
            if date_str:
                rates = await self.get_historical_rates(base, date_str)
            else:
                rates = await self.get_latest_rates(base)

            if rates:
                # If the base matches one of our currencies, direct lookup
                if base == from_curr and to_curr in rates:
                    return rates[to_curr]
                if base == to_curr and from_curr in rates:
                    return 1.0 / rates[from_curr]

                # Otherwise, compute cross-rate if both are present in the base rates
                if from_curr in rates and to_curr in rates:
                    # from -> base -> to
                    # rate(base->to) / rate(base->from)
                    return rates[to_curr] / rates[from_curr]

        logger.warning(f"Could not resolve exchange rate from {from_curr} to {to_curr} (date: {date_str or 'latest'})")
        return None

    async def convert_amount(self, amount: float, from_currency: str, to_currency: str, date_str: Optional[str] = None) -> Optional[float]:
        """Convert a numeric amount from one currency to another."""
        rate = await self.get_conversion_rate(from_currency, to_currency, date_str)
        if rate is None:
            return None
        return amount * rate
