# markets/watchlists/watchlist_manager.py
#
# Layer 15: was an empty pre-scaffolded folder. Real, genuinely new -
# no watchlist backend found anywhere in the codebase before this file.
# Real, in-process per-user watchlist CRUD - same honest "no persistence
# layer yet" scope limit as markets/alerts/, markets/calendar/,
# markets/market_memory/ this same pass.

from datetime import datetime, timezone


class WatchlistManager:
    def __init__(self):
        self._watchlists: dict = {}  # user_hash -> {name: set(symbols)}

    def create_watchlist(self, user_hash: str, name: str) -> None:
        self._watchlists.setdefault(user_hash, {})
        if name not in self._watchlists[user_hash]:
            self._watchlists[user_hash][name] = set()

    def add_symbol(self, user_hash: str, name: str, symbol: str) -> None:
        self.create_watchlist(user_hash, name)
        self._watchlists[user_hash][name].add(symbol.upper())

    def remove_symbol(self, user_hash: str, name: str, symbol: str) -> bool:
        watchlist = self._watchlists.get(user_hash, {}).get(name)
        if watchlist is None:
            return False
        watchlist.discard(symbol.upper())
        return True

    def get_watchlist(self, user_hash: str, name: str) -> list:
        return sorted(self._watchlists.get(user_hash, {}).get(name, set()))

    def list_watchlists(self, user_hash: str) -> list:
        return sorted(self._watchlists.get(user_hash, {}).keys())
