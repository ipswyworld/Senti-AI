# ai_lab/distillation/

**Status: not implemented.** No distillation code exists anywhere in this
codebase as of this writing - this is not a thin facade like `ai_lab/datasets`
or `ai_lab/synthetic_data`, because there is nothing real to wrap yet.

**Scope per CHARTER.md / SENTI_TODO.md Track 4:** producing a smaller,
cheaper-to-serve model that approximates a larger trained Shujaa
checkpoint's behavior - relevant once a first full-size fine-tuned
checkpoint exists and serving cost/latency on that size becomes a real
constraint. Not useful before that checkpoint exists, since there is
nothing yet to distill from.

**Do not build this by writing a generic/placeholder distillation script.**
When this becomes real work, it should target the actual trained model in
`models/registry/` (see that module for how versions are tracked) and a
concrete serving-cost motivation, not a speculative implementation with no
teacher model to run against.
