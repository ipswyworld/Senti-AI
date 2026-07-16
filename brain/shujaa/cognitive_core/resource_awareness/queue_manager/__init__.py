"""
resource_awareness/queue_manager/ - Priority queue manager for cognitive tasks.
"""
import asyncio
from typing import Dict, Any, List, Tuple
from heapq import heappush, heappop


class CognitiveQueueManager:
    """Manages queued cognitive execution tasks based on priority weights."""

    def __init__(self, max_concurrency: int = 5):
        self.max_concurrency = max_concurrency
        self.active_tasks = 0
        # List of tuples: (priority, task_id, task_data)
        self.queue: List[Tuple[int, str, Dict[str, Any]]] = []

    def enqueue_task(self, task_id: str, task_data: Dict[str, Any], priority: int = 1):
        """Enqueues a task. Priority 0 is highest, priority 3 is lowest."""
        heappush(self.queue, (priority, task_id, task_data))

    def dequeue_next_task(self) -> Tuple[str, Dict[str, Any]]:
        """Pulls the highest priority task from the queue."""
        if not self.queue:
            raise IndexError("Queue is empty.")
        _, task_id, data = heappop(self.queue)
        return task_id, data

    async def run_with_semaphore(self, task_coro):
        """Executes a task coroutine respecting concurrency bounds."""
        sem = asyncio.Semaphore(self.max_concurrency)
        async with sem:
            self.active_tasks += 1
            try:
                return await task_coro
            finally:
                self.active_tasks -= 1
