# packs/business_function/payroll/__init__.py
from packs.pack_common.contract import PackLifecycleHook

class PayrollPackMetadata(PackLifecycleHook):
    """Category specific metadata and lifecycle hooks for business_function.payroll."""
    category = "business_function"
    subcategory = "payroll"
