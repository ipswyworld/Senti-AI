# ai_lab/reinforcement_learning/

**Status: not implemented.** No RL/DPO training code exists anywhere in
this codebase as of this writing.

**Scope per CHARTER.md / SENTI_TODO.md Track 4:** the "DPO" stage of the
documented CPT->SFT->DPO curriculum - preference-tuning a model that has
already been through supervised fine-tuning (`ai_lab/fine_tuning`) against
preferred-vs-rejected response pairs, generally to reinforce safety
behavior (see `brain/shujaa/safety/`'s `check_query()` for the refusal
taxonomy this stage would presumably be reinforcing) and response quality
beyond what SFT alone captures.

**Real prerequisite that doesn't exist yet:** an SFT-trained checkpoint to
start DPO from, and a preference dataset (chosen/rejected response pairs),
neither of which this codebase currently has - `ai_lab/synthetic_data`
generates SFT-style (question, correct answer) pairs, not preference pairs.
Building a DPO training script before either exists would be untestable
scaffolding, not real progress.
