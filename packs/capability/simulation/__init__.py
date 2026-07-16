# packs/capability/simulation/__init__.py
from packs.pack_common.contract import PackLifecycleHook

class SimulationPackMetadata(PackLifecycleHook):
    """Category specific metadata and lifecycle hooks for capability.simulation."""
    category = "capability"
    subcategory = "simulation"
