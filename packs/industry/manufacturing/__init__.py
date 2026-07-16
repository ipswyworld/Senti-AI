# packs/industry/manufacturing/__init__.py
from packs.pack_common.contract import PackLifecycleHook

class ManufacturingPackMetadata(PackLifecycleHook):
    """Category specific metadata and lifecycle hooks for industry.manufacturing."""
    category = "industry"
    subcategory = "manufacturing"
