"""
capability_awareness/tool_registry_reader/ - Interacts with and queries the system's
registered tools, checking their online status, capabilities, and schemas.
"""
from typing import Dict, List, Any
import sys
from pathlib import Path

_SHUJAA_DIR = Path(__file__).parent.parent.parent.parent
if str(_SHUJAA_DIR) not in sys.path:
    sys.path.insert(0, str(_SHUJAA_DIR))

import tool_use


class ToolRegistryReader:
    """Reads registered tools and maps their endpoints and schemas."""

    def __init__(self):
        self.known_services = tool_use.KNOWN_SERVICES

    async def list_registered_tools(self) -> List[str]:
        """Lists the names of all registered services/tools."""
        return list(self.known_services.keys())

    async def get_tool_metadata(self, name: str) -> Dict[str, Any]:
        """Retrieves metadata and health information for a specific service."""
        if name not in self.known_services:
            raise ValueError(f"Service '{name}' is not registered.")
        
        is_healthy = await tool_use.health(name)
        return {
            "name": name,
            "port": self.known_services[name],
            "healthy": is_healthy,
            "base_url": f"http://localhost:{self.known_services[name]}"
        }

    async def check_all_tools_health(self) -> Dict[str, bool]:
        """Performs a concurrent health sweep across all known services."""
        health_status = {}
        for name in self.known_services:
            health_status[name] = await tool_use.health(name)
        return health_status
