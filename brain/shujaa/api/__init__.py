"""
api/ - per the brain/shujaa/ architecture: "Public and internal interfaces
exposing Shujaa's capabilities to other platform modules and external
consumers."

The front door to all 24 other brain/shujaa/ modules - re-exports the
primary entry point from each, so a caller who wants "the cognitive
capabilities" imports one module instead of discovering which of the 24
subdirectories owns what they need. Every function/class below is defined
in its owning module; nothing is reimplemented here, this is purely a
curated re-export surface. Import the owning module directly for anything
not listed here (e.g. tokenizer.chunk_text, checkpoints.FileCheckpointStore,
or reasoning's per-mode framing internals) - this module exposes the
20% of surface area most callers actually need first.
"""

# ── THE MAIN ENTRY POINT ─────────────────────────────────────────
from cognitive_core import think, CognitiveResult, CognitiveCoreError

# ── REASONING & SELF-CHECKING ────────────────────────────────────
from reasoning import reason, ReasoningMode, ReasoningResult, ReasoningError
from reflection import review, ReflectionResult, ReflectionError
from truth_validation import check_numeric_consistency, ValidationResult

# ── PLANNING & GOALS (delegates to core/api's real /api/v2/goals) ──
from planning import (
    decompose_goal, create_and_track_goal, get_goal, execute_next_step,
    get_goal_checkpoints, DecomposedPlan, DecomposedStep, PlanningError,
)

# ── PERCEPTION & OUTPUT ──────────────────────────────────────────
from perception import normalize, Modality, NormalizedPerception, PerceptionError
from narration import narrate, NarrationResult, NarrationError
from templates import list_bundles, compose, CompositionResult, TemplatesError

# ── IDENTITY, POLICY, SAFETY, PERSONALITY ────────────────────────
from self_model import SelfDescription, parse as parse_self_description
from policy import PolicySnapshot, parse as parse_policy
from safety import check_query, check_capability, SafetyVerdict, SafetyAction
from personalities import apply as apply_personality, PersonalityName

# ── PROMPT ASSEMBLY ──────────────────────────────────────────────
from prompting import assemble as assemble_prompt, AssembledPrompt
import prompts

# ── MEMORY & KNOWLEDGE ───────────────────────────────────────────
from memory_bridge import (
    semantic_search, semantic_store, personal_remember, personal_recall,
    organizational_list_entities, organizational_link_decision,
    organizational_link_knowledge_article, MemoryBridgeError,
)
from world_model import (
    create_entity, get_entity, get_neighbors, create_relationship, find_path,
    Entity, Relationship, WorldModelError,
)

# ── TOOLS & MODEL BACKENDS ───────────────────────────────────────
from tool_use import invoke as invoke_tool, ToolResult, ToolUseError
from adapters import get_backend

# ── WORKFLOWS, DIGITAL WORKERS, INTELLIGENCE, SENTINEL ───────────
# The boot-gap fix's second half: these 4 modules had no brain/shujaa/
# sibling at all before this pass (unlike world_model/memory_bridge/
# planning, which existed since Phases 1-6) - real httpx clients over
# already-real core/api endpoints, added to close the corresponding
# root-level Layer 12 reference files' "cataloged but never called" gap.
import workflows
import digital_workers
import intelligence
import sentinel
import compliance

# ── INFRASTRUCTURE ───────────────────────────────────────────────
from configuration import load as load_config, Config
from evaluation import run_evaluation, quick_check, EvaluationError
import checkpoints
import runtime
import tokenizer

__all__ = [
    # main entry point
    "think", "CognitiveResult", "CognitiveCoreError",
    # reasoning & self-checking
    "reason", "ReasoningMode", "ReasoningResult", "ReasoningError",
    "review", "ReflectionResult", "ReflectionError",
    "check_numeric_consistency", "ValidationResult",
    # planning
    "decompose_goal", "create_and_track_goal", "get_goal", "execute_next_step",
    "get_goal_checkpoints", "DecomposedPlan", "DecomposedStep", "PlanningError",
    # perception & output
    "normalize", "Modality", "NormalizedPerception", "PerceptionError",
    "narrate", "NarrationResult", "NarrationError",
    "list_bundles", "compose", "CompositionResult", "TemplatesError",
    # identity, policy, safety, personality
    "SelfDescription", "parse_self_description",
    "PolicySnapshot", "parse_policy",
    "check_query", "check_capability", "SafetyVerdict", "SafetyAction",
    "apply_personality", "PersonalityName",
    # prompt assembly
    "assemble_prompt", "AssembledPrompt", "prompts",
    # memory & knowledge
    "semantic_search", "semantic_store", "personal_remember", "personal_recall",
    "organizational_list_entities", "organizational_link_decision",
    "organizational_link_knowledge_article", "MemoryBridgeError",
    "create_entity", "get_entity", "get_neighbors", "create_relationship", "find_path",
    "Entity", "Relationship", "WorldModelError",
    # tools & model backends
    "invoke_tool", "ToolResult", "ToolUseError", "get_backend",
    # workflows, digital workers, intelligence, sentinel, compliance
    "workflows", "digital_workers", "intelligence", "sentinel", "compliance",
    # infrastructure
    "load_config", "Config", "run_evaluation", "quick_check", "EvaluationError",
    "checkpoints", "runtime", "tokenizer",
]
