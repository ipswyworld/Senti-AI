"""Tests for the hosted Claude backend (L-1), against a fake SDK client: no network, no API key.

  python -m pytest brain/shujaa/ml_workers/tests -q
"""
import asyncio
import pathlib
import sys
from types import SimpleNamespace

import anthropic
import httpx
import pytest

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]))

from model_backends import get_backend, ModelBackendError  # noqa: E402
from model_backends.anthropic_backend import AnthropicBackend  # noqa: E402


def _response(text="hello", stop_reason="end_turn", category=None, output_tokens=7):
    return SimpleNamespace(
        content=[SimpleNamespace(type="thinking", thinking=""), SimpleNamespace(type="text", text=text)],
        stop_reason=stop_reason,
        stop_details=SimpleNamespace(category=category) if category else None,
        model="claude-opus-5-5",
        usage=SimpleNamespace(output_tokens=output_tokens),
    )


class _Messages:
    def __init__(self, result):
        self.result, self.calls = result, []

    async def create(self, **kwargs):
        self.calls.append(kwargs)
        if isinstance(self.result, Exception):
            raise self.result
        return self.result


def _client(result):
    beta, plain = _Messages(result), _Messages(result)
    return SimpleNamespace(beta=SimpleNamespace(messages=beta), messages=plain), beta, plain


def run(coro):
    return asyncio.run(coro)


def test_returns_only_text_blocks_and_output_tokens():
    client, beta, _ = _client(_response("The VAT is 160."))
    out = run(AnthropicBackend("claude-opus-5-5", client=client).generate("q", system="sys", stop=["[USER"]))
    assert (out.text, out.model_version, out.tokens_used) == ("The VAT is 160.", "claude-opus-5-5", 7)
    sent = beta.calls[0]
    assert sent["system"] == "sys" and sent["stop_sequences"] == ["[USER"]
    assert sent["output_config"] == {"effort": "medium"}
    assert sent["fallbacks"] == "default" and sent["betas"] == ["server-side-fallback-2026-07-01"]
    assert "temperature" not in sent  # rejected by Opus 5.5: must never be sent


def test_fallbacks_off_uses_the_plain_endpoint_and_omits_empty_fields():
    client, beta, plain = _client(_response())
    run(AnthropicBackend("claude-opus-5-5", fallbacks=False, client=client).generate("q"))
    assert beta.calls == [] and len(plain.calls) == 1
    assert "system" not in plain.calls[0] and "stop_sequences" not in plain.calls[0]


def test_refusal_is_a_backend_error_with_its_category():
    client, _, _ = _client(_response(stop_reason="refusal", category="cyber"))
    with pytest.raises(ModelBackendError, match="declined.*cyber"):
        run(AnthropicBackend("claude-opus-5-5", client=client).generate("q"))


@pytest.mark.parametrize("exc", [
    anthropic.APIConnectionError(request=httpx.Request("POST", "https://api.anthropic.com/v1/messages")),
    anthropic.APITimeoutError(request=httpx.Request("POST", "https://api.anthropic.com/v1/messages")),
    anthropic.RateLimitError("slow down", response=httpx.Response(429, request=httpx.Request("POST", "https://x")), body=None),
    anthropic.InternalServerError("boom", response=httpx.Response(500, request=httpx.Request("POST", "https://x")), body=None),
])
def test_sdk_errors_become_model_backend_errors(exc):
    # The worker's retry loop and circuit breaker only understand ModelBackendError.
    client, _, _ = _client(exc)
    with pytest.raises(ModelBackendError):
        run(AnthropicBackend("claude-opus-5-5", client=client).generate("q"))


def test_json_mode_asks_for_json_in_the_prompt():
    client, beta, _ = _client(_response("{}"))
    run(AnthropicBackend("claude-opus-5-5", client=client).generate("classify this", json_mode=True))
    assert beta.calls[0]["messages"][0]["content"].endswith("single JSON object and nothing else.")


def test_factory_selects_it_from_env(monkeypatch):
    monkeypatch.setenv("MODEL_BACKEND", "anthropic")
    monkeypatch.setenv("ANTHROPIC_API_KEY", "test-key-not-real")
    monkeypatch.setenv("ANTHROPIC_EFFORT", "low")
    monkeypatch.setenv("ANTHROPIC_FALLBACKS", "off")
    b = get_backend()
    assert isinstance(b, AnthropicBackend) and b.name == "anthropic"
    assert (b.model, b.effort, b.fallbacks) == ("claude-opus-5-5", "low", False)
