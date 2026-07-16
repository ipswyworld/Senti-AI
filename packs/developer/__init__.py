# packs/developer/__init__.py
from packs.pack_common.contract import PackLifecycleHook

class DeveloperPackMetadata(PackLifecycleHook):
    """Category specific metadata and lifecycle hooks for developer."""
    category = "developer"
    subcategory = ""
