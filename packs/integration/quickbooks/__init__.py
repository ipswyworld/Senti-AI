# packs/integration/quickbooks/__init__.py
from packs.pack_common.contract import PackLifecycleHook

class QuickbooksPackMetadata(PackLifecycleHook):
    """Category specific metadata and lifecycle hooks for integration.quickbooks."""
    category = "integration"
    subcategory = "quickbooks"
