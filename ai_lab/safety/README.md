# ai_lab/safety/ (ML safety research, distinct from `brain/shujaa/safety/`)

**Status: not implemented as its own artifact.** This folder is ML-safety
*research* space per CHARTER.md - distinct from `brain/shujaa/safety/`,
which is the real, live, currently-imported runtime guardrail
(`check_query()`/`check_capability()`, consolidated from what used to be
duplicated prose across `ml_workers/*.py` system prompts) that already
exists and runs today.

**What this folder is for:** research feeding *into* that runtime module
and into `ai_lab/red_team`'s eventual eval suite - e.g. analyzing which
refusal categories in `brain/shujaa/safety/`'s `SafetyCategory` enum are
under-covered by the training data, or informing what
`generators/safety_generator.py` should generate more of. It is not meant
to duplicate or fork the runtime guardrail logic; `brain/shujaa/safety/`
remains the single source of truth for what actually gets enforced.

No specific research artifact exists here yet - this file exists so the
folder isn't silently empty with no explanation of what it's for versus
what already exists elsewhere.
