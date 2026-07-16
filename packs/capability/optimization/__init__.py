# packs/capability/optimization/__init__.py
from packs.pack_common.contract import PackLifecycleHook

class OptimizationPackMetadata(PackLifecycleHook):
    """Category specific metadata and lifecycle hooks for capability.optimization."""
    category = "capability"
    subcategory = "optimization"
