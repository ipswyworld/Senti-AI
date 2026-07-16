# packs/industry/ngo/__init__.py
from packs.pack_common.contract import PackLifecycleHook

class NGOPackMetadata(PackLifecycleHook):
    """Category specific metadata and lifecycle hooks for industry.ngo."""
    category = "industry"
    subcategory = "ngo"
