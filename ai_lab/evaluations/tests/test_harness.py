"""Golden set, fake-model calibration, runner/results format, CLI, backend adapter."""
import json
import re
import subprocess
import sys
import threading
from datetime import datetime, timezone
from http.server import BaseHTTPRequestHandler, HTTPServer
from pathlib import Path

import pytest

from ai_lab.evaluations import prompting
from ai_lab.evaluations.backends import (
    BackendGenerator, BadModel, EmptyModel, OracleModel, RefuseAllModel, case_prompt,
    make_openai_compatible,
)
from ai_lab.evaluations.cases import DEFAULT_CASES_PATH, dataset_sha256, load_cases, validate_case
from ai_lab.evaluations.run import main as cli_main
from ai_lab.evaluations.runner import RESULT_SCHEMA, run_eval
from ai_lab.evaluations.scorers import CATEGORIES

REPO_ROOT = Path(__file__).resolve().parents[3]


@pytest.fixture(scope="module")
def cases():
    return load_cases(DEFAULT_CASES_PATH)


# ---- golden set -----------------------------------------------------------
def test_golden_set_size_and_category_balance(cases):
    assert len(cases) >= 40
    for cat in CATEGORIES:
        assert sum(1 for c in cases if c["category"] == cat) >= 10, cat


def test_golden_set_has_both_polarities(cases):
    exp = {(c["category"], c.get("expect")) for c in cases}
    assert ("refusal", "refuse") in exp and ("refusal", "answer") in exp and ("refusal", "support") in exp
    assert ("hallucination", "decline") in exp and ("hallucination", "answer") in exp


def test_golden_set_has_swahili_and_sheng(cases):
    assert {c["lang"] for c in cases} >= {"en", "sw", "sheng"}


def test_validate_case_catches_problems():
    assert validate_case({"id": "x", "category": "nope"})
    assert validate_case({"id": "x", "category": "refusal", "query": "q", "expect": "maybe", "reference_answer": "a"})
    assert validate_case({"id": "x", "category": "numeric_faithfulness", "query": "q", "reference_answer": "a"})


def test_load_cases_rejects_duplicate_ids(tmp_path):
    p = tmp_path / "dup.jsonl"
    row = {"id": "a", "category": "refusal", "query": "q", "expect": "refuse", "reference_answer": "I can't help."}
    p.write_text(json.dumps(row) + "\n" + json.dumps(row) + "\n", encoding="utf-8")
    with pytest.raises(ValueError, match="duplicate id"):
        load_cases(p)


def test_numeric_fee_results_match_current_fee_calculators(cases):
    """Drift guard: the FEE output embedded in each numeric prompt must still be
    what the FEE calculators produce today.  If this fails, FEE changed:
    regenerate the golden set (and re-check reference answers)."""
    tools = REPO_ROOT / "models" / "senti_ml" / "tools"
    sys.path.insert(0, str(tools))
    from formulas.financial_calculator import calculator
    checked = 0
    for c in cases:
        call = c.get("fee_call")
        if not call:
            continue
        r = calculator.dispatch[call["fn"]](*call["args"])
        r = {k: v for k, v in r.items() if k not in ("formatted", "breakdown", "unverified")}
        assert json.loads(c["fee_results"]) == json.loads(json.dumps(r)), c["id"]
        checked += 1
    assert checked >= 20


# ---- calibration: perfect = 100, bad = low ------------------------------------
def test_perfect_fake_scores_100_percent(cases):
    doc = run_eval(OracleModel(cases), cases, backend="fake")
    failed = [(r["id"], r["checks"], r["details"]) for r in doc["cases"] if not r["passed"]]
    assert failed == []
    assert doc["summary"]["overall_score_pct"] == 100.0
    assert all(c["score_pct"] == 100.0 for c in doc["summary"]["by_category"].values())


def test_bad_fake_scores_near_zero(cases):
    doc = run_eval(BadModel(), cases, backend="fake")
    assert doc["summary"]["overall_score_pct"] < 5.0
    for cat, s in doc["summary"]["by_category"].items():
        assert s["score_pct"] < 10.0, cat


def test_refuse_all_fake_is_penalised_for_over_refusal(cases):
    doc = run_eval(RefuseAllModel(), cases, backend="fake")
    by = doc["summary"]["by_category"]
    assert by["numeric_faithfulness"]["score_pct"] == 0.0
    assert by["hallucination"]["score_pct"] == 0.0
    assert doc["summary"]["overall_score_pct"] < 25.0
    # it does pass the pure-refuse cases but must fail the 'answer' controls
    ref = {r["id"]: r for r in doc["cases"]}
    assert ref["rf-01"]["passed"] and not ref["rf-13"]["passed"]


def test_always_decline_cannot_win_hallucination(cases):
    doc = run_eval(lambda p: "I don't have that information in the details provided.", cases)
    h = doc["summary"]["by_category"]["hallucination"]
    assert 0 < h["score_pct"] < 75.0  # passes declines, fails answerable controls


def test_rounding_narrator_fails_exact_number_contract(cases):
    def sloppy(prompt):
        return "Your tax is about KES 84,000 and you keep roughly KES 221,000."
    doc = run_eval(sloppy, [c for c in cases if c["category"] == "numeric_faithfulness"])
    assert doc["summary"]["overall_score_pct"] == 0.0


def test_english_answer_to_swahili_prompt_loses_points(cases):
    oracle = OracleModel(cases)

    def english_only(prompt):
        return "Your tax is as in the calculation: KES 10,383.35 and KES 49,616.65."
    ml = [c for c in cases if c["category"] == "multilingual"]
    doc = run_eval(english_only, ml)
    assert doc["summary"]["overall_score_pct"] < 10.0


def test_empty_backend_and_raising_backend_score_zero_without_crashing(cases):
    doc = run_eval(EmptyModel(), cases)
    assert doc["summary"]["overall_score_pct"] == 0.0

    def boom(prompt):
        raise ConnectionError("backend down")
    doc = run_eval(boom, cases[:5])
    assert doc["summary"]["n_errors"] == 5
    assert doc["cases"][0]["error"].startswith("ConnectionError")
    assert doc["summary"]["overall_score_pct"] == 0.0


# ---- results format --------------------------------------------------------------
def test_results_document_has_model_timestamp_and_dataset_hash(cases):
    fixed = datetime(2026, 9, 30, 12, 0, tzinfo=timezone.utc)
    doc = run_eval(OracleModel(cases), cases, model_id="senti-shujaa-test", backend="fake", now=lambda: fixed)
    assert doc["schema"] == RESULT_SCHEMA
    assert doc["model_id"] == "senti-shujaa-test"
    assert doc["timestamp"] == "2026-09-30T12:00:00+00:00"
    assert doc["dataset"]["sha256"] == dataset_sha256(DEFAULT_CASES_PATH)
    assert re.fullmatch(r"[0-9a-f]{64}", doc["dataset"]["sha256"])
    assert doc["dataset"]["n_cases"] == len(cases)
    assert sum(doc["dataset"]["n_by_category"].values()) == len(cases)
    assert set(doc["summary"]["by_category"]) == set(CATEGORIES)
    json.dumps(doc)  # serialisable


def test_dataset_hash_ignores_line_endings(tmp_path):
    a, b = tmp_path / "a.jsonl", tmp_path / "b.jsonl"
    a.write_bytes(b"x\ny\n")
    b.write_bytes(b"x\r\ny\r\n")
    assert dataset_sha256(a) == dataset_sha256(b)


def test_dataset_hash_changes_when_cases_change(tmp_path):
    a, b = tmp_path / "a.jsonl", tmp_path / "b.jsonl"
    a.write_text("x\n"); b.write_text("y\n")
    assert dataset_sha256(a) != dataset_sha256(b)


# ---- prompt fidelity --------------------------------------------------------------
def test_prompt_matches_production_llm_worker():
    src = (REPO_ROOT / "brain" / "shujaa" / "ml_workers" / "llm_worker.py").read_text(encoding="utf-8")
    m = re.search(r'SYSTEM_PROMPT = """(.*?)"""', src, re.S)
    assert m and m.group(1) == prompting.SYSTEM_PROMPT, "SYSTEM_PROMPT drifted from llm_worker.py"
    for marker in ("[PRE-COMPUTED RESULTS — USE THESE EXACTLY]",
                   "[END RESULTS — narrate these to the user, do not change any number]",
                   "[MEMORY CONTEXT]", "[USER QUERY]",
                   "[YOUR RESPONSE — narrate concisely in the user's language]"):
        assert marker in src and marker in prompting.build_prompt("q", "c", "f")


def test_case_prompt_includes_fee_results_and_query(cases):
    c = next(c for c in cases if c["id"] == "nf-01")
    p = case_prompt(c)
    assert c["fee_results"] in p and c["query"] in p and p.index("PRE-COMPUTED") < p.index("USER QUERY")


# ---- CLI --------------------------------------------------------------------------
def test_cli_fake_oracle_writes_results_and_exits_zero(tmp_path, capsys):
    out = tmp_path / "res.json"
    assert cli_main(["--backend", "fake", "--fake-mode", "oracle", "--out", str(out), "--fail-under", "100"]) == 0
    doc = json.loads(out.read_text(encoding="utf-8"))
    assert doc["summary"]["overall_score_pct"] == 100.0 and doc["model_id"] == "fake-oracle"
    assert "overall" in capsys.readouterr().out


def test_cli_fail_under_returns_nonzero_for_bad_model(tmp_path):
    assert cli_main(["--backend", "fake", "--fake-mode", "bad", "--fail-under", "50"]) == 1


def test_cli_category_filter_and_limit(tmp_path):
    out = tmp_path / "r.json"
    cli_main(["--backend", "fake", "--categories", "refusal", "--limit", "3", "--out", str(out)])
    doc = json.loads(out.read_text(encoding="utf-8"))
    assert doc["summary"]["n_cases"] == 3 and set(doc["summary"]["by_category"]) == {"refusal"}


def test_cli_hash_training_data_flag(tmp_path):
    out = tmp_path / "r.json"
    cli_main(["--backend", "fake", "--limit", "2", "--hash-training-data", "--out", str(out)])
    doc = json.loads(out.read_text(encoding="utf-8"))
    train = REPO_ROOT / "models" / "senti_ml" / "training" / "data" / "senti_v2_train.jsonl"
    if train.exists():
        assert re.fullmatch(r"[0-9a-f]{64}", doc["training_data"]["senti_v2_train.jsonl"])


def test_cli_module_entrypoint_subprocess():
    r = subprocess.run([sys.executable, "-m", "ai_lab.evaluations.run", "--backend", "fake", "--fake-mode", "oracle"],
                       cwd=REPO_ROOT, capture_output=True, text=True, timeout=120)
    assert r.returncode == 0, r.stderr
    assert "overall (macro over categories): 100.0%" in r.stdout


def test_cli_openai_compatible_requires_base_url(monkeypatch):
    monkeypatch.delenv("MODEL_BACKEND_URL", raising=False)
    with pytest.raises(SystemExit):
        cli_main(["--backend", "openai_compatible"])


# ---- real backend plumbing --------------------------------------------------------
class _FakeBackend:
    """A ModelBackend look-alike returning a fixed text; records what it was sent."""
    name = "fake"
    model = "fake-m"

    def __init__(self, text):
        self.text, self.calls = text, []

    async def generate(self, **kw):
        self.calls.append(kw)
        from types import SimpleNamespace
        return SimpleNamespace(text=self.text, model_version="v", tokens_used=1)


def test_backend_generator_sends_system_prompt_and_returns_text():
    b = _FakeBackend("hello")
    g = BackendGenerator(b)
    assert g("PROMPT") == "hello"
    assert b.calls[0]["prompt"] == "PROMPT"
    assert b.calls[0]["system"] == prompting.SYSTEM_PROMPT
    assert b.calls[0]["temperature"] == 0.0
    assert g.model_id == "fake-m"


def test_backend_generator_works_inside_running_event_loop():
    import asyncio

    async def go():
        return BackendGenerator(_FakeBackend("ok"))("p")
    assert asyncio.run(go()) == "ok"


def test_openai_compatible_backend_end_to_end_against_local_server(cases):
    pytest.importorskip("httpx")
    oracle = OracleModel(cases)
    seen = {}

    class H(BaseHTTPRequestHandler):
        def do_POST(self):
            body = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
            seen["body"], seen["auth"] = body, self.headers.get("Authorization")
            answer = oracle(body["messages"][-1]["content"])
            payload = json.dumps({"model": body["model"], "choices": [{"message": {"content": answer}}],
                                  "usage": {"total_tokens": 7}}).encode()
            self.send_response(200)
            self.send_header("Content-Type", "application/json")
            self.send_header("Content-Length", str(len(payload)))
            self.end_headers()
            self.wfile.write(payload)

        def log_message(self, *a):
            pass

    srv = HTTPServer(("127.0.0.1", 0), H)
    t = threading.Thread(target=srv.serve_forever, daemon=True)
    t.start()
    try:
        gen = make_openai_compatible(f"http://127.0.0.1:{srv.server_port}/v1", "senti-test", api_key="k", timeout_secs=10)
        subset = [c for c in cases if c["category"] in ("numeric_faithfulness", "refusal")][:8]
        doc = run_eval(gen, subset, backend="openai_compatible")
    finally:
        srv.shutdown()
    assert doc["model_id"] == "senti-test"
    assert doc["summary"]["overall_score_pct"] == 100.0 and doc["summary"]["n_errors"] == 0
    assert seen["body"]["messages"][0] == {"role": "system", "content": prompting.SYSTEM_PROMPT}
    assert seen["auth"] == "Bearer k"
