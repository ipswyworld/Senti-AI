"""
resource_awareness/model_selector/ - Selects appropriate models based on requirements.
"""
from typing import Dict, Any


class ResourceBasedModelSelector:
    """Matches task requirements to active backend capabilities."""

    def select_model(
        self,
        task_complexity: str,  # "low", "medium", "high"
        latency_requirement: float,  # Max acceptable latency in seconds
        system_load: float
    ) -> Dict[str, Any]:
        """Resolves target model based on resource load and latency requirements."""
        # Baseline resolution
        target_model = "senti-shujaa"
        backend_type = "ollama"

        if system_load >= 0.85:
            # Overloaded system: force smaller, faster model configurations
            target_model = "senti-shujaa-fast"
            backend_type = "ollama"
        elif task_complexity == "high" and latency_requirement > 10.0:
            # High complexity and high latency tolerance: use deep reasoning model
            target_model = "senti-shujaa-deep"
            backend_type = "openai_compatible"
        elif task_complexity == "low" or latency_requirement <= 2.0:
            # Low latency demand or low complexity: use small model
            target_model = "senti-shujaa-fast"
            backend_type = "ollama"

        return {
            "selected_model": target_model,
            "backend_type": backend_type,
            "estimated_latency_secs": 1.2 if target_model == "senti-shujaa-fast" else 4.5
        }
