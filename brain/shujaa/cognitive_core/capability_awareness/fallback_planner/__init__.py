"""
capability_awareness/fallback_planner/ - Proposes alternative execution paths,
models, or mock strategies when primary capabilities are unavailable.
"""
from typing import Dict, List, Any


class FallbackPlanner:
    """Selects and schedules fallback mechanisms when primary capabilities fail."""

    def __init__(self):
        # Maps failed services to suggested alternatives
        self._fallback_mappings = {
            "fee_engine": {
                "action": "llm_estimation",
                "warning": "Using unverified LLM estimation. Figures may contain errors.",
                "severity": "medium",
            },
            "rlm_worker": {
                "action": "llm_fallback",
                "warning": "RLM reasoning failed. Falling back to general LLM worker.",
                "severity": "high",
            },
            "memory_store": {
                "action": "bypass",
                "warning": "Memory storage is currently offline. Interaction will not be persisted.",
                "severity": "low",
            },
            "ddg_search_worker": {
                "action": "general_knowledge",
                "warning": "Web search tool unavailable. Falling back to model knowledge.",
                "severity": "medium",
            }
        }

    def suggest_fallback(self, failed_service: str) -> Dict[str, Any]:
        """Provides a recovery strategy and warning message for a failed service."""
        mapping = self._fallback_mappings.get(failed_service)
        if mapping:
            return {
                "recovered": True,
                "strategy": mapping["action"],
                "warning": mapping["warning"],
                "severity": mapping["severity"]
            }
        return {
            "recovered": False,
            "strategy": "fail_fast",
            "warning": f"No fallback strategy defined for critical service '{failed_service}'.",
            "severity": "critical"
        }

    def generate_backup_plan(self, failed_services: List[str]) -> List[Dict[str, Any]]:
        """Generates a collection of fallback strategies for multiple failures."""
        return [self.suggest_fallback(svc) for svc in failed_services]
