# packs/jurisdiction/south_africa/__init__.py
from packs.pack_common.contract import PackLifecycleHook

class SouthAfricaPackMetadata(PackLifecycleHook):
    """Category specific metadata and lifecycle hooks for jurisdiction.south_africa."""
    category = "jurisdiction"
    subcategory = "south_africa"
