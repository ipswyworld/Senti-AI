# intelligence/evaluation/evaluation_reference.py
#
# Layer 12: was an empty pre-scaffolded folder. Real: model/response
# evaluation is ai_lab/evaluations/'s real, already-established job
# (Track 4's training evaluation suite, confirmed real
# ai_lab/evaluations/__init__.py on disk) - not a second evaluation
# system for the agent fleet specifically.

REAL_BACKEND = "ai_lab/evaluations/"

if __name__ == "__main__":
    print(f"[intelligence/evaluation] real backend: {REAL_BACKEND}")
