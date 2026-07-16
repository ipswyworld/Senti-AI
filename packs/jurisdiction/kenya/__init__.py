# packs/jurisdiction/kenya/__init__.py
from packs.pack_common.contract import PackLifecycleHook

class KenyaPackMetadata(PackLifecycleHook):
    """Category specific metadata and lifecycle hooks for jurisdiction.kenya."""
    category = "jurisdiction"
    subcategory = "kenya"
