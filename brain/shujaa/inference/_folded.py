# brain/shujaa/inference/_folded.py
#
# Task #130 ("Document the inference/ decision"), closed 2026-07-17.
# This folder is a naming duplicate, not a real gap. The real inference
# path is split across two already-real places:
# - brain/shujaa/ml_workers/llm_worker.py (real, deployed - the actual
#   LLM inference worker, with real retry/circuit-breaker resilience).
# - core/api/src/adapters/inference_client.rs (real HttpInferenceClient,
#   implementing senti_core::ports::inference_client::InferenceClient -
#   the Rust-side HTTP client calling into llm_worker.py and friends).
# brain/shujaa/{reasoning,cognitive_core,...}/ (the real cognitive layer)
# also does not call anything under this folder - inference happens via
# tool_use.invoke("rlm_worker"/"llm_worker", ...) per reasoning/*/solver.py's
# real pattern, straight to ml_workers/, not through a brain/shujaa/inference/
# indirection layer.
#
# Decision: fold, don't build. No code belongs here.

REAL_BACKENDS = [
    "brain/shujaa/ml_workers/llm_worker.py",
    "core/api/src/adapters/inference_client.rs (HttpInferenceClient)",
]

if __name__ == "__main__":
    for b in REAL_BACKENDS:
        print(f"[brain/shujaa/inference] real backend: {b}")
