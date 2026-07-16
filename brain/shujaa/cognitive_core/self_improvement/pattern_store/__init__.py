"""
self_improvement/pattern_store/ - Caches and retrieves successful reasoning and planning paths.
"""
from typing import Dict, Any, List


class CognitivePatternStore:
    """Manages cached query plans and successful solution structures."""

    def __init__(self):
        # Maps query template keys to verified subtask blueprints
        self._pattern_cache: Dict[str, List[Dict[str, Any]]] = {}

    def store_pattern(self, intent_key: str, tasks: List[Dict[str, Any]], success_score: float):
        """Stores a successful task sequence if the success score meets the threshold."""
        if success_score >= 0.85:
            self._pattern_cache[intent_key] = tasks

    def retrieve_pattern(self, intent_key: str) -> List[Dict[str, Any]]:
        """Retrieves a cached plan blueprint for the specified intent, if available."""
        return self._pattern_cache.get(intent_key, [])
