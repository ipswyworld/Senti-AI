# packs/capability/forecasting/__init__.py
from packs.pack_common.contract import PackLifecycleHook

class ForecastingPackMetadata(PackLifecycleHook):
    """Category specific metadata and lifecycle hooks for capability.forecasting."""
    category = "capability"
    subcategory = "forecasting"
