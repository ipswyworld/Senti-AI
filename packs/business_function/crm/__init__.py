# packs/business_function/crm/__init__.py
from packs.pack_common.contract import PackLifecycleHook

class CRMPackMetadata(PackLifecycleHook):
    """Category specific metadata and lifecycle hooks for business_function.crm."""
    category = "business_function"
    subcategory = "crm"
