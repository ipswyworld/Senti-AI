# packs/industry/hospitality/__init__.py
from packs.pack_common.contract import PackLifecycleHook

class HospitalityPackMetadata(PackLifecycleHook):
    """Category specific metadata and lifecycle hooks for industry.hospitality."""
    category = "industry"
    subcategory = "hospitality"
