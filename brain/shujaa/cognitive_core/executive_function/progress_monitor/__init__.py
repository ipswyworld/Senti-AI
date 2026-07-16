"""
executive_function/progress_monitor/ - Tracks and logs task completion status
and aggregates progress percentages.
"""
from typing import List, Dict, Any
import sys
from pathlib import Path

_PARENT_DIR = Path(__file__).parent.parent
if str(_PARENT_DIR) not in sys.path:
    sys.path.insert(0, str(_PARENT_DIR))

from goal_decomposition import SubTask


class ProgressMonitor:
    """Monitors completion rates and logs execution states of tasks."""

    def __init__(self):
        self.history: List[Dict[str, Any]] = []

    def get_progress(self, tasks: List[SubTask]) -> Dict[str, Any]:
        """Calculates completion metrics and rates for a list of subtasks."""
        if not tasks:
            return {"percent_complete": 0.0, "total": 0, "completed": 0, "failed": 0, "pending": 0}

        total = len(tasks)
        completed = sum(1 for t in tasks if t.status == "completed")
        failed = sum(1 for t in tasks if t.status == "failed")
        running = sum(1 for t in tasks if t.status == "running")
        pending = sum(1 for t in tasks if t.status == "pending")

        percent = (completed / total) * 100.0

        return {
            "percent_complete": round(percent, 2),
            "total": total,
            "completed": completed,
            "failed": failed,
            "running": running,
            "pending": pending,
            "status": "in_progress" if running or pending else ("failed" if failed else "completed")
        }

    def log_event(self, task_id: str, old_status: str, new_status: str, detail: str = ""):
        """Appends status change transitions to execution logs."""
        self.history.append({
            "task_id": task_id,
            "transition": f"{old_status} -> {new_status}",
            "detail": detail
        })
