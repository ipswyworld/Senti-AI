# packs/foundation/__init__.py
from packs.pack_common.contract import PackLifecycleHook

class FoundationPackMetadata(PackLifecycleHook):
    """Category specific metadata and lifecycle hooks for foundation."""
    category = "foundation"
    subcategory = ""
