# packs/jurisdiction/india/__init__.py
from packs.pack_common.contract import PackLifecycleHook

class IndiaPackMetadata(PackLifecycleHook):
    """Category specific metadata and lifecycle hooks for jurisdiction.india."""
    category = "jurisdiction"
    subcategory = "india"
