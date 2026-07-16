"""
resource_awareness module - Monitors physical and token resources, selects backends
based on latency/system loads, and degrades capabilities gracefully when overloaded.
"""
from .compute_budget import ComputeBudgetTracker
from .degradation_planner import DegradationPlanner
from .gpu_monitor import GPUMonitor
from .model_selector import ResourceBasedModelSelector
from .queue_manager import CognitiveQueueManager

__all__ = [
    "ComputeBudgetTracker",
    "DegradationPlanner",
    "GPUMonitor",
    "ResourceBasedModelSelector",
    "CognitiveQueueManager",
]
