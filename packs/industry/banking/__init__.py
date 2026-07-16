# packs/industry/banking/__init__.py
from packs.pack_common.contract import PackLifecycleHook

class BankingPackMetadata(PackLifecycleHook):
    """Category specific metadata and lifecycle hooks for industry.banking."""
    category = "industry"
    subcategory = "banking"
