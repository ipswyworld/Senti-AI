# packs/jurisdiction/eu/__init__.py
from packs.pack_common.contract import PackLifecycleHook

class EUPackMetadata(PackLifecycleHook):
    """Category specific metadata and lifecycle hooks for jurisdiction.eu."""
    category = "jurisdiction"
    subcategory = "eu"
