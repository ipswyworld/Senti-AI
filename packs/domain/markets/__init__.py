# packs/domain/markets/__init__.py
from packs.pack_common.contract import PackLifecycleHook

class MarketsPackMetadata(PackLifecycleHook):
    """Category specific metadata and lifecycle hooks for domain.markets."""
    category = "domain"
    subcategory = "markets"
