# packs/agent/__init__.py
from packs.pack_common.contract import PackLifecycleHook

class AgentPackMetadata(PackLifecycleHook):
    """Category specific metadata and lifecycle hooks for agent."""
    category = "agent"
    subcategory = ""
