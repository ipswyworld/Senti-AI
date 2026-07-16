# packs/integration/mpesa/__init__.py
from packs.pack_common.contract import PackLifecycleHook

class MpesaPackMetadata(PackLifecycleHook):
    """Category specific metadata and lifecycle hooks for integration.mpesa."""
    category = "integration"
    subcategory = "mpesa"
