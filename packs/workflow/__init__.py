# packs/workflow/__init__.py
from packs.pack_common.contract import PackLifecycleHook

class WorkflowPackMetadata(PackLifecycleHook):
    """Category specific metadata and lifecycle hooks for workflow."""
    category = "workflow"
    subcategory = ""
