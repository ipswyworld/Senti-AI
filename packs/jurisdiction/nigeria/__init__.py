# packs/jurisdiction/nigeria/__init__.py
from packs.pack_common.contract import PackLifecycleHook

class NigeriaPackMetadata(PackLifecycleHook):
    """Category specific metadata and lifecycle hooks for jurisdiction.nigeria."""
    category = "jurisdiction"
    subcategory = "nigeria"
