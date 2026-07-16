"""
introspection flat folder package - Inspects active system state, metrics, and diagnostics.
"""
import time
from typing import Dict, List, Any


class IntrospectionManager:
    """Allows Shujaa to monitor its internal state, latency, and performance history."""

    def __init__(self):
        self.start_time = time.time()
        self.operation_history: List[Dict[str, Any]] = []

    def log_operation(self, operation: str, duration_secs: float, success: bool, error: str = ""):
        """Records an internal cognitive operation for future introspection analysis."""
        self.operation_history.append({
            "operation": operation,
            "duration": duration_secs,
            "success": success,
            "error": error,
            "timestamp": time.time()
        })

    def run_self_diagnostic(self) -> Dict[str, Any]:
        """Performs self-audit on operational success rates and latency spikes."""
        uptime = time.time() - self.start_time
        total_ops = len(self.operation_history)
        
        if total_ops == 0:
            return {
                "status": "healthy",
                "uptime_secs": round(uptime, 2),
                "total_operations": 0,
                "success_rate": 1.0,
                "latency_average_secs": 0.0
            }

        successful = sum(1 for op in self.operation_history if op["success"])
        success_rate = successful / total_ops
        avg_latency = sum(op["duration"] for op in self.operation_history) / total_ops
        
        slow_ops = [op for op in self.operation_history if op["duration"] > 2.0]
        status = "healthy"
        
        if success_rate < 0.85:
            status = "degraded"
        elif len(slow_ops) > (total_ops * 0.2):
            status = "high_latency"

        return {
            "status": status,
            "uptime_secs": round(uptime, 2),
            "total_operations": total_ops,
            "success_rate": round(success_rate, 4),
            "latency_average_secs": round(avg_latency, 4),
            "slow_operations_count": len(slow_ops)
        }
