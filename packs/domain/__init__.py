# packs/domain/__init__.py
from packs.pack_common.contract import PackLifecycleHook

class DomainPackMetadata(PackLifecycleHook):
    """Category specific metadata and lifecycle hooks for domain."""
    category = "domain"
    subcategory = ""
