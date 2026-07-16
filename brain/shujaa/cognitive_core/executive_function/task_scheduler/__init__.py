"""
executive_function/task_scheduler/ - Topological sorting and execution scheduling
of decomposed tasks.
"""
from typing import List, Dict, Any, Callable, Coroutine
from collections import deque
import sys
from pathlib import Path

_PARENT_DIR = Path(__file__).parent.parent
if str(_PARENT_DIR) not in sys.path:
    sys.path.insert(0, str(_PARENT_DIR))

from goal_decomposition import SubTask


class TaskScheduler:
    """Schedules and executes tasks ensuring dependencies are satisfied (topological order)."""

    def get_execution_order(self, tasks: List[SubTask]) -> List[SubTask]:
        """Resolves task dependencies and returns them in a linear execution order."""
        # Simple topological sort
        task_map = {t.id: t for t in tasks}
        in_degree = {t.id: 0 for t in tasks}
        adj = {t.id: [] for t in tasks}

        for t in tasks:
            for dep in t.dependencies:
                if dep in adj:
                    adj[dep].append(t.id)
                    in_degree[t.id] += 1

        queue = deque([t.id for t in tasks if in_degree[t.id] == 0])
        ordered_ids = []

        while queue:
            curr = queue.popleft()
            ordered_ids.append(curr)
            for neighbor in adj[curr]:
                in_degree[neighbor] -= 1
                if in_degree[neighbor] == 0:
                    queue.append(neighbor)

        # Check for circular dependencies
        if len(ordered_ids) != len(tasks):
            # Fallback to original order if cyclic
            return tasks

        return [task_map[tid] for tid in ordered_ids]

    async def execute_plan(
        self,
        tasks: List[SubTask],
        executor_fn: Callable[[SubTask], Coroutine[Any, Any, Any]]
    ) -> List[SubTask]:
        """Runs the schedule, executing each task once dependencies are met."""
        ordered_tasks = self.get_execution_order(tasks)
        for task in ordered_tasks:
            # Check if dependencies failed
            failed_deps = [dep for dep in task.dependencies if next((t for t in tasks if t.id == dep), None).status == "failed"]
            if failed_deps:
                task.status = "failed"
                task.result = f"Dependency failed: {failed_deps}"
                continue

            task.status = "running"
            try:
                task.result = await executor_fn(task)
                task.status = "completed"
            except Exception as e:
                task.status = "failed"
                task.result = str(e)

        return ordered_tasks
