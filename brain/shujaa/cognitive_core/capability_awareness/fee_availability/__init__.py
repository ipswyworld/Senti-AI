"""
capability_awareness/fee_availability/ - Specifically monitors the status,
availability, and responsiveness of Senti's fee engine.
"""
import sys
from pathlib import Path
from typing import Dict, Any

_SHUJAA_DIR = Path(__file__).parent.parent.parent.parent
if str(_SHUJAA_DIR) not in sys.path:
    sys.path.insert(0, str(_SHUJAA_DIR))

import tool_use


class FeeAvailabilityChecker:
    """Verifies connection and responsiveness of the Senti fee engine."""

    def __init__(self):
        self.service_name = "fee_engine"

    async def is_available(self) -> bool:
        """Determines if the fee engine is currently online and accepting requests."""
        return await tool_use.health(self.service_name)

    async def get_fee_engine_status(self) -> Dict[str, Any]:
        """Queries status and returns health/availability metadata."""
        available = await self.is_available()
        return {
            "service": self.service_name,
            "available": available,
            "port": tool_use.KNOWN_SERVICES.get(self.service_name, 8300),
            "status": "online" if available else "offline"
        }
