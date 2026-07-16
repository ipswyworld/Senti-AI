"""
perception/context_builder/ - Assembles context tokens and metadata from active sessions and runtime checkpoints.
"""
import time
from typing import Any, Dict, List, Optional
import runtime
import checkpoints
from memory_bridge import personal_recall

class ContextBuilderError(Exception):
    pass

async def assemble_context(
    session_id: str,
    include_checkpoints: bool = True,
    include_memory: bool = False,
    max_memory_items: int = 5,
    user_id: Optional[str] = None,
    **kwargs
) -> Dict[str, Any]:
    """
    Assembles a unified context structure and formatted context tokens from active sessions.
    Reads current execution status, recent state/checkpoints, and optional memory recall.
    """
    cps = []
    if include_checkpoints:
        try:
            cps = checkpoints.list_for_session(session_id)
        except Exception:
            pass

    # Extract state from the latest checkpoint if available
    latest_state = cps[-1].state if cps else {}
    checkpoint_history = [
        {
            "checkpoint_id": cp.checkpoint_id,
            "label": cp.label,
            "created_at": cp.created_at,
            "state_keys": list(cp.state.keys())
        }
        for cp in cps
    ]

    # Assemble contextual text/tokens
    context_parts = []
    
    # Session metadata header
    context_parts.append(f"=== Session ID: {session_id} ===")
    context_parts.append(f"Active Checkpoint Steps: {len(cps)}")
    if cps:
        context_parts.append(f"Latest Active Label: {cps[-1].label}")

    # Build memory context if requested
    memory_results = []
    target_user_id = user_id or latest_state.get("user_id") or latest_state.get("tenant_id")
    
    if include_memory and target_user_id:
        try:
            # Recall personal memories
            memories = await personal_recall(user_id=target_user_id)
            if memories:
                memory_results = memories[:max_memory_items]
        except Exception:
            pass

    if memory_results:
        context_parts.append("\n[Related Context Memories]")
        for idx, mem in enumerate(memory_results):
            # mem is a dict with columns like value, key, learned_at
            val = mem.get("value")
            key = mem.get("key")
            context_parts.append(f"{idx+1}. {key}: {val}")

    # Build state summary
    if latest_state:
        context_parts.append("\n[Current State Context]")
        for k, v in latest_state.items():
            # Filter large blobs
            if isinstance(v, (str, int, float, bool)) or v is None:
                context_parts.append(f"  {k}: {v}")
            elif isinstance(v, list) and len(v) <= 10:
                context_parts.append(f"  {k}: {v}")
            elif isinstance(v, dict) and len(v) <= 10:
                context_parts.append(f"  {k}: {list(v.keys())}")

    context_text = "\n".join(context_parts)
    
    return {
        "session_id": session_id,
        "checkpoint_count": len(cps),
        "latest_state": latest_state,
        "checkpoint_history": checkpoint_history,
        "context_tokens_raw": context_text,
        "timestamp": time.time()
    }
