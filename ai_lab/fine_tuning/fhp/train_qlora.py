"""
QLoRA fine-tuning of the FHP narrator. Needs one CUDA GPU with about 15 GB (a Kaggle T4 is the target).

    python -m ai_lab.fine_tuning.fhp.train_qlora --data data --out adapter-s1 --seed 1 --max-steps 5   # dry run
    python -m ai_lab.fine_tuning.fhp.train_qlora --data data --out adapter-s1 --seed 1
    ... --resume        continue from the last checkpoint in --out after a cut-off session

Starts from the base model, not from the old stage-1 adapter: that one was trained on the collapsed dataset described
in ai_lab/evaluations/DATASET_AUDIT.md. Loss is on the reply only (TRL's default for prompt/completion rows).
"""
from __future__ import annotations

import argparse
import hashlib
import json
import os
import subprocess
import time
from pathlib import Path

os.environ.setdefault("CUDA_VISIBLE_DEVICES", "0")   # a second GPU would make Trainer wrap the 4-bit model
os.environ.setdefault("TOKENIZERS_PARALLELISM", "false")

BASE_MODEL = "Qwen/Qwen2.5-7B-Instruct"   # Apache-2.0. The 3B version is under a research licence.


def load_rows(path: Path) -> list:
    with open(path, encoding="utf-8") as fh:
        return [json.loads(line) for line in fh if line.strip()]


def split_dev(rows: list, share: float = 0.05) -> tuple:
    """Hold out whole question templates, so the dev loss is not measured on wordings seen in training."""
    def is_dev(r):
        return int(hashlib.sha256(r["template_id"].encode()).hexdigest(), 16) % 1000 < share * 1000
    return [r for r in rows if not is_dev(r)], [r for r in rows if is_dev(r)]


def git_commit() -> str:
    try:
        return subprocess.run(["git", "rev-parse", "HEAD"], capture_output=True, text=True, check=True,
                              cwd=Path(__file__).parent).stdout.strip()
    except (OSError, subprocess.CalledProcessError):
        return "unknown"


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--data", type=Path, required=True)
    ap.add_argument("--out", type=Path, required=True)
    ap.add_argument("--base", default=BASE_MODEL)
    ap.add_argument("--seed", type=int, default=1)
    ap.add_argument("--epochs", type=float, default=2)
    ap.add_argument("--max-steps", type=int, default=-1, help="stop early; for a dry run")
    ap.add_argument("--batch", type=int, default=4)
    ap.add_argument("--accum", type=int, default=4)
    ap.add_argument("--lr", type=float, default=2e-4)
    ap.add_argument("--rank", type=int, default=16)
    ap.add_argument("--max-length", type=int, default=1024)
    ap.add_argument("--resume", action="store_true")
    a = ap.parse_args()

    import torch
    from datasets import Dataset
    from peft import LoraConfig
    from transformers import AutoModelForCausalLM, AutoTokenizer, BitsAndBytesConfig, set_seed
    from trl import SFTConfig, SFTTrainer

    if not torch.cuda.is_available():
        raise SystemExit("No CUDA GPU. Run this on Kaggle or another GPU machine.")
    set_seed(a.seed)
    bf16 = torch.cuda.is_bf16_supported(including_emulation=False)   # False on a T4
    dtype = torch.bfloat16 if bf16 else torch.float16

    rows = load_rows(a.data / "train.jsonl")
    train, dev = split_dev(rows)
    tok = AutoTokenizer.from_pretrained(a.base)

    longest = max(len(tok.apply_chat_template(r["prompt"] + r["completion"], tokenize=False)) for r in rows)
    sample = max(rows, key=lambda r: len(r["prompt"][1]["content"]) + len(r["completion"][0]["content"]))
    n_tok = len(tok(tok.apply_chat_template(sample["prompt"] + sample["completion"], tokenize=False))["input_ids"])
    if n_tok > a.max_length:   # truncation keeps the start, so it would cut the reply off
        raise SystemExit(f"a row has {n_tok} tokens, over --max-length {a.max_length}")
    print(f"{len(train)} train / {len(dev)} dev rows, longest row {longest} characters, about {n_tok} tokens")

    def ds(rs):
        return Dataset.from_list([{"prompt": r["prompt"], "completion": r["completion"]} for r in rs])

    model = AutoModelForCausalLM.from_pretrained(
        a.base, dtype=dtype, device_map={"": 0},
        quantization_config=BitsAndBytesConfig(load_in_4bit=True, bnb_4bit_quant_type="nf4",
                                               bnb_4bit_compute_dtype=dtype, bnb_4bit_use_double_quant=True))
    revision = getattr(model.config, "_commit_hash", None)
    dry = a.max_steps > 0
    args = SFTConfig(
        output_dir=str(a.out), seed=a.seed, data_seed=a.seed, num_train_epochs=a.epochs, max_steps=a.max_steps,
        per_device_train_batch_size=a.batch, per_device_eval_batch_size=a.batch, gradient_accumulation_steps=a.accum,
        gradient_checkpointing=True, learning_rate=a.lr, lr_scheduler_type="cosine", warmup_steps=0 if dry else 15,
        max_length=a.max_length, bf16=bf16, fp16=not bf16, logging_steps=1 if dry else 10,
        eval_strategy="no" if dry else "steps", eval_steps=100,
        save_strategy="no" if dry else "steps", save_steps=100, save_total_limit=2, report_to="none")
    trainer = SFTTrainer(
        model=model, args=args, train_dataset=ds(train), eval_dataset=None if dry else ds(dev), processing_class=tok,
        peft_config=LoraConfig(r=a.rank, lora_alpha=2 * a.rank, lora_dropout=0.05, bias="none", task_type="CAUSAL_LM",
                               target_modules=["q_proj", "k_proj", "v_proj", "o_proj", "gate_proj", "up_proj", "down_proj"]))
    if not bf16:   # the fp16 gradient scaler cannot unscale bf16 or fp16 parameters
        for p in trainer.model.parameters():
            if p.requires_grad:
                p.data = p.data.float()

    started = time.time()
    result = trainer.train(resume_from_checkpoint=True if a.resume else None)
    seconds = time.time() - started
    if dry:
        steps = len(train) * a.epochs / (a.batch * a.accum)
        print(f"dry run ok: {seconds / a.max_steps:.1f} s per step, so about {steps * seconds / a.max_steps / 3600:.1f} h "
              f"for the full {steps:.0f} steps (evaluation passes not included)")
        return
    trainer.save_model(str(a.out))
    tok.save_pretrained(str(a.out))
    record = {
        "base_model": a.base, "base_revision": revision, "seed": a.seed, "code_commit": git_commit(),
        "train_sha256": hashlib.sha256((a.data / "train.jsonl").read_bytes()).hexdigest(),
        "rows": {"train": len(train), "dev": len(dev)}, "gpu": torch.cuda.get_device_name(0), "bf16": bf16,
        "hours": round(seconds / 3600, 2), "train_loss": result.training_loss, "dev": trainer.evaluate(),
        "settings": {k: str(v) if isinstance(v, Path) else v for k, v in vars(a).items()},
    }
    (a.out / "training_record.json").write_text(json.dumps(record, indent=2), encoding="utf-8")
    print(json.dumps(record, indent=2))


if __name__ == "__main__":
    main()
