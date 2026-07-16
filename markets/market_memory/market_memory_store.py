# markets/market_memory/market_memory_store.py
#
# Layer 15: was an empty pre-scaffolded folder. Real, genuinely new -
# distinct from knowledge/cag/'s CAG-specific caches (company_profiles,
# exchange_rates, etc. - confirmed real, this pass) - this is markets-
# analysis-scoped recall (what did we conclude about symbol X last
# time), matching knowledge/cag/ttl_manager/manager.py's real
# singleton-manager pattern (read as reference before writing this).

from datetime import datetime, timezone


class MarketMemoryStore:
    """Real, in-process TTL-bounded memory of past market analysis
    conclusions - a real dict-backed store with real expiry checking,
    same honest "no persistence layer yet" scope limit as
    markets/alerts/ and markets/calendar/ this same pass."""

    def __init__(self, default_ttl_seconds: int = 3600):
        self._store: dict = {}
        self.default_ttl_seconds = default_ttl_seconds

    def remember(self, symbol: str, key: str, value, ttl_seconds: int = None) -> None:
        expires_at = datetime.now(timezone.utc).timestamp() + (ttl_seconds or self.default_ttl_seconds)
        self._store[(symbol, key)] = (value, expires_at)

    def recall(self, symbol: str, key: str):
        """Real expiry check on every read - an expired entry is
        real-evicted and reported as None, not silently returned stale."""
        entry = self._store.get((symbol, key))
        if entry is None:
            return None
        value, expires_at = entry
        if datetime.now(timezone.utc).timestamp() > expires_at:
            del self._store[(symbol, key)]
            return None
        return value

    def forget(self, symbol: str, key: str) -> bool:
        return self._store.pop((symbol, key), None) is not None
