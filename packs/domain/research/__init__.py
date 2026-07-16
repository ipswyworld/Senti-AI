# packs/domain/research/__init__.py
from packs.pack_common.contract import PackLifecycleHook

class ResearchPackMetadata(PackLifecycleHook):
    """Category specific metadata and lifecycle hooks for domain.research."""
    category = "domain"
    subcategory = "research"
