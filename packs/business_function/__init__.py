# packs/business_function/__init__.py
from packs.pack_common.contract import PackLifecycleHook

class BusinessFunctionPackMetadata(PackLifecycleHook):
    """Category specific metadata and lifecycle hooks for business_function."""
    category = "business_function"
    subcategory = ""
