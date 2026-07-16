# packs/domain/legal/__init__.py
from packs.pack_common.contract import PackLifecycleHook

class LegalPackMetadata(PackLifecycleHook):
    """Category specific metadata and lifecycle hooks for domain.legal."""
    category = "domain"
    subcategory = "legal"
