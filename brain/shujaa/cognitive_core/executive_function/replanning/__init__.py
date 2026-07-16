"""
executive_function/replanning/ - Adjusts active task lists on execution failures.
"""
from typing import List, Dict, Any
import sys
from pathlib import Path

_PARENT_DIR = Path(__file__).parent.parent
if str(_PARENT_DIR) not in sys.path:
    sys.path.insert(0, str(_PARENT_DIR))

from goal_decomposition import SubTask


class ReplanningEngine:
    """Modifies task graph execution paths dynamically when failures are detected."""

    def replan_on_failure(self, failed_task: SubTask, all_tasks: List[SubTask]) -> List[SubTask]:
        """Injects alternative subtasks to recover from a task execution failure."""
        new_tasks = [t for t in all_tasks if t.id != failed_task.id]

        if failed_task.id == "fetch_income_details":
            # If parsing income parameters fails, fall back to interactive query
            recovery_task = SubTask(
                "prompt_user_details",
                "Request specific income and relief inputs from user explicitly."
            )
            # Adjust dependencies that relied on fetch_income_details
            for t in new_tasks:
                if "fetch_income_details" in t.dependencies:
                    t.dependencies.remove("fetch_income_details")
                    t.dependencies.append("prompt_user_details")
            new_tasks.append(recovery_task)

        elif failed_task.id == "verify_tax_tables":
            # Fall back to default historical rates if live tables can't be resolved
            recovery_task = SubTask(
                "load_historical_tax_tables",
                "Load standard historical tax brackets as fallback"
            )
            for t in new_tasks:
                if "verify_tax_tables" in t.dependencies:
                    t.dependencies.remove("verify_tax_tables")
                    t.dependencies.append("load_historical_tax_tables")
            new_tasks.append(recovery_task)

        else:
            # Default fallback: add general error handling log step
            recovery_task = SubTask(
                f"handle_{failed_task.id}_error",
                f"Attempt standard recovery / fallback for failed task: {failed_task.description}"
            )
            for t in new_tasks:
                if failed_task.id in t.dependencies:
                    t.dependencies.remove(failed_task.id)
                    t.dependencies.append(recovery_task.id)
            new_tasks.append(recovery_task)

        return new_tasks
