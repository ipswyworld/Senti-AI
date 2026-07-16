# packs/industry/government/__init__.py
from packs.pack_common.contract import PackLifecycleHook

class GovernmentPackMetadata(PackLifecycleHook):
    """Category specific metadata and lifecycle hooks for industry.government."""
    category = "industry"
    subcategory = "government"
