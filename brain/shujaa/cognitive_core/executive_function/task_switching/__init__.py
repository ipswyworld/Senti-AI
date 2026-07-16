"""
executive_function/task_switching/ - Context switcher to suspend/resume goal stacks.
"""
from typing import Dict, List, Any


class TaskSwitchingManager:
    """Manages active goal stacks, allowing execution suspension and resumption."""

    def __init__(self):
        # Maps goal_id to saved execution context state
        self.context_stack: Dict[str, Dict[str, Any]] = {}
        self.active_goal_id: str = None

    def suspend_active_goal(self, goal_state: Dict[str, Any]) -> str:
        """Suspends the currently active goal, saving its tasks and state."""
        if not self.active_goal_id:
            return "No active goal to suspend."
        
        self.context_stack[self.active_goal_id] = {
            "state": goal_state,
            "status": "suspended"
        }
        suspended_id = self.active_goal_id
        self.active_goal_id = None
        return suspended_id

    def resume_goal(self, goal_id: str) -> Dict[str, Any]:
        """Resumes a suspended goal, returning its saved execution context state."""
        if goal_id not in self.context_stack:
            raise KeyError(f"Goal '{goal_id}' is not in the suspended stack.")
        
        ctx = self.context_stack.pop(goal_id)
        self.active_goal_id = goal_id
        return ctx["state"]

    def set_active_goal(self, goal_id: str):
        """Sets the active goal ID."""
        self.active_goal_id = goal_id
