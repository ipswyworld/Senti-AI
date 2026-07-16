# packs/integration/__init__.py
from packs.pack_common.contract import PackLifecycleHook

class IntegrationPackMetadata(PackLifecycleHook):
    """Category specific metadata and lifecycle hooks for integration."""
    category = "integration"
    subcategory = ""
