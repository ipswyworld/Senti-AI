# packs/integration/zoho/__init__.py
from packs.pack_common.contract import PackLifecycleHook

class ZohoPackMetadata(PackLifecycleHook):
    """Category specific metadata and lifecycle hooks for integration.zoho."""
    category = "integration"
    subcategory = "zoho"
