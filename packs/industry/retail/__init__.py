# packs/industry/retail/__init__.py
from packs.pack_common.contract import PackLifecycleHook

class RetailPackMetadata(PackLifecycleHook):
    """Category specific metadata and lifecycle hooks for industry.retail."""
    category = "industry"
    subcategory = "retail"
