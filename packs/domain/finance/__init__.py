# packs/domain/finance/__init__.py
from packs.pack_common.contract import PackLifecycleHook

class FinancePackMetadata(PackLifecycleHook):
    """Category specific metadata and lifecycle hooks for domain.finance."""
    category = "domain"
    subcategory = "finance"
