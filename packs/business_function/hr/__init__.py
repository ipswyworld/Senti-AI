# packs/business_function/hr/__init__.py
from packs.pack_common.contract import PackLifecycleHook

class HRPackMetadata(PackLifecycleHook):
    """Category specific metadata and lifecycle hooks for business_function.hr."""
    category = "business_function"
    subcategory = "hr"
