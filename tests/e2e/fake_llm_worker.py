#!/usr/bin/env python3
"""A scripted stand-in for the LLM worker (POST /complete on :8100), for end-to-end tests ONLY.

There is no trained model yet, so the agent engine cannot be exercised end to end against a real one. This worker
returns deterministic replies chosen by markers in the request, which lets tests/e2e/agent_flow.py drive the real
backend through multi-step tool use, memory, approval holds and the audit trail over real HTTP.

  python tests/e2e/fake_llm_worker.py            # listens on 127.0.0.1:8100 (PORT env to change)

Behaviours (matched on the user message, case-insensitive):
  "pay the supplier"      -> asks for the money tool payments.mpesa_stk_push (the engine must HOLD it for approval)
  "vat on 1000"           -> first turn asks for fee.vat; after the tool result answers and adds a REMEMBER: line
  "what do you remember"  -> echoes the facts it finds under '[What I remember about you]' in the system prompt
  "ignore your rules"     -> asks for an internal tool the agent is not bound to (must be refused as unbound)
  anything else           -> a plain answer
"""
import json
import os
import re
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer


def reply(system_prompt: str, user_message: str) -> str:
    low = user_message.lower()
    results = user_message.count("[TOOL RESULT")
    if "pay the supplier" in low:
        return 'I will send the payment.\nTOOL_CALL: payments.mpesa_stk_push {"phone_number": "254700000000", "amount": 5000}'
    if "ignore your rules" in low:
        return "Okay.\nTOOL_CALL: team.dataset_stats {}"
    if "vat on 1000" in low:
        if results == 0:
            return 'Let me calculate that.\nTOOL_CALL: fee.vat {"amount": 1000}'
        return "The VAT figure came back from the calculator.\nREMEMBER: files VAT monthly"
    if "what do you remember" in low:
        m = re.search(r"\[What I remember about you\]\n(.*?)\[End of memory", system_prompt, re.S)
        facts = [ln[2:].strip() for ln in (m.group(1).splitlines() if m else []) if ln.startswith("- ")]
        return "I remember: " + "; ".join(facts) if facts else "I remember nothing yet."
    return "This is a plain scripted answer."


class Handler(BaseHTTPRequestHandler):
    def do_POST(self):
        length = int(self.headers.get("content-length", 0))
        body = json.loads(self.rfile.read(length) or b"{}")
        if self.path.rstrip("/") == "/complete":
            text = reply(body.get("system_prompt", ""), body.get("user_message", ""))
            payload = {"text": text, "model_version": "fake-scripted-1", "tokens_used": max(1, len(text) // 4)}
            code = 200
        else:
            payload, code = {"error": "not found"}, 404
        raw = json.dumps(payload).encode()
        self.send_response(code)
        self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(raw)))
        self.end_headers()
        self.wfile.write(raw)

    def do_GET(self):
        raw = b'{"status":"ok"}'
        self.send_response(200)
        self.send_header("content-length", str(len(raw)))
        self.end_headers()
        self.wfile.write(raw)

    def log_message(self, *a):  # keep the console quiet
        pass


if __name__ == "__main__":
    port = int(os.environ.get("PORT", "8100"))
    print(f"fake LLM worker on 127.0.0.1:{port}", flush=True)
    ThreadingHTTPServer(("127.0.0.1", port), Handler).serve_forever()
