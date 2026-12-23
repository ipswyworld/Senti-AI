"""
The Fact-Handle Protocol in llm_worker's narration path (/narrate with `fhp`, and /fhp/render).

The model backend is replaced by a fake that records the prompt it was given and returns a scripted reply, so these
tests check the protocol, not a model: what the model is shown, what reaches the user, and what is logged.
Run: python -m pytest brain/shujaa/ml_workers/test_fhp_narration.py
"""
import json
import os
import sys
from pathlib import Path

import pytest

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

from fastapi.testclient import TestClient  # noqa: E402

import fhp_bridge  # noqa: E402
import llm_worker  # noqa: E402
from model_backends import ModelBackendError  # noqa: E402
from model_backends.base import GenerateResult  # noqa: E402
from senti_ml.reasoning_engine.fhp_render import number_words_in, RENDERER_VERSION  # noqa: E402
from channels.sms.manager import sms_length  # noqa: E402

# PAYE on KES 100,000 under KE-2026-02-01 (NSSF Year 4), as fee::engine returns it.
PAYE_HANDLES = [
    {"id": "f1", "label": "Gross salary", "unit": "KES", "value": 100000.0, "mandatory": False},
    {"id": "f2", "label": "PAYE", "unit": "KES", "value": 19308.35, "mandatory": True},
    {"id": "f3", "label": "NSSF (employee)", "unit": "KES", "value": 6480.0, "mandatory": False},
    {"id": "f4", "label": "SHIF", "unit": "KES", "value": 2750.0, "mandatory": False},
    {"id": "f5", "label": "Housing Levy", "unit": "KES", "value": 1500.0, "mandatory": False},
    {"id": "f6", "label": "Total deductions", "unit": "KES", "value": 30038.35, "mandatory": False},
    {"id": "f7", "label": "Take-home pay", "unit": "KES", "value": 69961.65, "mandatory": True},
]


def fhp(lang="en", channel=None, question_date="2026-12-08", rule_version="KE-2026-02-01"):
    d = {"handles": PAYE_HANDLES, "rule_version": rule_version, "question_date": question_date,
         "jurisdiction": "kenya", "formula_id": "paye_kenya", "lang": lang}
    if channel:
        d["channel"] = channel
    return d


class FakeBackend:
    name = "fake"

    def __init__(self, reply=None, error=False):
        self.reply, self.error, self.calls = reply, error, []

    async def generate(self, prompt, system, max_tokens, temperature, stop, timeout_secs):
        self.calls.append({"prompt": prompt, "system": system})
        if self.error:
            raise ModelBackendError("backend down")
        return GenerateResult(text=self.reply, model_version="fake-1", tokens_used=7)

    async def health(self):
        return True


@pytest.fixture
def client(monkeypatch, tmp_path):
    monkeypatch.setenv("FHP_REPLAY_LOG", str(tmp_path / "replay.jsonl"))
    monkeypatch.delenv("FHP_NARRATION", raising=False)
    # these tests are about narration alone; the R-5 agents (test_agent_challenge_live.py) share the backend
    monkeypatch.setenv("AGENT_CHALLENGE", "off")
    monkeypatch.setattr(llm_worker, "RETRY_BASE_DELAY_S", 0.0)
    # a fresh breaker per test, so failures in one test don't open it for the next
    monkeypatch.setattr(llm_worker, "_breaker", llm_worker.CircuitBreaker(
        llm_worker.CircuitBreakerConfig(llm_worker.CB_FAILURE_THRESHOLD, llm_worker.CB_COOLDOWN_S), name="t"))
    return TestClient(llm_worker.app)


def narrate(client, monkeypatch, backend, **kw):
    monkeypatch.setattr(llm_worker, "backend", backend)
    body = {"query": "Calculate PAYE for KES 100,000", "fee_results": "PAYE KES 19,308.35", "fhp": fhp(**kw)}
    r = client.post("/narrate", json=body)
    assert r.status_code == 200, r.text
    return r.json()


def records(tmp_path):
    p = tmp_path / "replay.jsonl"
    return [json.loads(line) for line in p.read_text(encoding="utf-8").splitlines()] if p.exists() else []


# ---- what the model is shown ---------------------------------------------------------------------------------------

def test_model_is_never_shown_a_value(client, monkeypatch):
    b = FakeBackend("Your PAYE is <f2> and you take home <f7>.")
    narrate(client, monkeypatch, b)
    # the user's own question may contain their salary; only the engine's figures must stay out of the prompt
    seen = (b.calls[0]["prompt"] + b.calls[0]["system"]).replace("Calculate PAYE for KES 100,000", "")
    for h in PAYE_HANDLES:
        v = h["value"]
        for shown in (f"{v:,.2f}", f"{v:.2f}", f"{v:,.0f}", str(int(v))):
            assert shown not in seen, f"value {shown} leaked into the prompt"
    assert "fee_results" not in seen and "PRE-COMPUTED" not in seen
    assert "<f2>" in seen and "<f7>" in seen


# ---- what reaches the user -----------------------------------------------------------------------------------------

def test_good_template_is_rendered_with_the_engine_values(client, monkeypatch):
    out = narrate(client, monkeypatch, FakeBackend("Your PAYE is <f2> and you take home <f7>."))
    assert out["fhp_status"] == "rendered"
    assert out["narration"] == "Your PAYE is KES 19,308.35 and you take home KES 69,961.65."


def test_model_typed_digits_never_reach_the_user(client, monkeypatch):
    out = narrate(client, monkeypatch, FakeBackend("Your PAYE is about KES 19,300 this month."))
    assert out["fhp_status"] == "fallback:literal_digits"
    assert "19,300" not in out["narration"]
    assert "PAYE: KES 19,308.35." in out["narration"] and "Take-home pay: KES 69,961.65." in out["narration"]


def test_model_typed_number_words_never_reach_the_user(client, monkeypatch):
    out = narrate(client, monkeypatch, FakeBackend("Kodi yako ni karibu elfu ishirini."), lang="sw")
    assert out["fhp_status"] == "fallback:literal_number_words"
    assert "karibu" not in out["narration"]
    assert out["narration"].startswith("Mshahara wa jumla: shilingi laki moja.")


def test_reply_citing_no_handle_falls_back(client, monkeypatch):
    out = narrate(client, monkeypatch, FakeBackend("Here is your tax answer."))
    assert out["fhp_status"] == "fallback:no_handles_cited"
    assert "PAYE: KES 19,308.35." in out["narration"]


def test_backend_down_still_gives_the_figures(client, monkeypatch):
    out = narrate(client, monkeypatch, FakeBackend(error=True))
    assert out["fhp_status"] == "fallback:backend_unavailable"
    assert out["model_version"] == "fhp-fixed-template"
    assert "PAYE: KES 19,308.35." in out["narration"]


def test_stale_rule_is_refused_not_rendered(client, monkeypatch):
    out = narrate(client, monkeypatch, FakeBackend("Your PAYE is <f2>."), question_date="2025-03-01")
    assert out["fhp_status"] == "refused:stale_rule"
    assert "KE-2025-02-01" in out["narration"] and "19,308" not in out["narration"]


def test_fhp_off_restores_value_passing(client, monkeypatch):
    monkeypatch.setenv("FHP_NARRATION", "off")
    b = FakeBackend("Your PAYE is KES 19,308.35.")
    out = narrate(client, monkeypatch, b)
    assert out["fhp_status"] is None and out["narration"] == "Your PAYE is KES 19,308.35."
    assert "PAYE KES 19,308.35" in b.calls[0]["prompt"]   # condition P2: the value is in the model's context


# ---- replay records ------------------------------------------------------------------------------------------------

def test_every_answer_and_every_refused_reply_is_logged(client, monkeypatch, tmp_path):
    narrate(client, monkeypatch, FakeBackend("Your PAYE is <f2>."))
    narrate(client, monkeypatch, FakeBackend("Your PAYE is KES 19,300."))
    recs = records(tmp_path)
    # good reply: 1 record; bad reply: the refused model reply + the fixed-template answer
    assert len(recs) == 3
    assert all(r["renderer_version"] == RENDERER_VERSION for r in recs)
    assert recs[0]["rule_versions"] == ["paye_kenya@KE-2026-02-01"]
    assert recs[1]["template"] == "Your PAYE is KES 19,300." and recs[1]["output"]["type"] == "refused"


# ---- SMS / USSD (no model) -----------------------------------------------------------------------------------------

@pytest.mark.parametrize("lang", ["en", "sw"])
def test_sms_render_fits_and_keeps_headline_figures(client, lang):
    r = client.post("/fhp/render", json={"query": "PAYE 100000", "fhp": fhp(lang=lang, channel="sms")})
    out = r.json()
    assert out["status"] == "rendered", out
    parts = out["text"].split("\n")
    assert all(sms_length(p) <= 160 for p in parts)
    if lang == "en":
        assert "PAYE: KES 19,308.35." in out["text"] and "Take-home pay: KES 69,961.65." in out["text"]
    else:
        assert "Kodi ya PAYE: shilingi elfu kumi na tisa mia tatu na nane na senti thelathini na tano." in out["text"]
        assert "Mshahara halisi:" in out["text"]
    assert "Gross salary" not in out["text"] and "Mshahara wa jumla" not in out["text"]


def test_ussd_render_fits_one_screen(client):
    out = client.post("/fhp/render", json={"query": "PAYE 100000", "fhp": fhp(channel="ussd")}).json()
    assert out["status"] == "rendered" and sms_length(out["text"]) <= 182


def test_display_labels_carry_no_numbers():
    for label in list(fhp_bridge._LABEL_SW) + ["P50 runway"]:
        for lang in ("en", "sw"):
            shown = fhp_bridge.display_label(label, lang)
            assert not any(c.isdigit() for c in shown) and not number_words_in(shown), (label, lang, shown)
