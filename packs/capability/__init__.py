# packs/capability/__init__.py
from packs.pack_common.contract import PackLifecycleHook

class CapabilityPackMetadata(PackLifecycleHook):
    """Category specific metadata and lifecycle hooks for capability."""
    category = "capability"
    subcategory = ""
