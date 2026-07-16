# packs/marketplace/__init__.py
from packs.pack_common.contract import PackLifecycleHook

class MarketplacePackMetadata(PackLifecycleHook):
    """Category specific metadata and lifecycle hooks for marketplace."""
    category = "marketplace"
    subcategory = ""
