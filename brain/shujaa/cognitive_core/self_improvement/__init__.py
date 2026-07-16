"""
self_improvement module - Hosts feedback loops, error learners, pattern caches,
and post-execution reflectors that help Shujaa optimize its parameters over time.
"""
from .failure_learner import FailureLearner
from .human_feedback import FeedbackLoopManager
from .pattern_store import CognitivePatternStore
from .post_mission_reflection import PostMissionReflector
from .routing_optimizer import RoutingOptimizer

__all__ = [
    "FailureLearner",
    "FeedbackLoopManager",
    "CognitivePatternStore",
    "PostMissionReflector",
    "RoutingOptimizer",
]
