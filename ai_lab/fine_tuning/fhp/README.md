# Fine-tuning the FHP narrator (Senti-Shujaa)

The engine calculates; the model explains. Under the Fact-Handle Protocol the model sees `<f2>: PAYE`, never the amount,
and the renderer fills the amount in. This folder trains a model to do that well and measures whether training helped.

| File | What it does |
|---|---|
| `phrases.py` | Hand-written questions and answers, English and Swahili, separate wordings for training and test |
| `build_dataset.py` | Builds `data/train.jsonl` (4,000) and `data/test.jsonl` (600); `data/manifest.json` has their hashes |
| `train_qlora.py` | QLoRA on `Qwen/Qwen2.5-7B-Instruct` (Apache-2.0), one 15 GB GPU |
| `evaluate_fhp.py` | Writes and scores replies for each model and condition |
| `kaggle_train.ipynb` | Runs all of it on Kaggle |

## Running it

1. On Kaggle, import `kaggle_train.ipynb`, turn on a T4 GPU and internet, and run the cells in order.
2. Download `senti_run.zip` before the session ends.
3. Repeat with `SEED = 2` and `SEED = 3`. One seed cannot show whether a difference is luck.

## What is compared

| Run | Question it answers |
|---|---|
| `base.closed` | How often does the model get the figures right alone? |
| `base.value` | What if it is given the figures and copies them? |
| `base.fhp` | Does the protocol work without training? |
| `tuned-sN.fhp` | Does training make it work better? |

`score` prints each run with a 95% interval and the paired difference between runs. Intervals resample question
templates, because rows built from one template are not independent. "Unseen topics" (loan portfolio at risk, cash
runway) never appear in training.

## Limits to state in the paper

- **Synthetic questions.** Both sets are template-built by the same author. A set of real user questions is still needed.
- **Swahili is unreviewed.** It was drafted by an AI assistant. A fluent speaker must check `phrases.py` first. There is no
  Sheng.
- **The answer key is Senti's own.** Expected figures come from Senti's rule files, so this measures narration, not tax
  accuracy. Tax accuracy needs a separate key from KRA examples or hand calculation.
- **Right by construction.** A figure rendered under FHP cannot be mistyped, so do not present that as learned. What
  training can change is how often a reply is usable without the fallback template.
- **Keyword checks.** Refusals and "not available" are detected by keywords. Read a sample by hand.
- **Refusals in production.** `fhp_bridge.render_model_reply` replaces any reply that cites no handle with the fixed
  figures, so a refusal written by the model does not reach the user today. The safety check before the model does the
  refusing. The scores here are of the model's own reply.
