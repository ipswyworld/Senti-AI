# packs/jurisdiction/global/__init__.py
from packs.pack_common.contract import PackLifecycleHook

class GlobalPackMetadata(PackLifecycleHook):
    """Category specific metadata and lifecycle hooks for jurisdiction.global."""
    category = "jurisdiction"
    subcategory = "global"
