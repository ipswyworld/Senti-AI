"""
self_improvement/post_mission_reflection/ - Conducts reviews after long execution missions.
"""
from typing import Dict, List, Any


class PostMissionReflector:
    """Evaluates task execution paths, resource efficiency, and data lineage tracing."""

    def reflect_on_mission(
        self,
        goal: str,
        execution_trace: List[Dict[str, Any]],
        resources_used: Dict[str, Any]
    ) -> Dict[str, Any]:
        """Runs reflection logic to determine efficiency gains and extract insights."""
        redundant_steps = 0
        slow_steps = []
        
        for step in execution_trace:
            dur = step.get("duration_secs", 0.0)
            if dur > 5.0:
                slow_steps.append(step.get("task_id", "unknown"))

        # Simple optimization suggestion
        insights = []
        if slow_steps:
            insights.append(f"Consider caching results for slow steps: {slow_steps}")
        if resources_used.get("is_exhausted"):
            insights.append("Budget limit reached. Suggest increasing default allocations.")

        return {
            "goal": goal,
            "redundant_steps_found": redundant_steps,
            "slow_steps": slow_steps,
            "efficiency_rating": "high" if len(slow_steps) == 0 else "medium",
            "insights": insights
        }
