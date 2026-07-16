# packs/industry/sacco/__init__.py
from packs.pack_common.contract import PackLifecycleHook

class SaccoPackMetadata(PackLifecycleHook):
    """Category specific metadata and lifecycle hooks for industry.sacco."""
    category = "industry"
    subcategory = "sacco"
