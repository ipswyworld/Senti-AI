"""
self_improvement/routing_optimizer/ - Dynamically tunes routing heuristics.
"""
from typing import Dict, Any, List


class RoutingOptimizer:
    """Tunes weights mapping query domains to model backends and tools."""

    def __init__(self):
        self.routing_weights: Dict[str, Dict[str, float]] = {
            "tax": {"ollama": 0.8, "openai_compatible": 0.2},
            "markets": {"ollama": 0.3, "openai_compatible": 0.7},
            "general": {"ollama": 0.9, "openai_compatible": 0.1}
        }

    def optimize_routes(self, feedback_history: List[Dict[str, Any]]) -> Dict[str, Dict[str, float]]:
        """Adjusts weights based on rating score records per domain."""
        for record in feedback_history:
            domain = record.get("domain", "general")
            backend = record.get("backend_used", "ollama")
            rating = record.get("rating", 3)

            if domain not in self.routing_weights:
                self.routing_weights[domain] = {"ollama": 0.5, "openai_compatible": 0.5}

            weight_change = 0.05 if rating >= 4 else -0.05
            
            # Apply adjustment
            if backend in self.routing_weights[domain]:
                old_w = self.routing_weights[domain][backend]
                new_w = max(0.1, min(0.9, old_w + weight_change))
                self.routing_weights[domain][backend] = round(new_w, 2)

                # Normalize sibling weight
                other = "openai_compatible" if backend == "ollama" else "ollama"
                self.routing_weights[domain][other] = round(1.0 - new_w, 2)

        return self.routing_weights
