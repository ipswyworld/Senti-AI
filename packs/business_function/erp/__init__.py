# packs/business_function/erp/__init__.py
from packs.pack_common.contract import PackLifecycleHook

class ERPPackMetadata(PackLifecycleHook):
    """Category specific metadata and lifecycle hooks for business_function.erp."""
    category = "business_function"
    subcategory = "erp"
