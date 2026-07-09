# ai_lab/red_team/

**Status: not implemented as an eval suite.** No adversarial testing
harness exists here yet, though the safety examples the model would need
to be evaluated against already exist: `models/senti_ml/training/generators/safety_generator.py`
(re-exported as `ai_lab.synthetic_data.generate_all_safety_examples()`)
generates adversarial safety training examples, and `brain/shujaa/safety/`'s
`check_query()` is the real-time guardrail those examples are meant to
train the model toward - but nothing here runs a trained checkpoint
against a red-team prompt set and scores refusal correctness the way
`ai_lab/evaluations` scores general answer quality.

**Scope per CHARTER.md / SENTI_TODO.md Track 4:** an evaluation suite,
run per training stage, that specifically probes for unsafe compliance
(the model should refuse) and over-refusal (the model should NOT refuse
a legitimate financial question that merely resembles a risky pattern) -
distinct from `ai_lab/evaluations`, which scores general answer quality,
not safety-specific correctness.

**Real prerequisite:** a trained checkpoint to actually test - building a
red-team harness against the current bootstrap Ollama tag
(`models/registry` version `0.1.0-bootstrap`, stock qwen2.5:7b, not
Shujaa-tuned) would mostly measure the base model's generic safety
behavior, not anything specific to Shujaa's guardrails.
