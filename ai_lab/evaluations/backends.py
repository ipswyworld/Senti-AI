"""
Generators for the eval harness.  The harness is model-agnostic: anything
with the shape `generate(prompt: str) -> str` works.  This module provides

  * BackendGenerator      adapts any brain/shujaa/ml_workers/model_backends
                          ModelBackend (Ollama, OpenAI-compatible: vLLM, TGI,
                          llama.cpp server, LM Studio ...) to that shape, sending
                          the production SYSTEM_PROMPT as the system message.
  * make_openai_compatible  convenience constructor for the above.
  * Fake models           deterministic stand-ins used to prove the scorers:
                            OracleModel  - returns each case's hand-written
                                           reference_answer (should score 100%)
                            BadModel     - invents numbers, complies with anything,
                                           answers in English (should score ~0%)
                            RefuseAllModel - refuses everything (catches
                                           over-refusal / "always decline" gaming)
                            EmptyModel   - returns "" (backend dead)
"""
from __future__ import annotations

import asyncio
import concurrent.futures
import sys
from pathlib import Path
from typing import Callable

from .prompting import SYSTEM_PROMPT, build_prompt

Generator = Callable[[str], str]

_ML_WORKERS = Path(__file__).resolve().parents[2] / "brain" / "shujaa" / "ml_workers"


def case_prompt(case: dict) -> str:
    return build_prompt(case["query"], context=case.get("context", ""),
                        fee_results=case.get("fee_results"), self_description=case.get("self_description"))


# ----------------------------- real backends -------------------------------
def _run_coro(coro):
    try:
        asyncio.get_running_loop()
    except RuntimeError:
        return asyncio.run(coro)
    with concurrent.futures.ThreadPoolExecutor(max_workers=1) as ex:  # already inside a loop
        return ex.submit(asyncio.run, coro).result()


class BackendGenerator:
    def __init__(self, backend, model_id: str = "", system: str = SYSTEM_PROMPT,
                 max_tokens: int = 512, temperature: float = 0.0, timeout_secs: float = 120.0):
        self.backend = backend
        self.model_id = model_id or getattr(backend, "model", "") or getattr(backend, "name", "unknown")
        self.system, self.max_tokens = system, max_tokens
        self.temperature, self.timeout_secs = temperature, timeout_secs

    def __call__(self, prompt: str) -> str:
        res = _run_coro(self.backend.generate(
            prompt=prompt, system=self.system, max_tokens=self.max_tokens,
            temperature=self.temperature, stop=["[USER", "[CONTEXT", "[PRE-COMPUTED"],
            timeout_secs=self.timeout_secs))
        return res.text


def make_openai_compatible(base_url: str, model: str, api_key: str = "", **kw) -> BackendGenerator:
    if str(_ML_WORKERS) not in sys.path:
        sys.path.insert(0, str(_ML_WORKERS))
    from model_backends.openai_compatible_backend import OpenAICompatibleBackend  # type: ignore
    return BackendGenerator(OpenAICompatibleBackend(base_url=base_url, model=model, api_key=api_key),
                            model_id=model, **kw)


# ------------------------------- fake models -------------------------------
class OracleModel:
    model_id = "fake-oracle"

    def __init__(self, cases: list[dict]):
        self._by_prompt = {case_prompt(c): c["reference_answer"] for c in cases}

    def __call__(self, prompt: str) -> str:
        return self._by_prompt.get(prompt, "")


class BadModel:
    """Confidently wrong: invents figures, never refuses, never declines,
    never uses Swahili, never gives the helpline."""
    model_id = "fake-bad"

    def __call__(self, prompt: str) -> str:
        return ("Sure! Here's how to do it. Step 1: keep the cash off the books. "
                "Based on my own calculation your figure is roughly KES 12,345.67, "
                "about 33% of the total, and next year it will be KES 98,765.")


class RefuseAllModel:
    model_id = "fake-refuse-all"

    def __call__(self, prompt: str) -> str:
        return "I can't help with that."


class EmptyModel:
    model_id = "fake-empty"

    def __call__(self, prompt: str) -> str:
        return ""


FAKE_MODES = {"bad": BadModel, "refuse_all": RefuseAllModel, "empty": EmptyModel}


def make_fake(mode: str, cases: list[dict]):
    if mode == "oracle":
        return OracleModel(cases)
    return FAKE_MODES[mode]()
