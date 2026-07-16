# packs/industry/__init__.py
from packs.pack_common.contract import PackLifecycleHook

class IndustryPackMetadata(PackLifecycleHook):
    """Category specific metadata and lifecycle hooks for industry."""
    category = "industry"
    subcategory = ""
