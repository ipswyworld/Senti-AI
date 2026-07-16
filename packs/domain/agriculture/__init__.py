# packs/domain/agriculture/__init__.py
from packs.pack_common.contract import PackLifecycleHook

class AgriculturePackMetadata(PackLifecycleHook):
    """Category specific metadata and lifecycle hooks for domain.agriculture."""
    category = "domain"
    subcategory = "agriculture"
