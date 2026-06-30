# infra/huggingface/Dockerfile
# HuggingFace Spaces Dockerfile

FROM python:3.12-slim

WORKDIR /app

RUN apt-get update && apt-get install -y \
    build-essential \
    && rm -rf /var/lib/apt/lists/*

COPY requirements.txt .
RUN pip install --no-cache-dir \
    fastapi \
    uvicorn \
    transformers \
    torch \
    peft \
    accelerate \
    bitsandbytes \
    sentencepiece \
    protobuf

COPY app.py .

ENV PORT=7860
EXPOSE 7860

CMD ["uvicorn", "app:app", "--host", "0.0.0.0", "--port", "7860"]
