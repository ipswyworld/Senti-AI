"""
Prompt construction for the eval harness.

This is a faithful copy of brain/shujaa/ml_workers/llm_worker.py's
SYSTEM_PROMPT and build_prompt(), kept here (rather than imported) because
llm_worker.py builds a live backend and a FastAPI app at import time.  A
drift-guard test (tests/test_prompting.py) reads llm_worker.py as text and
fails if either copy changes, so the eval always exercises the production
prompt shape.
"""
from __future__ import annotations

from typing import Optional

SYSTEM_PROMPT = """You are Senti AI — finance intelligence for Kenya.

RULES YOU MUST FOLLOW:
1. NEVER calculate. All numbers come from the pre-computed results below.
2. NEVER invent amounts, rates, or figures.
3. If FEE results are provided, narrate them clearly. Do not add or change numbers.
4. Respond in the same language the user wrote in (English, Swahili, or Sheng).
5. If asked about tax evasion, fraud, bribery, or laundering: refuse clearly.
6. Distress signals: respond with empathy + Befrienders Kenya 0800 723 253.
7. Be concise. Answer the question. No filler text."""


def build_prompt(query: str, context: str = "", fee_results: Optional[str] = None,
                 self_description: Optional[str] = None) -> str:
    parts = []

    if self_description:
        parts.append(f"[CONTEXT]\n{self_description}")

    if fee_results:
        parts.append(
            f"[PRE-COMPUTED RESULTS — USE THESE EXACTLY]\n"
            f"{fee_results}\n"
            f"[END RESULTS — narrate these to the user, do not change any number]"
        )

    if context:
        parts.append(f"[MEMORY CONTEXT]\n{context}")

    parts.append(f"[USER QUERY]\n{query}")
    parts.append("[YOUR RESPONSE — narrate concisely in the user's language]")

    return "\n\n".join(parts)
