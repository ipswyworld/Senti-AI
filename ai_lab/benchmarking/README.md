# ai_lab/benchmarking/

**Status: not implemented.** No benchmark suite exists here yet.

**Scope per CHARTER.md / SENTI_TODO.md Track 4:** comparing a Shujaa
checkpoint against reference models (the base model it was fine-tuned
from, e.g. `qwen2.5:7b`, and/or external general-purpose models) on
speed/cost/quality, distinct from `ai_lab/evaluations` (which scores one
model's absolute correctness against the reference answer set) and
`ai_lab/red_team` (which scores safety behavior specifically).

**What already exists that this would build on:** `models/registry`
tracks multiple registered versions with `eval_results` attached
(`registry.list_versions()`), and `ai_lab.evaluations.aggregate_results()`
already produces a comparable summary dict per backend/version - a
benchmarking script here would mostly be "run `ai_lab.evaluations` against
N registered versions and print them side by side," which is real,
buildable work once at least two versions exist to compare. With only one
registered version (`0.1.0-bootstrap`) and no second checkpoint yet, there
is nothing to benchmark against.
