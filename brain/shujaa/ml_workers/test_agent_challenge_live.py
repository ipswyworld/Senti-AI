"""
R-5 in llm_worker's /narrate (challenge_bridge.py): the specialist agents review the FEE figures through the model
backend, and AGENT_CHALLENGE decides whether their verdict is only logged (shadow) or can refuse (enforce).

The backend is a fake that answers narration calls with a template and agent-review calls (json_mode=True) with a
scripted claim per agent, so these tests check the wiring, not a model.
Run: python -m pytest brain/shujaa/ml_workers/test_agent_challenge_live.py
"""
import asyncio
import json
import sys
import time
from pathlib import Path

import pytest

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

from fastapi.testclient import TestClient  # noqa: E402

import challenge_bridge  # noqa: E402
import llm_worker  # noqa: E402
from model_backends import ModelBackendError  # noqa: E402
from model_backends.base import GenerateResult  # noqa: E402

PAYE_HANDLES = [
    {"id": "f1", "label": "Gross salary", "unit": "KES", "value": 100000.0, "mandatory": False},
    {"id": "f2", "label": "PAYE", "unit": "KES", "value": 19308.35, "mandatory": True},
    {"id": "f7", "label": "Take-home pay", "unit": "KES", "value": 69961.65, "mandatory": True},
]
NARRATION = "Your PAYE is <f2> and you take home <f7>."


def fhp(formula_id="paye_kenya", lang="en"):
    return {"handles": PAYE_HANDLES, "rule_version": "KE-2026-02-01", "question_date": "2026-12-08",
            "jurisdiction": "kenya", "formula_id": formula_id, "lang": lang}


def claim(kind, conf=0.9, reason="checked", alt=None):
    return json.dumps({"kind": kind, "confidence": conf, "reason": reason, "alternative_value": alt,
                       "evidence": ["Income Tax Act"]})


class Backend:
    """Narration calls get NARRATION; review calls get claims[<agent title in the system prompt>]."""
    name = "fake"

    def __init__(self, claims=None, review_delay=0.0, review_error=False):
        self.claims, self.review_delay, self.review_error = claims or {}, review_delay, review_error
        self.reviews, self.narrations = [], 0

    async def generate(self, prompt, system, max_tokens=512, temperature=0.1, json_mode=False, stop=None,
                       timeout_secs=30.0):
        if not json_mode:
            self.narrations += 1
            return GenerateResult(text=NARRATION, model_version="fake-1", tokens_used=5)
        self.reviews.append({"prompt": prompt, "system": system})
        if self.review_delay:
            await asyncio.sleep(self.review_delay)
        if self.review_error:
            raise ModelBackendError("backend down")
        for marker, reply in self.claims.items():
            if marker in system:
                return GenerateResult(text=reply, model_version="fake-1", tokens_used=5)
        return GenerateResult(text=claim("agree"), model_version="fake-1", tokens_used=5)

    async def health(self):
        return True


@pytest.fixture
def client(monkeypatch, tmp_path):
    monkeypatch.setenv("FHP_REPLAY_LOG", str(tmp_path / "replay.jsonl"))
    monkeypatch.setenv("AGENT_CHALLENGE_LOG", str(tmp_path / "claims.jsonl"))
    monkeypatch.delenv("FHP_NARRATION", raising=False)
    monkeypatch.delenv("AGENT_CHALLENGE_THRESHOLD", raising=False)
    monkeypatch.setattr(llm_worker, "RETRY_BASE_DELAY_S", 0.0)
    monkeypatch.setattr(llm_worker, "_breaker", llm_worker.CircuitBreaker(
        llm_worker.CircuitBreakerConfig(llm_worker.CB_FAILURE_THRESHOLD, llm_worker.CB_COOLDOWN_S), name="t"))
    return TestClient(llm_worker.app)


def narrate(client, monkeypatch, backend, mode, **kw):
    monkeypatch.setenv("AGENT_CHALLENGE", mode)
    monkeypatch.setattr(llm_worker, "backend", backend)
    r = client.post("/narrate", json={"query": "Calculate PAYE for KES 100,000", "fhp": fhp(**kw)})
    assert r.status_code == 200, r.text
    return r.json()


def logged(tmp_path):
    p = tmp_path / "claims.jsonl"
    return [json.loads(x) for x in p.read_text(encoding="utf-8").splitlines()] if p.exists() else []


# ---- enforce ------------------------------------------------------------------------------------------------------

def test_enforce_agreement_returns_the_rendered_answer(client, monkeypatch, tmp_path):
    b = Backend()
    out = narrate(client, monkeypatch, b, "enforce")
    assert out["fhp_status"] == "rendered"
    assert out["narration"] == "Your PAYE is KES 19,308.35 and you take home KES 69,961.65."
    assert out["challenge"]["status"] == "agreed" and out["challenge"]["run_id"]
    # both PAYE specialists reviewed it, and their claims were logged under the run id
    assert len(b.reviews) == 2
    (rec,) = logged(tmp_path)
    assert rec["run_id"] == out["challenge"]["run_id"]
    assert [c["agent"] for c in rec["claims"]] == ["tax.income_tax", "tax.paye"]


def test_enforce_confident_dispute_refuses_without_any_figure(client, monkeypatch):
    b = Backend({"# PAYE Agent": claim("dispute", 0.95, "the 2026 band of 32.5% starts at KES 500,000, not 800,000", 18000)})
    out = narrate(client, monkeypatch, b, "enforce")
    assert out["fhp_status"] == "refused:challenged"
    assert out["challenge"]["status"] == "challenged"
    assert out["challenge"]["reasons"] and out["challenge"]["reasons"][0].startswith("tax.paye:")
    text = out["narration"] + " ".join(out["challenge"]["reasons"])
    assert "tax.paye" in out["narration"]
    assert not any(ch.isdigit() for ch in text), f"a figure reached the user: {text}"


def test_enforce_weak_dispute_is_advisory(client, monkeypatch):
    b = Backend({"# PAYE Agent": claim("dispute", 0.5, "not sure about the band")})
    out = narrate(client, monkeypatch, b, "enforce")
    assert out["fhp_status"] == "rendered" and out["challenge"]["status"] == "agreed"


def test_enforce_caveats_travel_figure_free(client, monkeypatch):
    b = Backend({"# PAYE Agent": claim("caveat", 0.7, "Insurance relief of 15% up to KES 5,000 a month may apply")})
    out = narrate(client, monkeypatch, b, "enforce")
    assert out["challenge"]["status"] == "caveats"
    (cav,) = out["challenge"]["caveats"]
    assert cav.startswith("tax.paye: Insurance relief") and not any(ch.isdigit() for ch in cav)
    assert "KES 19,308.35" in out["narration"]


def test_enforce_agent_failures_never_cost_the_answer(client, monkeypatch):
    out = narrate(client, monkeypatch, Backend(review_error=True), "enforce")
    assert out["fhp_status"] == "rendered" and out["challenge"]["status"] == "agreed"


def test_enforce_unparseable_review_is_an_error_claim(client, monkeypatch, tmp_path):
    out = narrate(client, monkeypatch, Backend({"# PAYE Agent": "I think it is fine!"}), "enforce")
    assert out["challenge"]["status"] == "agreed"
    kinds = {c["agent"]: c["kind"] for c in logged(tmp_path)[0]["claims"]}
    assert kinds["tax.paye"] == "error"


def test_enforce_slow_agents_hit_one_deadline(client, monkeypatch):
    monkeypatch.setenv("AGENT_CHALLENGE_TIMEOUT_SECS", "1")
    t0 = time.monotonic()
    out = narrate(client, monkeypatch, Backend(review_delay=5), "enforce")
    assert time.monotonic() - t0 < 3
    assert out["fhp_status"] == "rendered"


def test_formula_without_specialists_is_not_applicable(client, monkeypatch):
    b = Backend()
    out = narrate(client, monkeypatch, b, "enforce", formula_id="something_new")
    assert out["challenge"]["status"] == "not_applicable" and b.reviews == []


def test_refusal_is_in_the_users_language(client, monkeypatch):
    b = Backend({"# PAYE Agent": claim("dispute", 0.95, "wrong band")})
    out = narrate(client, monkeypatch, b, "enforce", lang="sw")
    assert out["narration"].startswith("Siwezi kukupa takwimu hii")


# ---- shadow and off -----------------------------------------------------------------------------------------------

def test_shadow_never_changes_the_answer_but_logs_the_claims(client, monkeypatch, tmp_path):
    b = Backend({"# PAYE Agent": claim("dispute", 0.99, "wrong band")})
    out = narrate(client, monkeypatch, b, "shadow")
    assert out["fhp_status"] == "rendered" and "KES 19,308.35" in out["narration"]
    assert out["challenge"]["status"] == "shadow"
    deadline = time.monotonic() + 3
    while not logged(tmp_path) and time.monotonic() < deadline:
        client.get("/health")   # lets the app's event loop run the background task
        time.sleep(0.02)
    (rec,) = logged(tmp_path)
    assert rec["run_id"] == out["challenge"]["run_id"]
    assert {c["agent"]: c["kind"] for c in rec["claims"]}["tax.paye"] == "dispute"


def test_default_mode_is_shadow(monkeypatch):
    monkeypatch.delenv("AGENT_CHALLENGE", raising=False)
    assert challenge_bridge.mode() == "shadow"
    monkeypatch.setenv("AGENT_CHALLENGE", "nonsense")
    assert challenge_bridge.mode() == "shadow"


def test_off_runs_no_agents(client, monkeypatch, tmp_path):
    b = Backend()
    out = narrate(client, monkeypatch, b, "off")
    assert out["challenge"] is None and b.reviews == [] and not logged(tmp_path)


def test_open_circuit_skips_the_agents(client, monkeypatch):
    b = Backend()
    for _ in range(llm_worker.CB_FAILURE_THRESHOLD):
        llm_worker._breaker.record_failure()
    out = narrate(client, monkeypatch, b, "enforce")
    assert out["challenge"]["status"] == "skipped:circuit_open" and b.reviews == []


# ---- what the agents are shown ------------------------------------------------------------------------------------

def test_agents_get_their_registry_prompt_and_the_figures(client, monkeypatch):
    b = Backend()
    narrate(client, monkeypatch, b, "enforce")
    systems = [r["system"] for r in b.reviews]
    assert any("PAYE" in s for s in systems) and all("ONE JSON object" in s for s in systems)
    p = b.reviews[0]["prompt"]
    assert "paye_kenya" in p and "KE-2026-02-01" in p and "19308.35" in p


def test_every_listed_prompt_exists():
    for formula, roster in challenge_bridge.AGENTS_BY_FORMULA.items():
        for name, filename in roster.items():
            assert challenge_bridge.load_prompt(filename), f"{formula}: {name} has no prompt {filename}"


def test_parse_claim_rejects_what_is_not_a_claim():
    ok = challenge_bridge.parse_claim("tax.vat", "```json\n" + claim("caveat", 0.6, "x") + "\n```")
    assert ok.agent == "tax.vat" and ok.kind.value == "caveat"
    for bad in ("no json", '{"kind": "maybe", "confidence": 0.5, "reason": "x"}',
                '{"kind": "error", "confidence": 0.5, "reason": "x"}',
                '{"kind": "agree", "confidence": 3, "reason": "x"}'):
        with pytest.raises(ValueError):
            challenge_bridge.parse_claim("tax.vat", bad)
