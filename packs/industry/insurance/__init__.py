# packs/industry/insurance/__init__.py
from packs.pack_common.contract import PackLifecycleHook

class InsurancePackMetadata(PackLifecycleHook):
    """Category specific metadata and lifecycle hooks for industry.insurance."""
    category = "industry"
    subcategory = "insurance"
