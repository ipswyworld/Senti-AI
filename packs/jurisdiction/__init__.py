# packs/jurisdiction/__init__.py
from packs.pack_common.contract import PackLifecycleHook

class JurisdictionPackMetadata(PackLifecycleHook):
    """Category specific metadata and lifecycle hooks for jurisdiction."""
    category = "jurisdiction"
    subcategory = ""
