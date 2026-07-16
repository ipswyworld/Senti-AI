# packs/integration/sage/__init__.py
from packs.pack_common.contract import PackLifecycleHook

class SagePackMetadata(PackLifecycleHook):
    """Category specific metadata and lifecycle hooks for integration.sage."""
    category = "integration"
    subcategory = "sage"
