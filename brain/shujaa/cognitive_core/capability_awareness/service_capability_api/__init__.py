"""
capability_awareness/service_capability_api/ - Unified API query facade to
evaluate and report on system-wide capabilities, models, and tools.
"""
from typing import Dict, Any, List
import sys
from pathlib import Path

_PARENT_DIR = Path(__file__).parent.parent
if str(_PARENT_DIR) not in sys.path:
    sys.path.insert(0, str(_PARENT_DIR))

from model_availability import ModelAvailabilityManager
from tool_registry_reader import ToolRegistryReader
from fee_availability import FeeAvailabilityChecker
from agent_pool_status import AgentPoolStatusMonitor
from fallback_planner import FallbackPlanner


class ServiceCapabilityAPI:
    """Unified entry point to inspect model, tool, and service health."""

    def __init__(self):
        self.model_mgr = ModelAvailabilityManager()
        self.tool_reader = ToolRegistryReader()
        self.fee_checker = FeeAvailabilityChecker()
        self.agent_monitor = AgentPoolStatusMonitor()
        self.fallback_planner = FallbackPlanner()

    async def get_system_status(self) -> Dict[str, Any]:
        """Runs a comprehensive health check on LLM backends and tools."""
        model_status = await self.model_mgr.check_availability()
        tools_health = await self.tool_reader.check_all_tools_health()
        fee_status = await self.fee_checker.get_fee_engine_status()
        agents = self.agent_monitor.get_agent_pool_summary()

        return {
            "model_backend": model_status,
            "fee_engine": fee_status,
            "agent_pool": {
                "total_agents": agents["total_agents"],
                "categories": list(agents["categories"].keys())
            },
            "tools_online": sum(1 for status in tools_health.values() if status),
            "tools_offline": sum(1 for status in tools_health.values() if not status),
            "tool_details": tools_health
        }

    async def request_capability_plan(self, required_services: List[str]) -> Dict[str, Any]:
        """Checks availability of services and suggests a fallback plan if needed."""
        tools_health = await self.tool_reader.check_all_tools_health()
        
        status = {}
        failed = []
        for svc in required_services:
            is_ok = tools_health.get(svc, False)
            # Special check for fee_engine
            if svc == "fee_engine":
                is_ok = await self.fee_checker.is_available()
            
            status[svc] = is_ok
            if not is_ok:
                failed.append(svc)

        if not failed:
            return {
                "feasible": True,
                "missing": [],
                "plan": [{"service": svc, "action": "primary"} for svc in required_services]
            }

        fallbacks = self.fallback_planner.generate_backup_plan(failed)
        return {
            "feasible": False,
            "missing": failed,
            "fallbacks": fallbacks
        }
