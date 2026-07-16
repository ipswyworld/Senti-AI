# packs/jurisdiction/uk/__init__.py
from packs.pack_common.contract import PackLifecycleHook

class UKPackMetadata(PackLifecycleHook):
    """Category specific metadata and lifecycle hooks for jurisdiction.uk."""
    category = "jurisdiction"
    subcategory = "uk"
