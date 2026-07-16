# packs/industry/logistics/__init__.py
from packs.pack_common.contract import PackLifecycleHook

class LogisticsPackMetadata(PackLifecycleHook):
    """Category specific metadata and lifecycle hooks for industry.logistics."""
    category = "industry"
    subcategory = "logistics"
