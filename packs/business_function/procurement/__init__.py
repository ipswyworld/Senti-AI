# packs/business_function/procurement/__init__.py
from packs.pack_common.contract import PackLifecycleHook

class ProcurementPackMetadata(PackLifecycleHook):
    """Category specific metadata and lifecycle hooks for business_function.procurement."""
    category = "business_function"
    subcategory = "procurement"
