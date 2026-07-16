# packs/jurisdiction/usa/__init__.py
from packs.pack_common.contract import PackLifecycleHook

class USAPackMetadata(PackLifecycleHook):
    """Category specific metadata and lifecycle hooks for jurisdiction.usa."""
    category = "jurisdiction"
    subcategory = "usa"
