# infra/huggingface/app.py
# HuggingFace Spaces deployment for Senti-Shujaa V2 model
# Runs as a Gradio or FastAPI app on HF Spaces

import os, logging
from fastapi import FastAPI, HTTPException
from pydantic import BaseModel
from typing import Optional

logger = logging.getLogger("senti_hf")

# ── MODEL LOADING ─────────────────────────────────────────────
# Loaded lazily to avoid OOM on Space startup

_model     = None
_tokenizer = None

def load_model():
    global _model, _tokenizer
    if _model is not None:
        return

    from transformers import AutoModelForCausalLM, AutoTokenizer
    from peft import PeftModel
    import torch

    base_model = os.getenv("BASE_MODEL", "Qwen/Qwen2.5-1.5B-Instruct")
    lora_path  = os.getenv("LORA_PATH", "./senti-shujaa-v2-lora")

    logger.info(f"Loading base model: {base_model}")
    _tokenizer = AutoTokenizer.from_pretrained(base_model, trust_remote_code=True)

    _model = AutoModelForCausalLM.from_pretrained(
        base_model,
        torch_dtype = torch.float16 if torch.cuda.is_available() else torch.float32,
        device_map  = "auto",
        trust_remote_code = True,
    )

    if os.path.exists(lora_path):
        logger.info(f"Loading LoRA adapter: {lora_path}")
        _model = PeftModel.from_pretrained(_model, lora_path)
        _model = _model.merge_and_unload()

    _model.eval()
    logger.info("Model loaded and ready")


app = FastAPI(
    title       = "Senti-Shujaa V2 Inference",
    description = "Senti AI financial intelligence model — Kenya-optimized",
    version     = "2.0.0",
)


class InferenceRequest(BaseModel):
    prompt:      str
    max_tokens:  int   = 512
    temperature: float = 0.7
    top_p:       float = 0.9
    system:      Optional[str] = None


class InferenceResponse(BaseModel):
    text:        str
    model:       str = "senti-shujaa-v2"
    tokens_used: int


@app.on_event("startup")
async def startup():
    load_model()


@app.get("/health")
async def health():
    return {
        "status": "ok",
        "model":  "senti-shujaa-v2",
        "device": "cuda" if __import__("torch").cuda.is_available() else "cpu",
    }


@app.post("/v1/generate", response_model=InferenceResponse)
async def generate(req: InferenceRequest):
    if _model is None:
        raise HTTPException(503, "Model not loaded")

    import torch

    system_msg = req.system or (
        "You are Senti, an AI financial assistant specialized in Kenya and African markets. "
        "You provide accurate financial analysis, calculations, and insights. "
        "For all numerical calculations, use the FEE engine. "
        "Currency defaults to KES (Kenya Shilling). "
        "Always cite relevant Kenya regulations and tax rates."
    )

    messages = [
        {"role": "system",    "content": system_msg},
        {"role": "user",      "content": req.prompt},
    ]

    text = _tokenizer.apply_chat_template(
        messages, tokenize=False, add_generation_prompt=True
    )
    inputs = _tokenizer([text], return_tensors="pt").to(_model.device)

    with torch.no_grad():
        outputs = _model.generate(
            **inputs,
            max_new_tokens  = req.max_tokens,
            temperature     = req.temperature,
            top_p           = req.top_p,
            do_sample       = req.temperature > 0,
            pad_token_id    = _tokenizer.eos_token_id,
        )

    generated = outputs[0][inputs.input_ids.shape[-1]:]
    response  = _tokenizer.decode(generated, skip_special_tokens=True)
    tokens    = generated.shape[0]

    return InferenceResponse(text=response, tokens_used=tokens)
