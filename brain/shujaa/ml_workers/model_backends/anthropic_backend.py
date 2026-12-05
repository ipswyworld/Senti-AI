"""
Hosted Claude backend (L-1: "hosted model first"). There is no trained Senti
checkpoint yet, so until one exists the LLM worker can serve a hosted Claude
model through this backend; switching back to a self-hosted model later is
only a MODEL_BACKEND change, no worker code moves.

Uses the official `anthropic` SDK (credentials resolve from ANTHROPIC_API_KEY,
or any other source the SDK supports). Notes on the request shape for the
current models:
  * no `temperature`: Claude Opus 5.5 rejects sampling parameters, so the
    worker's temperature argument is accepted and deliberately not sent;
  * thinking is always on for Opus 5.5; depth is set by `effort`
    (ANTHROPIC_EFFORT, default "medium"), and only `text` blocks are returned;
  * refusals: server-side fallbacks are on ("default" routing), so a request
    declined by the primary model is retried on a fallback model inside the
    same call. If the whole chain still declines, that is raised as a
    ModelBackendError like any other failure.
"""
import anthropic

from .base import ModelBackend, GenerateResult, ModelBackendError

_FALLBACK_BETA = "server-side-fallback-2026-07-01"


class AnthropicBackend(ModelBackend):
    def __init__(self, model: str, effort: str = "medium", fallbacks: bool = True, client=None):
        self.model     = model
        self.effort    = effort
        self.fallbacks = fallbacks
        # The worker has its own retry loop and circuit breaker; one SDK retry
        # covers a transient 429/5xx without multiplying the worker's attempts.
        self._client   = client or anthropic.AsyncAnthropic(max_retries=1)

    @property
    def name(self) -> str:
        return "anthropic"

    async def generate(
        self,
        prompt:       str,
        system:       str = "",
        max_tokens:   int = 512,
        temperature:  float = 0.1,   # accepted for the interface, not sent (see module doc)
        json_mode:    bool = False,
        stop:         list[str] | None = None,
        timeout_secs: float = 30.0,
    ) -> GenerateResult:
        if json_mode:
            prompt = prompt + "\n\nRespond with a single JSON object and nothing else."
        kwargs = {
            "model":         self.model,
            "max_tokens":    max_tokens,
            "messages":      [{"role": "user", "content": prompt}],
            "output_config": {"effort": self.effort},
            "timeout":       timeout_secs,
        }
        if system:
            kwargs["system"] = system
        if stop:
            kwargs["stop_sequences"] = stop
        try:
            if self.fallbacks:
                response = await self._client.beta.messages.create(
                    betas=[_FALLBACK_BETA], fallbacks="default", **kwargs)
            else:
                response = await self._client.messages.create(**kwargs)
        except anthropic.APITimeoutError as e:
            raise ModelBackendError(f"anthropic backend timeout after {timeout_secs}s") from e
        except anthropic.RateLimitError as e:
            raise ModelBackendError(f"anthropic backend rate limited: {e.message}") from e
        except anthropic.APIStatusError as e:
            raise ModelBackendError(f"anthropic backend http {e.status_code}: {e.message}") from e
        except anthropic.APIConnectionError as e:
            raise ModelBackendError(f"anthropic backend connection error: {e}") from e

        if response.stop_reason == "refusal":
            details = getattr(response, "stop_details", None)
            category = getattr(details, "category", None) if details else None
            raise ModelBackendError(f"anthropic backend declined the request (category: {category})")

        text = "".join(b.text for b in response.content if getattr(b, "type", None) == "text").strip()
        usage = getattr(response, "usage", None)
        return GenerateResult(
            text=text,
            model_version=getattr(response, "model", None) or self.model,
            tokens_used=getattr(usage, "output_tokens", 0) or 0,
        )

    async def health(self) -> bool:
        try:
            await self._client.models.retrieve(self.model)
            return True
        except Exception:
            return False
